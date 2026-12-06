//! Control protocol on top of a [`Transport`](crate::Transport).
//!
//! One reader task routes every frame the CLI emits. Control traffic never
//! reaches the application: responses complete the pending request with the
//! same id, requests each start a handler task, cancel requests abort the
//! matching handler, and transcript mirror frames go to the mirror. The
//! `keep_alive` lines the CLI writes every 30 seconds while it waits on
//! background work with stdin closed (CLI 2.1.333 and newer) are dropped
//! here, so they never reach the parser or the application. Every other
//! frame is meant for the application.
//!
//! # Back-pressure
//!
//! The application reads its frames from a queue of 100. The control
//! traffic must keep flowing while the application is not reading, since
//! the application may be waiting on that very traffic: an `interrupt`
//! sent from the loop that reads the messages waits for its response, and
//! the CLI waits for the answers of hooks and permission callbacks before
//! it goes on. So a full queue never stops the reader at once. Frames for
//! the application that do not fit are held by the reader, in order,
//! while it goes on reading and routing control traffic, and are handed
//! over as the application frees room.
//!
//! The reader never stops reading the CLI output, as the TypeScript SDK
//! 0.3.335 reads into an unbounded queue: the held frames grow as long as
//! the application does not read, and control traffic never stalls behind
//! them.
//!
//! The flush of the transcript mirror that a `result` frame waits for runs
//! the same way: the reader goes on routing control traffic during the
//! flush, and holds the `result` frame, and every application frame after
//! it, until the flush is done, so the application still sees a result
//! only once its transcript is in the store.
//!
//! The session differs from the upstream Python SDK in deliberate ways,
//! each recorded in `parity/differences.toml`:
//!
//! - control responses and requests are routed however many frames wait
//!   for the application, as the TypeScript SDK routes them, where
//!   upstream stops reading the output after 100 unread frames, so that an
//!   `interrupt` or a hook does not time out behind messages the
//!   application has not read yet
//!   (`[behavior.control-routed-past-unread-messages]`);
//! - when the output of the CLI ends cleanly or the session closes, pending
//!   control requests fail at once instead of waiting for their timeout
//!   (an output that ends with an error fails them at once on both sides);
//! - the timeout of a control request covers its write too
//!   (`[behavior.control-timeout-covers-write]`);
//! - a control response whose `response` is not an object, or that has no
//!   request id, and a transcript mirror frame whose `filePath` or
//!   `entries` holds another JSON type are ignored instead of stopping the
//!   reader (`[behavior.malformed-control-frames]`,
//!   `[behavior.malformed-mirror-frames]`); a mirror frame that lacks one of
//!   the two keys ends the session as upstream's `KeyError` does, with
//!   [`ErrorKind::MessageParse`](crate::ErrorKind::MessageParse);
//!   a control request without a request id is answered with an error that
//!   carries no request id, as the TypeScript SDK answers one, where
//!   upstream stops the reader, and the answer of a control request whose
//!   payload is not an object is returned as sent, as the TypeScript SDK
//!   returns it, where upstream returns `{}`;
//! - a control error response whose `error` is `null` reads as
//!   `Unknown error` and one that is not a string as its JSON text, where
//!   upstream gives the Python text `None` or the `repr` of the value;
//! - a permission callback's deny with a blank message is sent as
//!   `Permission to use <tool> has been denied.`, where upstream sends the
//!   message as given and the CLI then writes an error tool result with
//!   empty content, which the API refuses; ported from the upstream branch
//!   `fix/empty-deny-message` (`5446296`), not yet on an upstream tag
//!   (`[wire.blank-deny-message]`);
//! - the first prompt, and the control calls made during the handshake,
//!   are written right after the initialize request, as the TypeScript SDK
//!   0.3.335 writes them, where upstream waits for the answer
//!   (`[behavior.prompt-after-initialize-request]`); a session that
//!   registers hooks or a permission callback, or sends MCP servers in the
//!   request, holds the prompt and `interrupt` for the answer, and writes no
//!   prompt after a failed initialize
//!   (`[behavior.prompt-held-for-initialize-answer]`);
//! - the error result that a failing exit ends with is kept as the
//!   TypeScript SDK 0.3.335 keeps it, where upstream forgets it on every
//!   frame but `session_state_changed`
//!   (`[behavior.error-result-kept-across-typescript-frames]`). The
//!   bookkeeping skips the frames that SDK hands over before it: a
//!   `keep_alive` line, which is also dropped
//!   (`[behavior.keep-alive-keeps-error-result]`), the `system` frames
//!   `session_state_changed`, `session_writes_lost`, `plugin_install`,
//!   `post_turn_summary`, `task_summary` and `session_metadata`, a `system`
//!   frame whose subtype starts with `ui_` and that holds an `op` key, and
//!   the `active_goal` and `autocompact_state` frames. A model-less turn (a
//!   success result with `num_turns` 0 and an empty `result`) keeps the
//!   error result before it aside until a frame that is not a `system`
//!   one, a `compact_boundary` or an `init` clears it. Every other frame
//!   forgets the error result, so the exit then ends with
//!   [`ErrorKind::Process`](crate::ErrorKind::Process);
//! - with [`McpServersDelivery::Initialize`](crate::McpServersDelivery),
//!   what an unset delivery means for a CLI the SDK starts, the
//!   initialize request carries the MCP servers that are not in-process,
//!   where upstream sends none there
//!   (`[wire.mcp-servers-over-initialize-request]`). A response whose
//!   `mcp_servers_applied` is missing or not a boolean fails the connect
//!   before any prompt, naming the opt-out; `false` lets the session run
//!   with one warning; and a CLI that exits on `--await-initialize` gets
//!   the same opt-out appended to its process error. Two exceptions send
//!   no server in the request: an `sdk-url` entry of `extra_args` (or one
//!   whose key starts with `sdk-url=`), which puts them on `--mcp-config`
//!   whatever the delivery, as the TypeScript SDK 0.3.335 does, and a
//!   custom transport with the delivery unset, which receives none, as a
//!   Python custom transport does.
//!
//! Where it behaves as upstream, through other means:
//!
//! - every frame goes to the CLI through one writer task, fed whole frames
//!   by a queue: a caller that drops its future (under a `timeout` or a
//!   `select!`) after its frame was queued still gets the frame written in
//!   full, and a caller dropped before cannot leave half a frame behind.
//!   Upstream gets the same guarantee from anyio, which buffers a whole
//!   frame in one synchronous call before it awaits the drain;
//! - a cancel request stops the application callback and sends no response
//!   for it; a response already being written is finished;
//! - a callback that panics is answered with an error response, as a
//!   Python callback that raises is;
//! - a prompt stream that panics ends the input as one that yields an
//!   error does, so stdin is closed as upstream closes it when the
//!   iterable raises.

mod handlers;
mod initialize;
mod run_end;
/// Whether a JSON value is true as Python's `bool()` reads it: `null`,
/// `false`, zero, and an empty string, array, or object are false, as
/// upstream tests `response.get(...)` in an `if`.
fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(Value::Number(number)) => number.as_f64().is_some_and(|number| number != 0.0),
        Some(Value::String(text)) => !text.is_empty(),
        Some(Value::Array(items)) => !items.is_empty(),
        Some(Value::Object(members)) => !members.is_empty(),
    }
}

#[cfg(test)]
mod tests;

use std::collections::{HashMap, VecDeque};
use std::panic::AssertUnwindSafe;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use futures_util::{FutureExt, StreamExt};
use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};
use tokio::task::{AbortHandle, JoinHandle};
use uuid::Uuid;

use crate::error::{Error, ErrorKind, Result};
use crate::prompt::{InputStream, stamp_user_message};
use crate::resume::{ResumeDir, materialize_resume_session};
use crate::session_store::SessionKey;
use crate::transport::{SharedTransport, SubprocessTransport};
use crate::types::options::Launch;
use crate::types::{BoxFuture, ClaudeAgentOptions};

/// The `tracing` target of the warning that `can_use_tool` is shadowed, the
/// counterpart of the `CanUseToolShadowedWarning` category of the Python
/// SDK: filter it out with `claude_agent_rust_sdk::can_use_tool_shadowed=off`
/// in an `EnvFilter`.
pub(crate) const CAN_USE_TOOL_SHADOWED_TARGET: &str =
    "claude_agent_rust_sdk::can_use_tool_shadowed";

/// The `code` field of that warning, the code the TypeScript SDK gives the
/// same condition.
pub(crate) const CAN_USE_TOOL_SHADOWED_CODE: &str = "CLAUDE_SDK_CAN_USE_TOOL_SHADOWED";

/// The `tracing` target of the warning that the CLI did not apply the MCP
/// servers of the initialize request.
pub(crate) const MCP_SERVERS_NOT_APPLIED_TARGET: &str =
    "claude_agent_rust_sdk::mcp_servers_not_applied";

/// The `code` field of that warning, the code the TypeScript SDK gives the
/// same condition.
pub(crate) const MCP_SERVERS_NOT_APPLIED_CODE: &str = "CLAUDE_SDK_MCP_SERVERS_NOT_APPLIED";

/// The texts of the shadowed-callback warning already emitted in this
/// process.
static SHADOWED_WARNINGS: std::sync::Mutex<std::collections::BTreeSet<String>> =
    std::sync::Mutex::new(std::collections::BTreeSet::new());

/// Whether `warning` is emitted for the first time in this process, and
/// records it. Upstream's `warnings.warn` shows a text once per process
/// under Python's default filter, so a program that opens many sessions
/// with one configuration sees it once.
fn first_shadowed_warning(warning: &str) -> bool {
    SHADOWED_WARNINGS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(warning.to_owned())
}

/// What a CLI older than 2.1.261 writes when started with
/// `--await-initialize`, the flag of initialize delivery.
const UNKNOWN_AWAIT_INITIALIZE: &str = "unknown option '--await-initialize'";

/// The end of the error of a CLI that cannot read MCP servers from the
/// initialize request.
const INITIALIZE_DELIVERY_HINT: &str = "Reading MCP servers from the initialize request needs \
     Claude Code 2.1.326 or newer: update Claude Code, or set \
     McpServersDelivery::Argv to pass the servers on the command line.";

/// The hint the error of a CLI that exited on `--await-initialize` takes,
/// before the quoted error output, in the words of the TypeScript SDK.
const AWAIT_INITIALIZE_EXIT_HINT: &str = ". This SDK sends MCP servers over stdin by default \
     (--await-initialize), which needs Claude Code 2.1.326 or newer: update the Claude Code you \
     start, or set McpServersDelivery::Argv, which puts the servers' env and headers on its \
     command line";

/// How long a failed initialize waits for the reader to report how the CLI
/// exited, when the failure was a write to a process that had already
/// ended.
const EXIT_REPORT_GRACE: Duration = Duration::from_secs(5);

pub(crate) use initialize::SessionConfig;
use run_end::RunEndTracker;

const MESSAGE_QUEUE_CAPACITY: usize = 100;
const REQUEST_ID_RANDOM_CHARS: usize = 8;

/// Time a control request waits for its response.
pub(crate) const CONTROL_REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

/// Queue of the frames meant for the application. It ends when the reader
/// stops, after the error that stopped it, if any.
pub(crate) type Inbox = mpsc::Receiver<Result<Value>>;

/// Receiver of the transcript mirror frames of a session.
pub(crate) trait TranscriptMirror: Send + Sync {
    /// Queues the entries the CLI appended to a transcript file.
    fn enqueue(&self, file_path: String, entries: Vec<Value>);

    /// Writes out everything queued. It never fails.
    fn flush(&self) -> BoxFuture<'_, ()>;

    /// Flushes for the last time.
    fn close(&self) -> BoxFuture<'_, ()>;

    /// Gives the mirror the channel its dropped batches are reported on.
    fn attach(&self, reporter: MirrorErrorReporter) {
        let _ = reporter;
    }
}

/// Delivers `mirror_error` system messages to the application queue.
#[derive(Clone)]
pub(crate) struct MirrorErrorReporter(mpsc::WeakSender<Result<Value>>);

impl MirrorErrorReporter {
    pub(crate) fn new(outbox: mpsc::WeakSender<Result<Value>>) -> Self {
        Self(outbox)
    }

    /// Reports a failed transcript mirror append. It never blocks: with a
    /// full queue the message is logged and dropped.
    pub(crate) fn report(&self, key: Option<&SessionKey>, error: &str) {
        let message = json!({
            "type": "system",
            "subtype": "mirror_error",
            "error": error,
            "key": key,
            "uuid": Uuid::new_v4().to_string(),
            "session_id": key.map_or("", |key| key.session_id.as_str()),
        });
        let delivered = self
            .0
            .upgrade()
            .is_some_and(|outbox| outbox.try_send(Ok(message)).is_ok());
        if !delivered {
            tracing::warn!("Dropping mirror_error message (buffer full): {error}");
        }
    }
}

/// One session of the control protocol: the router, the control channel in
/// both directions, and the tracking of the end of the run.
#[derive(Clone)]
pub(crate) struct ControlSession {
    shared: Arc<Shared>,
}

struct Shared {
    transport: SharedTransport,
    writer: mpsc::UnboundedSender<WriteJob>,
    config: SessionConfig,
    run: RunEndTracker,
    state: Mutex<State>,
    mirror_errors: mpsc::WeakSender<Result<Value>>,
    closing: tokio::sync::Mutex<bool>,
    resume: Mutex<Option<ResumeDir>>,
    /// Set once the reader has stopped and `reader_end` says why.
    reader_done: tokio::sync::watch::Sender<bool>,
    /// Where the initialize handshake stands.
    handshake: tokio::sync::watch::Sender<Handshake>,
}

/// Where the initialize handshake of a session stands.
#[derive(Clone)]
enum Handshake {
    /// No handshake was started: nothing waits for one.
    Idle,
    /// The handshake started; the initialize request is not written yet.
    Writing,
    /// The initialize request is written; its answer has not come.
    Written,
    /// The handshake ended, with the error that ended it, if any.
    Answered(Option<Error>),
}

/// The control calls that wait behind a held prompt, the `Let` set of the
/// TypeScript SDK 0.3.335. Every other control call goes right after the
/// initialize request.
const HELD_CONTROL_CALLS: [&str; 3] =
    ["interrupt", "cancel_async_message", "update_queued_message"];

struct State {
    outbox: Option<mpsc::Sender<Result<Value>>>,
    pending: HashMap<String, oneshot::Sender<Result<Value>>>,
    /// The cancel handle of each running control request handler, with
    /// the number of the handler, so a handler that ends removes its own
    /// entry and not the one of a later request with the same id.
    inflight: HashMap<String, (u64, oneshot::Sender<()>)>,
    /// Number of the next control request handler.
    next_handler: u64,
    tasks: Vec<AbortHandle>,
    reader: Option<JoinHandle<()>>,
    reader_end: Option<ReaderEnd>,
    request_counter: u64,
    closed: bool,
    initialization: Option<Value>,
    writer_jobs: Option<mpsc::UnboundedReceiver<WriteJob>>,
}

/// One write to the CLI, run by the writer task.
enum Outgoing {
    /// A whole frame, with its line feed.
    Frame(String),
    /// The end of the input stream.
    EndInput,
}

struct WriteJob {
    what: Outgoing,
    done: oneshot::Sender<Result<()>>,
}

/// Runs every write to the transport, one at a time, in the order queued.
///
/// The loop owns a handle to the transport, not the session, so it ends
/// when the session and every sender are gone.
async fn write_jobs(transport: SharedTransport, mut jobs: mpsc::UnboundedReceiver<WriteJob>) {
    while let Some(job) = jobs.recv().await {
        let result = match job.what {
            Outgoing::Frame(text) => transport.write(&text).await,
            Outgoing::EndInput => transport.end_input().await,
        };
        let _ = job.done.send(result);
    }
}

enum ReaderEnd {
    Clean,
    Failed(Error),
}

fn session_closed() -> Error {
    Error::connection_closed("The session was closed before the control request was answered")
}

fn output_ended() -> Error {
    Error::connection_closed("The CLI output ended before the control request was answered")
}

impl State {
    fn unanswerable(&self) -> Option<Error> {
        if self.closed {
            return Some(session_closed());
        }
        match &self.reader_end {
            None => None,
            Some(ReaderEnd::Clean) => Some(output_ended()),
            Some(ReaderEnd::Failed(error)) => Some(
                Error::connection_closed(format!(
                    "Cannot write to process that exited with error: {error}"
                ))
                .with_source(error.clone()),
            ),
        }
    }

    fn fail_pending(&mut self, error: impl Fn() -> Error) {
        for (_, waiter) in self.pending.drain() {
            let _ = waiter.send(Err(error()));
        }
    }
}

impl Shared {
    fn lock_resume(&self) -> MutexGuard<'_, Option<ResumeDir>> {
        self.resume.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn is_closed(&self) -> bool {
        self.state().closed
    }

    /// Writes a frame through the writer task. Dropping the returned
    /// future never cuts the frame: once queued, it is written in full.
    async fn write_frame(&self, frame: &Value) -> Result<()> {
        self.submit(Outgoing::Frame(format!("{frame}\n"))).await
    }

    /// Writes the JSON text of a frame, without its line feed, like
    /// [`write_frame`](Self::write_frame).
    async fn write_text(&self, mut frame: String) -> Result<()> {
        frame.push('\n');
        self.submit(Outgoing::Frame(frame)).await
    }

    async fn submit(&self, what: Outgoing) -> Result<()> {
        let jobs = self.state().writer_jobs.take();
        if let Some(jobs) = jobs {
            let task = crate::caller_context::spawn(write_jobs(self.transport.clone(), jobs));
            let mut state = self.state();
            if state.closed {
                task.abort();
            } else {
                state.tasks.push(task.abort_handle());
            }
        }
        let (done, written) = oneshot::channel();
        self.writer
            .send(WriteJob { what, done })
            .map_err(|_| session_closed())?;
        written.await.unwrap_or_else(|_| Err(session_closed()))
    }

    fn complete_request(&self, frame: &Value) {
        let response = frame.get("response");
        let Some(request_id) = response
            .and_then(|response| response.get("request_id"))
            .and_then(Value::as_str)
        else {
            tracing::warn!("Ignoring a control response without a request id");
            return;
        };
        let Some(waiter) = self.state().pending.remove(request_id) else {
            return;
        };
        let field = |name: &str| response.and_then(|response| response.get(name));
        let outcome = if field("subtype").and_then(Value::as_str) == Some("error") {
            Err(Error::control(match field("error") {
                Some(Value::String(text)) => text.clone(),
                Some(other) if !other.is_null() => other.to_string(),
                _ => "Unknown error".to_owned(),
            }))
        } else {
            Ok(field("response").cloned().unwrap_or_else(|| json!({})))
        };
        let _ = waiter.send(outcome);
    }

    /// Hands a transcript mirror frame to the mirror. Without a mirror the
    /// frame is ignored, as upstream ignores it without a batcher. With
    /// one, a frame that lacks `filePath` or `entries` ends the session with
    /// [`ErrorKind::MessageParse`] carrying the frame, as upstream's
    /// `KeyError` ends its reader; a frame whose keys hold another JSON type
    /// is logged and ignored.
    fn mirror(&self, frame: &Value) -> Result<()> {
        let Some(mirror) = &self.config.mirror else {
            return Ok(());
        };
        for key in ["filePath", "entries"] {
            if frame.get(key).is_none() {
                return Err(Error::message_parse(
                    format!("Malformed transcript_mirror frame: missing '{key}'"),
                    Some(frame.clone()),
                ));
            }
        }
        match (
            frame.get("filePath").and_then(Value::as_str),
            frame.get("entries").and_then(Value::as_array),
        ) {
            (Some(file_path), Some(entries)) => {
                mirror.enqueue(file_path.to_owned(), entries.clone());
            }
            _ => tracing::warn!("Ignoring a malformed transcript_mirror frame"),
        }
        Ok(())
    }

    /// Waits until a write may follow the initialize handshake: at once
    /// when no handshake was started or it has ended, once the initialize
    /// request is written when `held` is false, and once its answer has
    /// come when `held` is true. A held write fails with the error that
    /// ended the handshake, so nothing held is written after a failed
    /// initialize.
    async fn after_initialize(&self, held: bool) -> Result<()> {
        let mut phase = self.handshake.subscribe();
        let phase = phase
            .wait_for(|phase| match phase {
                Handshake::Idle | Handshake::Answered(_) => true,
                Handshake::Writing => false,
                Handshake::Written => !held,
            })
            .await
            .map_err(|_| session_closed())?;
        match &*phase {
            Handshake::Answered(Some(error)) if held => Err(error.clone()),
            _ => Ok(()),
        }
    }

    /// Marks the end of the handshake, unless it has already ended.
    fn end_handshake(&self, failure: Option<Error>) {
        self.handshake.send_if_modified(|phase| {
            if matches!(phase, Handshake::Answered(_)) {
                return false;
            }
            *phase = Handshake::Answered(failure);
            true
        });
    }

    /// Closes the standard input once the run has ended, and never before
    /// the initialize handshake has: a prompt written right after the
    /// initialize request must not close the input the answer depends on.
    async fn wait_for_run_end_and_end_input(&self) {
        let _ = self.after_initialize(true).await;
        self.run.wait_for_end().await;
        self.end_input().await;
    }

    async fn end_input(&self) {
        self.run.seal();
        if let Err(error) = self.submit(Outgoing::EndInput).await {
            tracing::debug!("Error closing the input stream: {error}");
        }
    }

    /// Writes the messages of a prompt stream, then closes the standard
    /// input: once the run of the last message has ended, or, when the
    /// stream wrote nothing, once the handshake has ended, since the CLI
    /// answers initialize while it reads its input.
    async fn stream_input(&self, mut input: InputStream) {
        if let Err(error) = self.after_initialize(self.config.holds_prompt).await {
            tracing::debug!("The prompt stream is not written: {error}");
            return;
        }
        let mut written = 0_usize;
        loop {
            let message = match AssertUnwindSafe(input.next()).catch_unwind().await {
                Ok(Some(message)) => message,
                Ok(None) => break,
                Err(_) => {
                    tracing::error!("Prompt stream failed; closing stdin: the stream panicked");
                    break;
                }
            };
            if self.is_closed() {
                break;
            }
            let message = match message {
                Ok(message) => message,
                Err(error) => {
                    tracing::error!("Prompt stream failed; closing stdin: {error}");
                    break;
                }
            };
            self.run.begin_prompt();
            let frame = stamp_user_message(message, self.config.verbatim_prompts);
            if let Err(error) = self.write_frame(&frame).await {
                tracing::error!("Prompt stream failed; closing stdin: {error}");
                break;
            }
            written += 1;
        }
        if written > 0 {
            self.wait_for_run_end_and_end_input().await;
        } else {
            let _ = self.after_initialize(true).await;
            self.end_input().await;
        }
    }
}

/// Ends the run when the reader task stops, however it stops. When it
/// stops without recording its end, which only a panic in code it runs can
/// cause, the pending requests fail at once and the message stream ends
/// with an error instead of just ending.
struct ReaderFinish {
    shared: Arc<Shared>,
    outbox: mpsc::Sender<Result<Value>>,
}

impl Drop for ReaderFinish {
    fn drop(&mut self) {
        let lost = {
            let mut state = self.shared.state();
            if state.reader_end.is_some() || state.closed {
                None
            } else {
                let error = reader_lost();
                state.fail_pending(reader_lost);
                state.reader_end = Some(ReaderEnd::Failed(error.clone()));
                Some(error)
            }
        };
        if let Some(error) = lost {
            let _ = self.outbox.try_send(Err(error));
        }
        self.shared.reader_done.send_replace(true);
        self.shared.run.finish();
    }
}

fn reader_lost() -> Error {
    Error::connection_closed("The session stopped reading the CLI output because of a panic")
}

/// Frames for the application that did not fit in its queue, in order.
#[derive(Default)]
struct Held {
    frames: VecDeque<Value>,
}

impl Held {
    fn push(&mut self, frame: Value) {
        self.frames.push_back(frame);
    }

    fn pop(&mut self) -> Option<Value> {
        self.frames.pop_front()
    }

    fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }
}

/// Waits for the flush in progress, if any, and clears it.
async fn finish_flush(flushing: &mut Option<BoxFuture<'static, ()>>) {
    if let Some(flush) = flushing.as_mut() {
        flush.await;
    }
    *flushing = None;
}

/// Why the routing loop stopped.
enum Stop {
    /// The output ended, cleanly or with an error.
    Ended(Option<Error>),
    /// The application dropped its queue, or the session closed.
    Abandoned,
}

async fn read_messages(shared: Arc<Shared>, outbox: mpsc::Sender<Result<Value>>) {
    let _finish = ReaderFinish {
        shared: Arc::clone(&shared),
        outbox: outbox.clone(),
    };
    let mut frames = shared.transport.read_messages();
    let mut error_result = ErrorResult::default();
    let mut held = Held::default();
    let mut flushing: Option<BoxFuture<'static, ()>> = None;
    let stop = loop {
        let deliverable = flushing.is_none() && !held.is_empty();
        tokio::select! {
            biased;
            () = finish_flush(&mut flushing), if flushing.is_some() => {}
            permit = outbox.reserve(), if deliverable => {
                let Ok(permit) = permit else {
                    break Stop::Abandoned;
                };
                if let Some(frame) = held.pop() {
                    permit.send(Ok(frame));
                }
            }
            frame = frames.next() => {
                let Some(frame) = frame else {
                    break Stop::Ended(None);
                };
                if shared.is_closed() {
                    break Stop::Abandoned;
                }
                let frame = match frame {
                    Ok(frame) => frame,
                    Err(error) => break Stop::Ended(Some(error)),
                };
                let frame = match route(&shared, frame, &mut error_result, &mut flushing) {
                    Ok(Some(frame)) => frame,
                    Ok(None) => continue,
                    Err(error) => break Stop::Ended(Some(error)),
                };
                if flushing.is_some() || !held.is_empty() {
                    held.push(frame);
                    continue;
                }
                match outbox.try_send(Ok(frame)) {
                    Ok(()) => {}
                    Err(mpsc::error::TrySendError::Full(Ok(frame))) => held.push(frame),
                    Err(mpsc::error::TrySendError::Full(Err(_))) => {}
                    Err(mpsc::error::TrySendError::Closed(_)) => break Stop::Abandoned,
                }
            }
        }
    };
    let (failure, deliver) = match stop {
        Stop::Ended(failure) => (
            failure.map(|error| exit_error(error, error_result.take())),
            true,
        ),
        Stop::Abandoned => (None, false),
    };
    {
        let mut state = shared.state();
        match &failure {
            Some(error) => {
                state.fail_pending(|| error.clone());
                state.reader_end = Some(ReaderEnd::Failed(error.clone()));
            }
            None => {
                state.fail_pending(output_ended);
                state.reader_end = Some(ReaderEnd::Clean);
            }
        }
    }
    finish_flush(&mut flushing).await;
    if deliver {
        deliver_the_rest(&outbox, held, failure).await;
    }
    if let Some(mirror) = &shared.config.mirror {
        mirror.flush().await;
    }
}

/// Hands the held frames to the application once the output has ended,
/// then the error that ended it, if any. Nothing is left to route, so
/// waiting for the application blocks nothing.
async fn deliver_the_rest(
    outbox: &mpsc::Sender<Result<Value>>,
    mut held: Held,
    failure: Option<Error>,
) {
    while let Some(frame) = held.pop() {
        if outbox.send(Ok(frame)).await.is_err() {
            return;
        }
    }
    if let Some(error) = failure {
        let _ = outbox.send(Err(error)).await;
    }
}

/// The error result a failing exit ends with, kept as the TypeScript SDK
/// 0.3.335 keeps its text in `readMessages`.
///
/// A `result` frame sets it: an error result is kept, any other result
/// forgets it. Frames the TypeScript SDK hands over before its bookkeeping
/// leave it in place: `keep_alive`, `session_state_changed`, the `system`
/// frames `session_writes_lost`, `plugin_install`, `post_turn_summary`,
/// `task_summary` and `session_metadata`, the `system` frames whose subtype
/// starts with `ui_` and that hold an `op` key, and the `active_goal` and
/// `autocompact_state` frames. Every other frame forgets it.
///
/// A model-less turn (a success result with `num_turns` 0 and an empty
/// `result`, such as a local slash command) forgets it too, but the error
/// result before it is kept aside and still ends a failing exit, until a
/// frame that is not a `system` one, or a `compact_boundary`, clears it.
#[derive(Default)]
struct ErrorResult {
    last: Option<Value>,
    before_model_less_turns: Option<Value>,
    model_less_turn_ended: bool,
}

impl ErrorResult {
    fn observe_result(&mut self, frame: &Value) {
        let is_error = frame.get("is_error").and_then(Value::as_bool) == Some(true);
        self.last = is_error.then(|| frame.clone());
        self.model_less_turn_ended = !is_error
            && frame.get("subtype").and_then(Value::as_str) == Some("success")
            && frame.get("num_turns").and_then(Value::as_i64) == Some(0)
            && frame.get("result").and_then(Value::as_str) == Some("");
        if !self.model_less_turn_ended {
            self.before_model_less_turns.clone_from(&self.last);
        }
    }

    /// Observes a frame other than a `result`, a `keep_alive` or a control
    /// frame.
    fn observe(&mut self, frame: &Value) {
        let kind = frame.get("type").and_then(Value::as_str);
        let subtype = frame.get("subtype").and_then(Value::as_str);
        let keeps = match kind {
            Some("active_goal" | "autocompact_state") => true,
            Some("system") => match subtype {
                Some(
                    "session_state_changed"
                    | "session_writes_lost"
                    | "plugin_install"
                    | "post_turn_summary"
                    | "task_summary"
                    | "session_metadata",
                ) => true,
                Some(subtype) => subtype.starts_with("ui_") && frame.get("op").is_some(),
                None => false,
            },
            _ => false,
        };
        if keeps {
            return;
        }
        self.last = None;
        if kind == Some("system") && subtype == Some("init") {
            self.model_less_turn_ended = false;
        } else if kind != Some("system") || subtype == Some("compact_boundary") {
            self.before_model_less_turns = None;
            self.model_less_turn_ended = false;
        }
    }

    /// The error result a failing exit ends with, if any.
    fn take(self) -> Option<Value> {
        match self.last {
            Some(result) => Some(result),
            None if self.model_less_turn_ended => self.before_model_less_turns,
            None => None,
        }
    }
}

/// Routes one frame. Returns the frame when it is meant for the
/// application, and an error when the frame ends the session. A `result`
/// frame starts the flush of the transcript mirror, which the frame then
/// waits for.
fn route(
    shared: &Arc<Shared>,
    frame: Value,
    error_result: &mut ErrorResult,
    flushing: &mut Option<BoxFuture<'static, ()>>,
) -> Result<Option<Value>> {
    Ok(match frame.get("type").and_then(Value::as_str) {
        Some("control_response") => {
            shared.complete_request(&frame);
            None
        }
        Some("control_request") => {
            handlers::spawn(shared, frame);
            None
        }
        Some("control_cancel_request") => {
            handlers::cancel(shared, &frame);
            None
        }
        Some("transcript_mirror") => {
            shared.mirror(&frame)?;
            None
        }
        Some("keep_alive") => None,
        Some("system") => {
            if shared.run.observe_system(&frame) {
                return Ok(None);
            }
            error_result.observe(&frame);
            Some(frame)
        }
        Some("result") => {
            if let Some(mirror) = &shared.config.mirror {
                let mirror = Arc::clone(mirror);
                let previous = flushing.take();
                *flushing = Some(Box::pin(async move {
                    if let Some(previous) = previous {
                        previous.await;
                    }
                    mirror.flush().await;
                }));
            }
            shared.run.observe_result();
            error_result.observe_result(&frame);
            Some(frame)
        }
        kind => {
            error_result.observe(&frame);
            let on_main_thread = frame.get("parent_tool_use_id").is_none_or(Value::is_null);
            if matches!(kind, Some("assistant" | "stream_event")) && on_main_thread {
                shared.run.observe_main_thread_activity();
            }
            Some(frame)
        }
    })
}

/// The CLI ends a failed run with an error result and then exits with a
/// non-zero code on purpose. The exit alone says nothing, so it is replaced
/// by an error carrying what the CLI already reported, with the process
/// error as its source, as upstream sets `__cause__`.
fn exit_error(error: Error, last_error_result: Option<Value>) -> Error {
    match (error, last_error_result) {
        (error, Some(result)) if error.kind() == ErrorKind::Process => {
            let exit_code = error.exit_code();
            tracing::debug!(
                "Replacing the process error (exit code {exit_code:?}) with the error result"
            );
            Error::result_error(result, exit_code).with_source(error)
        }
        (error, _) => {
            tracing::error!("Fatal error in message reader: {error}");
            error
        }
    }
}

struct PendingRequest<'a> {
    shared: &'a Shared,
    request_id: &'a str,
}

impl Drop for PendingRequest<'_> {
    fn drop(&mut self) {
        self.shared.state().pending.remove(self.request_id);
    }
}

impl ControlSession {
    /// Creates a session over a transport, with the queue the application
    /// reads. Nothing runs until [`open`](Self::open).
    pub(crate) fn new(transport: SharedTransport, config: SessionConfig) -> (Self, Inbox) {
        let (outbox, inbox) = mpsc::channel(MESSAGE_QUEUE_CAPACITY);
        let (writer, writer_jobs) = mpsc::unbounded_channel();
        let shared = Arc::new(Shared {
            writer,
            run: RunEndTracker::new(config.run_end_ceiling_ms, config.bidirectional),
            transport,
            config,
            mirror_errors: outbox.downgrade(),
            state: Mutex::new(State {
                outbox: Some(outbox),
                pending: HashMap::new(),
                inflight: HashMap::new(),
                next_handler: 0,
                tasks: Vec::new(),
                reader: None,
                reader_end: None,
                request_counter: 0,
                closed: false,
                initialization: None,
                writer_jobs: Some(writer_jobs),
            }),
            closing: tokio::sync::Mutex::new(false),
            resume: Mutex::new(None),
            reader_done: tokio::sync::watch::Sender::new(false),
            handshake: tokio::sync::watch::Sender::new(Handshake::Idle),
        });
        if let Some(mirror) = &shared.config.mirror {
            mirror.attach(MirrorErrorReporter::new(shared.mirror_errors.clone()));
        }
        (Self { shared }, inbox)
    }

    /// Creates the session of options that
    /// [`ClaudeAgentOptions::for_session`] returned. Without a transport,
    /// the CLI runs as a child process.
    fn for_options(
        options: &ClaudeAgentOptions,
        transport: Option<SharedTransport>,
    ) -> Result<(Self, Inbox)> {
        let options = options.clone();
        let launch = match transport {
            Some(_) => Launch::Application,
            None => Launch::Session,
        };
        let config = SessionConfig::from_options(&options, launch)?;
        let transport = transport
            .unwrap_or_else(|| SharedTransport::new(SubprocessTransport::for_session(options)));
        Ok(Self::new(transport, config))
    }

    /// Creates the session of these options like
    /// [`for_options`](Self::for_options), after loading the session to
    /// resume from the store of the options, when there is one, into a
    /// temporary config directory the child runs with. A `can_use_tool`
    /// callback next to a `permission_prompt_tool_name` is refused after
    /// that load, as upstream refuses it once the store is read, and the
    /// directory is removed. The directory belongs
    /// to the session and is removed when it closes; with a custom
    /// transport nothing is loaded, since the options never reach the
    /// transport.
    pub(crate) async fn prepare(
        options: &ClaudeAgentOptions,
        transport: Option<SharedTransport>,
    ) -> Result<(Self, Inbox)> {
        let shadowed = options.can_use_tool_shadowed_warning();
        let options = options.for_session()?;
        let materialized = match transport {
            None => materialize_resume_session(&options).await?,
            Some(_) => {
                crate::resume::check_continue_store(&options).await?;
                None
            }
        };
        if let Err(error) = options.check_can_use_tool() {
            if let Some(materialized) = materialized {
                materialized.directory.remove().await;
            }
            return Err(error);
        }
        if let Some(warning) = shadowed
            && first_shadowed_warning(&warning)
        {
            tracing::warn!(
                target: CAN_USE_TOOL_SHADOWED_TARGET,
                code = CAN_USE_TOOL_SHADOWED_CODE,
                "{warning}"
            );
            crate::warning::print_without_subscriber(&warning);
        }
        let Some(materialized) = materialized else {
            return Self::for_options(&options, transport);
        };
        match Self::for_options(&materialized.apply(&options), transport) {
            Ok((session, inbox)) => {
                *session.shared.lock_resume() = Some(materialized.directory);
                Ok((session, inbox))
            }
            Err(error) => {
                materialized.directory.remove().await;
                Err(error)
            }
        }
    }

    /// Closes the session on a detached task, for the paths that cannot
    /// wait: a dropped stream or a dropped client.
    pub(crate) fn close_detached(self, runtime: &tokio::runtime::Handle) {
        runtime.spawn(crate::caller_context::in_current_context(async move {
            if let Err(error) = self.close().await {
                tracing::debug!("Error closing the session: {error}");
            }
        }));
    }

    /// Connects the transport, starts the reader, and performs the
    /// initialize handshake, which registers the hooks before any held
    /// prompt.
    pub(crate) async fn open(&self) -> Result<()> {
        self.begin_handshake();
        let opened = async {
            self.shared.transport.connect().await?;
            self.start();
            self.initialize().await?;
            Ok(())
        }
        .await;
        self.shared.end_handshake(opened.as_ref().err().cloned());
        opened
    }

    /// Marks the handshake as started, so the writes and control calls made
    /// from now on wait for it as [`wait_for_first_prompt`](Self::wait_for_first_prompt)
    /// says. [`open`](Self::open) calls it; a caller that publishes the
    /// session before it opens it calls it first.
    pub(crate) fn begin_handshake(&self) {
        self.shared.handshake.send_if_modified(|phase| {
            if !matches!(phase, Handshake::Idle) {
                return false;
            }
            *phase = Handshake::Writing;
            true
        });
    }

    /// Waits until the first prompt may be written: right after the
    /// initialize request, as the TypeScript SDK 0.3.335 writes it, or,
    /// when the session holds it (hooks, a permission callback, or MCP
    /// servers in the request), once the initialize answer has come. A
    /// held prompt is never written after a failed initialize: the tool
    /// calls of its turn would run without the hooks and the permission
    /// callback the program registered (rule R0(d)).
    pub(crate) async fn wait_for_first_prompt(&self) -> Result<()> {
        self.shared
            .after_initialize(self.shared.config.holds_prompt)
            .await
    }

    fn start(&self) {
        let mut state = self.shared.state();
        if state.closed || state.reader.is_some() {
            return;
        }
        if let Some(outbox) = state.outbox.take() {
            state.reader = Some(crate::caller_context::spawn(read_messages(
                Arc::clone(&self.shared),
                outbox,
            )));
        }
    }

    async fn initialize(&self) -> Result<Value> {
        let config = &self.shared.config;
        let response = match self
            .send_control_request(config.initialize_request.clone(), config.initialize_timeout)
            .await
        {
            Ok(response) => response,
            Err(error) => return Err(self.initialize_failure(error).await),
        };
        self.check_mcp_servers_applied(&response)?;
        if config.blocks_on_failure {
            if !truthy(response.get("hook_on_failure_supported")) {
                return Err(Error::unsupported(
                    "The process answering initialize does not honor on_failure on hook \
                     matchers, so a hook that fails would not block. Update Claude Code if it \
                     is old, or remove on_failure=\"block\" from your hooks.",
                ));
            }
            if response.get("hooks_applied") == Some(&Value::Bool(false)) {
                return Err(Error::unsupported(
                    "This session was already running and did not register your hooks, so a \
                     hook set to on_failure=\"block\" would never run. Start a new session, or \
                     remove on_failure=\"block\" from your hooks.",
                ));
            }
        }
        self.shared.state().initialization = Some(response.clone());
        Ok(response)
    }

    /// Checks that the CLI read the MCP servers of the initialize request.
    ///
    /// A CLI that answers without `mcp_servers_applied` predates initialize
    /// delivery (2.1.261 to 2.1.325): the session would run without the
    /// servers, so it is refused before any prompt, and so is an answer
    /// whose value is not a boolean, as the TypeScript SDK refuses it
    /// (`typeof i!=="boolean"`). `false` means the CLI
    /// had loaded its servers before the request arrived, as when a wrapper
    /// starts it without `--await-initialize`: the session proceeds, with
    /// one warning. The TypeScript SDK draws the same line.
    fn check_mcp_servers_applied(&self, response: &Value) -> Result<()> {
        let servers = &self.shared.config.initialize_mcp_servers;
        if servers.is_empty() {
            return Ok(());
        }
        match response.get("mcp_servers_applied") {
            Some(Value::Bool(true)) => Ok(()),
            Some(Value::Bool(false)) => {
                tracing::warn!(
                    target: MCP_SERVERS_NOT_APPLIED_TARGET,
                    code = MCP_SERVERS_NOT_APPLIED_CODE,
                    "Claude Code did not apply the MCP servers sent in the initialize request \
                     ({}), because it loaded its servers before the request arrived (it was \
                     started without --await-initialize). The session runs without them; set \
                     McpServersDelivery::Argv to pass them on the command line.",
                    servers.join(", ")
                );
                Ok(())
            }
            None | Some(_) => Err(Error::unsupported(format!(
                "This Claude Code is too old to read MCP servers over stdin, which is how this \
                 SDK sends them by default, so the session was ended and no prompt was sent. \
                 {INITIALIZE_DELIVERY_HINT}"
            ))),
        }
    }

    /// Explains a failed initialize when MCP servers went through it: a CLI
    /// older than 2.1.261 exits at once on `--await-initialize`, and its
    /// error gains the hint that names the opt-out.
    ///
    /// When the CLI exits before the request is written, the write fails
    /// first, with a connection error; the reader then reports the exit,
    /// with the error output, so that report is the error returned.
    async fn initialize_failure(&self, error: Error) -> Error {
        if self.shared.config.initialize_mcp_servers.is_empty() {
            return error;
        }
        let error = if error.kind() == ErrorKind::ConnectionClosed {
            let mut done = self.shared.reader_done.subscribe();
            let _ = tokio::time::timeout(EXIT_REPORT_GRACE, done.wait_for(|done| *done)).await;
            match &self.shared.state().reader_end {
                Some(ReaderEnd::Failed(exit)) if exit.kind() == ErrorKind::Process => exit.clone(),
                _ => error,
            }
        } else {
            error
        };
        if error.kind() == ErrorKind::Process
            && error
                .stderr()
                .is_some_and(|stderr| stderr.contains(UNKNOWN_AWAIT_INITIALIZE))
        {
            error.with_appended_message(AWAIT_INITIALIZE_EXIT_HINT)
        } else {
            error
        }
    }

    /// The response to the initialize request, once the handshake is done.
    pub(crate) fn server_info(&self) -> Option<Value> {
        self.shared.state().initialization.clone()
    }

    /// Sends a control request and waits for its response.
    pub(crate) async fn send_control_request(
        &self,
        request: Value,
        limit: Duration,
    ) -> Result<Value> {
        let shared = &*self.shared;
        let subtype = request
            .get("subtype")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let (request_id, response) = {
            let mut state = shared.state();
            if let Some(error) = state.unanswerable() {
                return Err(error);
            }
            state.request_counter += 1;
            let random = Uuid::new_v4().simple().to_string();
            let request_id = format!(
                "req_{}_{}",
                state.request_counter,
                &random[..REQUEST_ID_RANDOM_CHARS]
            );
            let (waiter, response) = oneshot::channel();
            state.pending.insert(request_id.clone(), waiter);
            (request_id, response)
        };
        let _pending = PendingRequest {
            shared,
            request_id: &request_id,
        };
        let is_initialize = subtype == "initialize";
        let exchange = async {
            if !is_initialize {
                let held =
                    shared.config.holds_prompt && HELD_CONTROL_CALLS.contains(&subtype.as_str());
                shared.after_initialize(held).await?;
            }
            shared
                .write_frame(&json!({
                    "type": "control_request",
                    "request_id": request_id,
                    "request": request,
                }))
                .await?;
            if is_initialize {
                shared.handshake.send_if_modified(|phase| {
                    if !matches!(phase, Handshake::Writing) {
                        return false;
                    }
                    *phase = Handshake::Written;
                    true
                });
            }
            response.await.unwrap_or_else(|_| Err(session_closed()))
        };
        tokio::time::timeout(limit, exchange)
            .await
            .unwrap_or_else(|_| Err(Error::control_timeout(subtype)))
    }

    /// Writes one user message, marked as client composed when the session
    /// delivers prompts verbatim.
    pub(crate) async fn write_user_message(&self, message: Value) -> Result<()> {
        let frame = stamp_user_message(message, self.shared.config.verbatim_prompts);
        self.shared.write_frame(&frame).await
    }

    /// Closes the standard input once the run has ended, in the background.
    pub(crate) fn end_input_after_run(&self) {
        let shared = Arc::clone(&self.shared);
        self.track(crate::caller_context::spawn(async move {
            shared.wait_for_run_end_and_end_input().await;
        }));
    }

    /// Writes the messages of an input stream in the background, then
    /// closes the standard input once the run of the last one has ended.
    pub(crate) fn stream_input(&self, input: InputStream) {
        let shared = Arc::clone(&self.shared);
        self.track(crate::caller_context::spawn(async move {
            shared.stream_input(input).await;
        }));
    }

    fn track(&self, task: JoinHandle<()>) {
        let mut state = self.shared.state();
        if state.closed {
            task.abort();
            return;
        }
        state.tasks.retain(|task| !task.is_finished());
        state.tasks.push(task.abort_handle());
    }

    /// Reports a failed transcript mirror append as a `mirror_error` system
    /// message. It never blocks: with a full queue the message is logged
    /// and dropped.
    #[cfg(test)]
    pub(crate) fn report_mirror_error(&self, key: Option<&SessionKey>, error: &str) {
        MirrorErrorReporter::new(self.shared.mirror_errors.clone()).report(key, error);
    }

    /// Stops the session and closes the transport. Calling it again does
    /// nothing.
    ///
    /// Handlers and input tasks stop, the reader stops, every pending
    /// control request fails, the in-process MCP servers stop, and the queue
    /// ends once the application has read what it already holds.
    ///
    /// A close whose future is dropped part-way is finished by the next
    /// call: what is still to stop stays registered until it is stopped.
    pub(crate) async fn close(&self) -> Result<()> {
        let shared = &self.shared;
        let mut closed = shared.closing.lock().await;
        if *closed {
            return Ok(());
        }
        shared.run.mark_closed();
        shared.state().closed = true;
        shared.end_handshake(Some(session_closed()));
        if let Some(mirror) = &shared.config.mirror {
            mirror.close().await;
        }
        let (reader, tasks, inflight, outbox) = {
            let mut state = shared.state();
            (
                state.reader.take(),
                std::mem::take(&mut state.tasks),
                std::mem::take(&mut state.inflight),
                state.outbox.take(),
            )
        };
        for task in tasks {
            task.abort();
        }
        for (_, (_, cancel)) in inflight {
            let _ = cancel.send(());
        }
        drop(outbox);
        if let Some(reader) = reader {
            reader.abort();
            let _ = reader.await;
        }
        shared.state().fail_pending(session_closed);
        shared.config.mcp.close().await;
        let result = shared.transport.close().await;
        let resume = shared.lock_resume().take();
        if let Some(resume) = resume {
            resume.remove().await;
        }
        *closed = true;
        result
    }

    #[cfg(test)]
    pub(crate) fn with_mirror(
        transport: SharedTransport,
        mut config: SessionConfig,
        mirror: Arc<dyn TranscriptMirror>,
    ) -> (Self, Inbox) {
        config.mirror = Some(mirror);
        Self::new(transport, config)
    }

    #[cfg(test)]
    pub(crate) fn handlers_in_flight(&self) -> usize {
        self.shared.state().inflight.len()
    }

    #[cfg(test)]
    pub(crate) fn run(&self) -> &RunEndTracker {
        &self.shared.run
    }
}
