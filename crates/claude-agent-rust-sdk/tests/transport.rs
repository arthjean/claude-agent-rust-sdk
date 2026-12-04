#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use claude_agent_rust_sdk::ErrorKind;
use claude_agent_rust_sdk::{
    BoxError, ClaudeAgentOptionsBuilder, ClaudeSdkClient, Error, Message, MessageStream,
    PermissionMode, PermissionResult, SharedTransport, StderrCallback, SubprocessTransport,
    ToolPermissionContext, Transport, query,
};
use futures_util::StreamExt;
use serde_json::{Value, json};

use common::capture::Warnings;
use common::{Fake, collect, fake_claude, next, next_message, stand_in_options, wait_until_gone};

fn connection_error(error: Error) -> String {
    assert!(
        error.is_cli_connection(),
        "expected a connection error, got {error:?}"
    );
    error.to_string()
}

#[tokio::test]
async fn connect_read_and_close() {
    let transport = SubprocessTransport::new(stand_in_options().build().unwrap());
    assert!(!transport.is_ready());
    assert_eq!(transport.process_id(), None);

    transport.connect().await.unwrap();
    assert!(transport.is_ready());
    let pid = transport.process_id().unwrap();

    let mut stream = transport.read_messages();
    let init = next_message(&mut stream).await;
    assert_eq!(init["type"], "system");
    assert_eq!(init["subtype"], "init");

    transport.connect().await.unwrap();
    assert_eq!(transport.process_id(), Some(pid));

    transport.close().await.unwrap();
    assert!(!transport.is_ready());
    assert!(next(&mut stream).await.is_none());
    assert!(wait_until_gone(pid, Duration::from_secs(5)).await);

    let second = transport.read_messages();
    let error = collect(second).await.pop().unwrap().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotConnected);
}

#[tokio::test]
async fn connect_after_close_starts_a_new_process() {
    let transport = SubprocessTransport::new(stand_in_options().build().unwrap());
    transport.connect().await.unwrap();
    let first = transport.process_id().unwrap();
    transport.close().await.unwrap();

    transport.connect().await.unwrap();
    assert!(transport.is_ready());
    let second = transport.process_id().unwrap();
    assert_ne!(second, first);
    let mut stream = transport.read_messages();
    let init = next_message(&mut stream).await;
    assert_eq!(init["subtype"], "init");
    assert_eq!(init["fake_pid"], json!(second));

    transport.close().await.unwrap();
    assert!(next(&mut stream).await.is_none());
    assert!(wait_until_gone(second, Duration::from_secs(5)).await);
}

/// Writes `{}` into a named pipe once a reader has it open, trying for up
/// to `limit`. Returns whether a reader took it.
#[cfg(unix)]
fn feed_pipe(pipe: &std::path::Path, limit: Duration) -> bool {
    use std::io::Write as _;
    use std::os::unix::fs::OpenOptionsExt as _;
    let deadline = std::time::Instant::now() + limit;
    while std::time::Instant::now() < deadline {
        let opened = std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(pipe);
        if let Ok(mut file) = opened {
            return file.write_all(b"{}").is_ok();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

/// Connects with a settings file that is a named pipe, which blocks its
/// reader until a writer opens it, on a single-thread runtime whose only
/// writer is a task of that runtime. A connect that reads the settings on
/// the runtime thread never lets the writer run; a watchdog then feeds the
/// pipe itself so the thread is released, and the test fails.
#[cfg(unix)]
#[test]
fn connect_reads_the_settings_without_stalling_a_single_thread_runtime() {
    let directory = tempfile::tempdir().unwrap();
    let pipe = directory.path().join("settings.json");
    let made = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .unwrap();
    assert!(made.success());
    let options = stand_in_options()
        .settings(pipe.to_string_lossy())
        .sandbox(claude_agent_rust_sdk::SandboxSettings::new().enabled(true))
        .build()
        .unwrap();

    let (done, finished) = std::sync::mpsc::channel();
    let writer_pipe = pipe.clone();
    let session = std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let writer_ran = runtime.block_on(async move {
            let transport = SubprocessTransport::new(options);
            let writer = async {
                tokio::time::sleep(Duration::from_millis(50)).await;
                tokio::task::spawn_blocking(move || feed_pipe(&writer_pipe, Duration::from_secs(5)))
                    .await
                    .unwrap()
            };
            let (connected, writer_ran) = tokio::join!(transport.connect(), writer);
            connected.unwrap();
            transport.close().await.unwrap();
            writer_ran
        });
        let _ = done.send(writer_ran);
    });

    let outcome = finished.recv_timeout(Duration::from_secs(10));
    if outcome.is_err() {
        feed_pipe(&pipe, Duration::from_secs(5));
    }
    session.join().unwrap();
    assert_eq!(
        outcome,
        Ok(true),
        "reading the settings blocked the runtime thread, so its writer task never ran"
    );
}

#[tokio::test]
async fn an_empty_working_directory_runs_the_cli_in_the_current_directory() {
    let transport = SubprocessTransport::new(stand_in_options().cwd("").build().unwrap());
    transport.connect().await.unwrap();
    let mut stream = transport.read_messages();
    assert_eq!(next_message(&mut stream).await["subtype"], "init");
    transport.close().await.unwrap();
}

#[tokio::test]
async fn a_client_over_a_supplied_subprocess_transport_connects_again() {
    let fake = Fake::new(json!({"auto_reply": true}));
    let options = fake.build();
    let transport = SubprocessTransport::new(options.clone());
    let client = ClaudeSdkClient::with_transport(options, transport);
    client.connect().await.unwrap();
    client.connect().await.unwrap();
    client.interrupt().await.unwrap();
    client.disconnect().await.unwrap();

    client.connect().await.unwrap();
    client.interrupt().await.unwrap();
    client.disconnect().await.unwrap();
}

#[tokio::test]
async fn messages_are_exchanged_over_stdin_and_stdout() {
    let fake = Fake::new(json!({
        "auto_reply": true,
        "steps": [
            {"expect": {"type": "user"}},
            {"emit": {"type": "assistant", "text": "hello"}},
            {"emit": {"type": "result", "subtype": "success"}},
        ],
    }));
    let transport = SubprocessTransport::new(fake.build());
    transport.connect().await.unwrap();
    let mut stream = transport.read_messages();
    assert_eq!(next_message(&mut stream).await["subtype"], "init");

    let request = json!({"type": "control_request", "request_id": "r1",
                         "request": {"subtype": "initialize"}});
    transport.write(&format!("{request}\n")).await.unwrap();
    let response = next_message(&mut stream).await;
    assert_eq!(response["type"], "control_response");
    assert_eq!(response["response"]["request_id"], "r1");

    let prompt = json!({"type": "user", "message": {"role": "user", "content": "hi"}});
    transport.write(&format!("{prompt}\n")).await.unwrap();
    assert_eq!(next_message(&mut stream).await["text"], "hello");
    assert_eq!(next_message(&mut stream).await["type"], "result");

    transport.end_input().await.unwrap();
    assert!(next(&mut stream).await.is_none());
    let late = transport.write("{}\n").await.unwrap_err();
    assert_eq!(
        connection_error(late),
        "ProcessTransport is not ready for writing"
    );
    transport.close().await.unwrap();
}

#[tokio::test]
async fn the_child_environment_is_built_in_the_documented_order() {
    let names = [
        "CLAUDE_CODE_ENTRYPOINT",
        "CLAUDE_AGENT_SDK_VERSION",
        "CLAUDECODE",
        "CLAUDE_CODE_SDK_READS_SESSION_STATE",
        "CLAUDE_CODE_ENABLE_SDK_FILE_CHECKPOINTING",
        "CLAUDE_AGENT_SDK_CLIENT_APP",
        "CLAUDE_AGENT_SDK_DERIVED_CLIENT_APP",
        "PWD",
        "MY_TEST_VAR",
        "MAX_MCP_OUTPUT_TOKENS",
        "PATH",
    ];
    let fake = Fake::new(json!({"report_env": names, "steps": [{"exit": 0}]}));
    let cwd = tempfile::tempdir().unwrap();
    let options = fake
        .options()
        .env_var("MY_TEST_VAR", "test-value")
        .env_var("MAX_MCP_OUTPUT_TOKENS", "500000")
        .env_var("CLAUDE_AGENT_SDK_VERSION", "0.0.0")
        .enable_file_checkpointing(true)
        .client_app("my-app/1.0.0")
        .cwd(cwd.path())
        .build()
        .unwrap();
    let transport = SubprocessTransport::new(options);
    transport.connect().await.unwrap();
    let mut stream = transport.read_messages();
    let reported = next_message(&mut stream).await["fake_env"].clone();
    transport.close().await.unwrap();

    assert_eq!(reported["CLAUDE_CODE_ENTRYPOINT"], "sdk-cli");
    assert_eq!(
        reported["CLAUDE_AGENT_SDK_VERSION"],
        claude_agent_rust_sdk::VERSION
    );
    assert_eq!(reported["CLAUDECODE"], Value::Null);
    assert_eq!(
        reported["CLAUDE_CODE_ENABLE_SDK_FILE_CHECKPOINTING"],
        "true"
    );
    assert_eq!(reported["CLAUDE_AGENT_SDK_CLIENT_APP"], "my-app/1.0.0");
    assert_eq!(reported["CLAUDE_AGENT_SDK_DERIVED_CLIENT_APP"], Value::Null);
    assert_eq!(reported["PWD"], cwd.path().to_string_lossy().as_ref());
    assert_eq!(reported["MY_TEST_VAR"], "test-value");
    assert_eq!(reported["MAX_MCP_OUTPUT_TOKENS"], "500000");
    assert_eq!(
        reported["PATH"],
        std::env::var("PATH").unwrap().as_str(),
        "inherited variables reach the process"
    );
    if std::env::var_os("CLAUDE_CODE_SDK_READS_SESSION_STATE").is_none() {
        assert_eq!(reported["CLAUDE_CODE_SDK_READS_SESSION_STATE"], "1");
    }
}

#[tokio::test]
async fn the_caller_can_override_the_entrypoint_and_the_session_state_request() {
    let names = [
        "CLAUDE_CODE_ENTRYPOINT",
        "CLAUDE_AGENT_SDK_VERSION",
        "CLAUDECODE",
        "CLAUDE_CODE_SDK_READS_SESSION_STATE",
        "CLAUDE_CODE_ENABLE_SDK_FILE_CHECKPOINTING",
        "PWD",
    ];
    let fake = Fake::new(json!({"report_env": names, "steps": [{"exit": 0}]}));
    let options = fake
        .options()
        .env_var("CLAUDE_CODE_ENTRYPOINT", "custom-caller")
        .env_var("CLAUDECODE", "1")
        .env_var("CLAUDE_CODE_SDK_READS_SESSION_STATE", "0")
        .build()
        .unwrap();
    let transport = SubprocessTransport::new(options);
    transport.connect().await.unwrap();
    let mut stream = transport.read_messages();
    let reported = next_message(&mut stream).await["fake_env"].clone();
    transport.close().await.unwrap();

    assert_eq!(reported["CLAUDE_CODE_ENTRYPOINT"], "custom-caller");
    assert_eq!(reported["CLAUDECODE"], "1");
    assert_eq!(reported["CLAUDE_CODE_SDK_READS_SESSION_STATE"], "0");
    assert_eq!(
        reported["CLAUDE_AGENT_SDK_VERSION"],
        claude_agent_rust_sdk::VERSION
    );
    assert_eq!(
        reported["CLAUDE_CODE_ENABLE_SDK_FILE_CHECKPOINTING"],
        Value::Null
    );
}

/// The fake CLI that reports `CLAUDE_CODE_ENTRYPOINT` in its init frame and
/// serves one turn.
fn entrypoint_reporter() -> Fake {
    Fake::new(json!({
        "report_env": ["CLAUDE_CODE_ENTRYPOINT"],
        "auto_reply": true,
        "steps": [
            {"expect": {"type": "user"}},
            {"emit": {"type": "result", "subtype": "success", "duration_ms": 1, "duration_api_ms": 1,
                      "is_error": false, "num_turns": 1, "session_id": "s", "result": "ok"}},
        ],
    }))
}

/// The `CLAUDE_CODE_ENTRYPOINT` the CLI receives from a `query()` with these
/// options, as the fake CLI reports it in its init frame.
async fn entrypoint_seen_by_query(options: ClaudeAgentOptionsBuilder) -> Value {
    let mut messages = query("Hello", options.build().unwrap());
    let mut reported = None;
    while let Some(message) = messages.next().await {
        if let Message::System(system) = message.unwrap()
            && system.subtype() == "init"
        {
            reported = Some(system.data()["fake_env"]["CLAUDE_CODE_ENTRYPOINT"].clone());
        }
    }
    reported.expect("the fake CLI sent no init frame")
}

/// Serializes the tests that change the environment this process passes on.
static AMBIENT: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// With default options, `query()` labels the session `sdk-cli`, the label
/// CLI 2.1.335 gives itself under an SDK that sets none, and the one that
/// gets the agents, client platform and SDK switches `sdk-py` gets
/// (`docs/validation/entrypoint-labels-2.1.335.md`).
#[tokio::test]
async fn query_labels_the_session_sdk_cli_by_default() {
    let _ambient = AMBIENT.lock().await;
    let fake = entrypoint_reporter();
    assert_eq!(entrypoint_seen_by_query(fake.options()).await, "sdk-cli");
}

#[tokio::test]
async fn connect_labels_the_session_sdk_cli_by_default() {
    let _ambient = AMBIENT.lock().await;
    let fake = entrypoint_reporter();
    let client = ClaudeSdkClient::new(fake.build());
    client.connect().await.unwrap();
    let mut messages = client.receive_messages();
    let mut reported = None;
    while let Some(message) = messages.next().await {
        if let Message::System(system) = message.unwrap()
            && system.subtype() == "init"
        {
            reported = Some(system.data()["fake_env"]["CLAUDE_CODE_ENTRYPOINT"].clone());
            break;
        }
    }
    drop(messages);
    client.disconnect().await.unwrap();
    assert_eq!(
        reported.expect("the fake CLI sent no init frame"),
        "sdk-cli"
    );
}

/// Sets a variable of this process and puts back its previous value when
/// dropped, even when the test panics, so a label inherited from the shell
/// that runs the tests (Claude Code exports `cli`) survives the test.
struct InheritedVariable {
    name: &'static str,
    previous: Option<std::ffi::OsString>,
}

impl InheritedVariable {
    fn set(name: &'static str, value: &str) -> Self {
        let previous = std::env::var_os(name);
        unsafe { std::env::set_var(name, value) };
        Self { name, previous }
    }
}

impl Drop for InheritedVariable {
    fn drop(&mut self) {
        match &self.previous {
            Some(previous) => unsafe { std::env::set_var(self.name, previous) },
            None => unsafe { std::env::remove_var(self.name) },
        }
    }
}

/// An inherited label, such as the `cli` of a program started from a Claude
/// Code tool, is overridden, as Python overrides it.
#[tokio::test]
async fn an_inherited_entrypoint_is_replaced_by_sdk_cli() {
    let _ambient = AMBIENT.lock().await;
    let _inherited = InheritedVariable::set("CLAUDE_CODE_ENTRYPOINT", "cli");
    let fake = entrypoint_reporter();
    assert_eq!(entrypoint_seen_by_query(fake.options()).await, "sdk-cli");
}

/// `sdk-rs` is one `env` value away, for the day the CLI knows it.
#[tokio::test]
async fn the_sdk_rs_label_is_sent_through_the_env_option() {
    let _ambient = AMBIENT.lock().await;
    let fake = entrypoint_reporter();
    let options = fake.options().env_var("CLAUDE_CODE_ENTRYPOINT", "sdk-rs");
    assert_eq!(entrypoint_seen_by_query(options).await, "sdk-rs");
}

/// An empty value in `env` reaches the CLI as given, as Python passes
/// `options.env` unchanged.
#[tokio::test]
async fn an_empty_entrypoint_in_env_reaches_the_cli_as_given() {
    let _ambient = AMBIENT.lock().await;
    let fake = entrypoint_reporter();
    let options = fake.options().env_var("CLAUDE_CODE_ENTRYPOINT", "");
    assert_eq!(entrypoint_seen_by_query(options).await, "");
}

/// The window a caller sets reaches the CLI next to the default label. CLI
/// 2.1.335 grants `sdk-cli` its 400,000-token auto-compact default, as it
/// grants `sdk-py`, and the four labels measured offline report the same
/// `autoCompactThreshold`, since the default needs per-model settings only
/// the server sends; a caller's `CLAUDE_CODE_AUTO_COMPACT_WINDOW` sets the
/// window whatever the label (`docs/validation/entrypoint-labels-2.1.335.md`).
#[tokio::test]
async fn the_auto_compact_window_set_by_the_caller_reaches_the_cli_next_to_the_default_entrypoint()
{
    let names = ["CLAUDE_CODE_AUTO_COMPACT_WINDOW", "CLAUDE_CODE_ENTRYPOINT"];
    let fake = Fake::new(json!({"report_env": names, "steps": [{"exit": 0}]}));
    let options = fake
        .options()
        .env_var("CLAUDE_CODE_AUTO_COMPACT_WINDOW", "400000")
        .build()
        .unwrap();
    let transport = SubprocessTransport::new(options);
    transport.connect().await.unwrap();
    let mut stream = transport.read_messages();
    let reported = next_message(&mut stream).await["fake_env"].clone();
    transport.close().await.unwrap();

    assert_eq!(reported["CLAUDE_CODE_AUTO_COMPACT_WINDOW"], "400000");
    assert_eq!(reported["CLAUDE_CODE_ENTRYPOINT"], "sdk-cli");
}

#[tokio::test]
async fn a_missing_working_directory_is_a_connection_error() {
    let cwd = std::env::temp_dir().join("claude-agent-rust-sdk-missing-directory-9f3a");
    let options = stand_in_options().cwd(&cwd).build().unwrap();
    let transport = SubprocessTransport::new(options);
    let error = transport.connect().await.unwrap_err();
    assert_eq!(
        connection_error(error),
        format!("Working directory does not exist: {}", cwd.display())
    );
    assert_eq!(transport.process_id(), None);
    assert!(!transport.is_ready());
}

#[tokio::test]
async fn a_missing_executable_is_a_not_found_error() {
    let directory = tempfile::tempdir().unwrap();
    let cli_path = directory.path().join("claude-is-not-here");
    let options = claude_agent_rust_sdk::ClaudeAgentOptions::builder()
        .cli_path(&cli_path)
        .build()
        .unwrap();
    let transport = SubprocessTransport::new(options);
    let error = transport.connect().await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::CliNotFound);
    assert_eq!(
        error.to_string(),
        format!("Claude Code not found at: {}", cli_path.display())
    );
}

#[tokio::test]
async fn reading_before_connecting_yields_one_connection_error() {
    let transport = SubprocessTransport::new(stand_in_options().build().unwrap());
    let items = collect(transport.read_messages()).await;
    assert_eq!(items.len(), 1);
    assert!(
        items[0]
            .as_ref()
            .err()
            .is_some_and(Error::is_cli_connection)
    );

    let before = transport.write("{}\n").await.unwrap_err();
    assert_eq!(
        connection_error(before),
        "ProcessTransport is not ready for writing"
    );

    transport.connect().await.unwrap();
    let first = transport.read_messages();
    let second = collect(transport.read_messages()).await;
    assert_eq!(second.len(), 1, "{second:?}");
    assert_eq!(
        second[0].as_ref().err().map(Error::kind),
        Some(ErrorKind::NotConnected)
    );
    drop(first);
    transport.close().await.unwrap();
}

#[tokio::test]
async fn blank_and_non_json_lines_are_skipped_and_split_messages_reassembled() {
    let fake = Fake::new(json!({
        "init": false,
        "steps": [
            {"emit_raw": "\n\n[SandboxDebug] Seccomp filtering not available\n"},
            {"emit_raw": "{\"type\": \"assistant\", \"text\": \"hello "},
            {"sleep_ms": 100},
            {"emit_raw": " world\"}\r\nplain text\n"},
            {"emit_raw": "{\"type\": \"result\"}"},
            {"exit": 0},
        ],
    }));
    let transport = SubprocessTransport::new(fake.build());
    transport.connect().await.unwrap();
    let items = collect(transport.read_messages()).await;
    let messages: Vec<Value> = items.into_iter().map(Result::unwrap).collect();
    assert_eq!(
        messages,
        [
            json!({"type": "assistant", "text": "hello  world"}),
            json!({"type": "result"}),
        ]
    );
    transport.close().await.unwrap();
}

#[tokio::test]
async fn a_corrupt_line_yields_a_decode_error_and_ends_the_stream() {
    let fake = Fake::new(json!({
        "init": false,
        "steps": [
            {"emit": {"type": "first"}},
            {"emit_raw": "{\"type\": \"assistant\", broken\n"},
            {"emit": {"type": "never seen"}},
            {"exit": 0},
        ],
    }));
    let transport = SubprocessTransport::new(fake.build());
    transport.connect().await.unwrap();
    let items = collect(transport.read_messages()).await;
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].as_ref().unwrap()["type"], "first");
    let error = items[1].as_ref().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::JsonDecode);
    assert_eq!(error.line(), Some("{\"type\": \"assistant\", broken"));
    transport.close().await.unwrap();
}

#[tokio::test]
async fn an_oversize_message_yields_a_decode_error_and_ends_the_stream() {
    let fake = Fake::new(json!({
        "init": false,
        "steps": [
            {"emit": {"type": "small"}},
            {"emit": {"type": "large", "data": "x".repeat(2000)}},
            {"emit": {"type": "never seen"}},
            {"exit": 0},
        ],
    }));
    let transport = SubprocessTransport::new(fake.options().max_buffer_size(512).build().unwrap());
    transport.connect().await.unwrap();
    let items = collect(transport.read_messages()).await;
    assert_eq!(items.len(), 2);
    let error = items[1].as_ref().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::JsonDecode);
    assert_eq!(
        error.to_string(),
        "Failed to decode JSON: JSON message exceeded maximum buffer size of 512 bytes..."
    );
    transport.close().await.unwrap();
}

#[tokio::test]
async fn a_truncated_final_line_is_dropped_without_error() {
    let fake = Fake::new(json!({
        "init": false,
        "steps": [
            {"emit": {"type": "complete"}},
            {"emit_raw": "{\"type\": \"assis"},
            {"exit": 0},
        ],
    }));
    let transport = SubprocessTransport::new(fake.build());
    transport.connect().await.unwrap();
    let items = collect(transport.read_messages()).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].as_ref().unwrap()["type"], "complete");
    transport.close().await.unwrap();
}

#[tokio::test]
async fn a_non_zero_exit_code_ends_the_stream_with_a_process_error() {
    let fake = Fake::new(json!({"steps": [{"exit": 3}]}));
    let transport = SubprocessTransport::new(fake.build());
    transport.connect().await.unwrap();
    let mut items = collect(transport.read_messages()).await;
    assert_eq!(items.len(), 2);
    let error = items.pop().unwrap().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Process);
    assert_eq!(
        error.to_string(),
        "Command failed with exit code 3 (exit code: 3)"
    );
    assert_eq!(error.exit_code(), Some(3));
    assert_eq!(error.stderr(), None, "stderr was not captured");

    let error = transport.write("{}\n").await.unwrap_err();
    assert_eq!(
        connection_error(error),
        "Cannot write to terminated process (exit code: 3)"
    );
    transport.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_writes_are_serialized() {
    const WRITERS: usize = 24;
    let mut steps: Vec<Value> = (0..WRITERS)
        .map(|_| json!({"expect": {"type": "user"}}))
        .collect();
    steps.push(json!({"emit": {"type": "result", "subtype": "success"}}));
    steps.push(json!({"exit": 0}));
    let fake = Fake::new(json!({"init": false, "steps": steps}));
    let transport = Arc::new(SubprocessTransport::new(fake.build()));
    transport.connect().await.unwrap();

    let writers: Vec<_> = (0..WRITERS)
        .map(|index| {
            let transport = Arc::clone(&transport);
            tokio::spawn(async move {
                let frame = json!({"type": "user", "id": index, "padding": "x".repeat(64 * 1024)});
                transport.write(&format!("{frame}\n")).await
            })
        })
        .collect();
    for writer in writers {
        writer.await.unwrap().unwrap();
    }

    let items = collect(transport.read_messages()).await;
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0].as_ref().unwrap()["type"], "result");
    transport.close().await.unwrap();
}

#[tokio::test]
async fn the_stderr_callback_receives_each_non_empty_line_trimmed() {
    let received = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = Arc::clone(&received);
    let callback = StderrCallback::from_sync(move |line| {
        let first = {
            let mut lines = sink.lock().unwrap();
            lines.push(line.to_owned());
            lines.len() == 1
        };
        assert!(!first, "the first call fails");
    });
    let fake = Fake::new(json!({
        "steps": [
            {"stderr": "first line  \n\n   \nsecond "},
            {"stderr": "half\nlast line without newline"},
            {"wait_for_eof": true},
        ],
    }));
    let transport = SubprocessTransport::new(fake.options().stderr(callback).build().unwrap());
    transport.connect().await.unwrap();

    let deadline = tokio::time::Instant::now() + common::STEP_LIMIT;
    while received.lock().unwrap().len() < 2 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "stderr lines never arrived"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    transport.close().await.unwrap();
    assert_eq!(
        *received.lock().unwrap(),
        ["first line", "second half", "last line without newline"]
    );
}

#[tokio::test]
async fn a_cli_too_old_to_report_its_version_warns_once() {
    let (warnings, _guard) = Warnings::install();
    let init = json!({"type": "system", "subtype": "init"});
    let fake = Fake::new(json!({
        "claude_code_version": null,
        "steps": [{"emit": init}, {"exit": 0}],
    }));
    let transport = SubprocessTransport::new(fake.build());
    transport.connect().await.unwrap();
    let items = collect(transport.read_messages()).await;
    assert_eq!(items.len(), 2);
    transport.close().await.unwrap();

    let messages = warnings.about_the_cli_version();
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].contains("too old to report its version"));
    assert!(messages[0].contains("Minimum required version is 2.0.0"));
    assert!(messages[0].contains(&fake_claude().display().to_string()));
}

async fn version_warnings(version: &str) -> Vec<String> {
    let (warnings, _guard) = Warnings::install();
    let fake = Fake::new(json!({"claude_code_version": version, "steps": [{"exit": 0}]}));
    let transport = SubprocessTransport::new(fake.build());
    transport.connect().await.unwrap();
    collect(transport.read_messages()).await;
    transport.close().await.unwrap();
    warnings.about_the_cli_version()
}

#[tokio::test]
async fn the_tested_cli_version_does_not_warn() {
    assert_eq!(
        version_warnings(claude_agent_rust_sdk::CLI_VERSION).await,
        Vec::<String>::new()
    );
}

#[tokio::test]
async fn a_cli_older_or_newer_than_the_tested_version_warns_once() {
    let older = version_warnings("2.0.20").await;
    assert_eq!(older.len(), 1, "{older:?}");
    assert!(
        older[0].starts_with("Claude Code 2.0.20 at ")
            && older[0].contains(&format!(
                "is older than {}",
                claude_agent_rust_sdk::CLI_VERSION
            )),
        "{}",
        older[0]
    );
    assert!(older[0].contains("Update Claude Code"), "{}", older[0]);
    assert!(
        !older
            .iter()
            .any(|message| message.contains("verbatim_prompts")),
        "verbatim_prompts is off, so its warning is not logged"
    );

    let newer = version_warnings("99.99.99").await;
    assert_eq!(newer.len(), 1, "{newer:?}");
    assert!(
        newer[0].contains(&format!(
            "is newer than {}",
            claude_agent_rust_sdk::CLI_VERSION
        )),
        "{}",
        newer[0]
    );
}

#[tokio::test]
async fn an_untested_cli_warns_once_per_process_not_once_per_session() {
    let (warnings, _guard) = Warnings::install();
    for _ in 0..3 {
        let fake = Fake::new(json!({"claude_code_version": "99.0.1", "steps": [{"exit": 0}]}));
        let transport = SubprocessTransport::new(fake.build());
        transport.connect().await.unwrap();
        collect(transport.read_messages()).await;
        transport.close().await.unwrap();
    }
    let messages = warnings.about_the_cli_version();
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].contains("99.0.1"), "{}", messages[0]);
}

#[tokio::test]
async fn verbatim_prompts_warns_on_a_cli_that_ignores_it() {
    let (warnings, _guard) = Warnings::install();
    for version in ["2.1.247", "2.1.248"] {
        let fake = Fake::new(json!({"claude_code_version": version, "steps": [{"exit": 0}]}));
        let options = fake.options().verbatim_prompts(true).build().unwrap();
        let transport = SubprocessTransport::new(options);
        transport.connect().await.unwrap();
        collect(transport.read_messages()).await;
        transport.close().await.unwrap();
    }
    let messages: Vec<String> = warnings
        .about_the_cli_version()
        .into_iter()
        .filter(|message| message.contains("verbatim_prompts is enabled"))
        .collect();
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].contains("version 2.1.247"));
    assert!(messages[0].contains("2.1.248 or later is required"));
}

#[derive(Default)]
struct LoopbackTransport {
    connected: Mutex<bool>,
    written: Mutex<Vec<Value>>,
}

impl Transport for LoopbackTransport {
    async fn connect(&self) -> claude_agent_rust_sdk::Result<()> {
        *self.connected.lock().unwrap() = true;
        Ok(())
    }

    async fn write(&self, data: &str) -> claude_agent_rust_sdk::Result<()> {
        let frame =
            serde_json::from_str(data.trim()).map_err(|source| Error::json_decode(data, source))?;
        self.written.lock().unwrap().push(frame);
        Ok(())
    }

    fn read_messages(&self) -> MessageStream {
        let echoed: Vec<claude_agent_rust_sdk::Result<Value>> = self
            .written
            .lock()
            .unwrap()
            .iter()
            .map(|frame| Ok(json!({"type": "echo", "frame": frame})))
            .collect();
        Box::pin(futures_util::stream::iter(echoed))
    }

    async fn close(&self) -> claude_agent_rust_sdk::Result<()> {
        *self.connected.lock().unwrap() = false;
        Ok(())
    }

    fn is_ready(&self) -> bool {
        *self.connected.lock().unwrap()
    }

    async fn end_input(&self) -> claude_agent_rust_sdk::Result<()> {
        Ok(())
    }
}

async fn drive(transport: SharedTransport, frame: Value) -> Vec<Value> {
    transport.connect().await.unwrap();
    assert!(transport.is_ready());
    transport.write(&format!("{frame}\n")).await.unwrap();
    transport.end_input().await.unwrap();
    let messages: Vec<Value> = transport
        .read_messages()
        .map(Result::unwrap)
        .collect()
        .await;
    transport.close().await.unwrap();
    assert!(!transport.is_ready());
    messages
}

#[tokio::test]
async fn custom_and_subprocess_transports_are_interchangeable_behind_the_shared_handle() {
    let frame = json!({"type": "user", "message": "hi"});

    let custom = drive(LoopbackTransport::default().into(), frame.clone()).await;
    assert_eq!(custom, [json!({"type": "echo", "frame": frame})]);

    let fake = Fake::new(json!({
        "init": false,
        "steps": [{"expect": {"type": "user"}}, {"emit": {"type": "echo"}}],
    }));
    let subprocess = drive(SubprocessTransport::new(fake.build()).into(), frame).await;
    assert_eq!(subprocess, [json!({"type": "echo"})]);
}

#[cfg(windows)]
#[tokio::test]
async fn a_batch_script_is_refused_on_windows_and_nothing_is_spawned() {
    let directory = tempfile::tempdir().unwrap();
    let marker = directory.path().join("executed.txt");
    for name in ["claude.cmd", "claude.bat", "claude.CMD"] {
        let script = directory.path().join(name);
        std::fs::write(
            &script,
            format!("@echo off\r\necho ran> \"{}\"\r\n", marker.display()),
        )
        .unwrap();
        let options = claude_agent_rust_sdk::ClaudeAgentOptions::builder()
            .cli_path(&script)
            .build()
            .unwrap();
        let transport = SubprocessTransport::new(options);
        let message = connection_error(transport.connect().await.unwrap_err());
        assert!(message.contains("batch script"), "{message}");
        assert_eq!(transport.process_id(), None);
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!marker.exists());
}

#[cfg(windows)]
#[tokio::test]
async fn a_resume_value_with_cmd_metacharacters_fails_connect_on_windows() {
    for value in [
        "x&calc", "x|whoami", "x<in", "x>out", "x^y", "x%PATH%y", "x!V!y", "x\"y", "x\ny",
    ] {
        let options = stand_in_options().resume(value).build().unwrap();
        let transport = SubprocessTransport::new(options);
        let error = transport.connect().await.unwrap_err();
        assert!(error.kind() == ErrorKind::Config, "{value:?}: {error:?}");
        assert_eq!(transport.process_id(), None);
    }
}

#[cfg(unix)]
fn command_output(program: &str, arguments: &[&str]) -> String {
    let output = std::process::Command::new(program)
        .args(arguments)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{program} {arguments:?}: {output:?}"
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// Starts the CLI as `nobody`.
///
/// As root, the child runs with the user id, the primary group, and on
/// Linux the groups the group database lists for `nobody`, as `id -G`
/// prints them, not those of root. Without privilege
/// the change of identity cannot succeed, so the test checks the spawn is
/// refused with a permission error: a child that starts anyway was never
/// asked to change user or group. The `gates` job of `ci.yml` also runs it
/// with `sudo` on Linux, so the root branch runs on every push.
#[cfg(unix)]
#[tokio::test]
async fn the_process_runs_as_the_requested_user() {
    let started_as_root = command_output("id", &["-u"]) == "0";
    let user = "nobody";
    assert_ne!(
        command_output("id", &["-un"]),
        user,
        "run this test as a user other than {user}"
    );
    let cli_path = shared_fake_claude();
    let options = claude_agent_rust_sdk::ClaudeAgentOptions::builder()
        .cli_path(cli_path.path().join("claude"))
        .user(user)
        .build()
        .unwrap();
    let transport = SubprocessTransport::new(options);

    if !started_as_root {
        let Err(error) = transport.connect().await else {
            panic!("an unprivileged process started the CLI although {user} was requested");
        };
        assert_eq!(error.kind(), ErrorKind::Spawn, "{error:?}");
        let source = std::error::Error::source(&error)
            .and_then(|source| source.downcast_ref::<std::io::Error>())
            .unwrap_or_else(|| panic!("no I/O source in {error:?}"));
        assert_eq!(
            source.kind(),
            std::io::ErrorKind::PermissionDenied,
            "an unprivileged process can only start as {user} if the identity change was \
             never asked: {error:?}"
        );
        assert_eq!(transport.process_id(), None);
        return;
    }

    transport.connect().await.unwrap();
    let pid = transport.process_id().unwrap().to_string();
    assert_eq!(
        command_output("ps", &["-o", "uid=", "-p", &pid]),
        command_output("id", &["-u", user])
    );
    assert_eq!(
        command_output("ps", &["-o", "gid=", "-p", &pid]),
        command_output("id", &["-g", user])
    );
    if cfg!(target_os = "linux") {
        let status = std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap();
        let groups = status
            .lines()
            .find_map(|line| line.strip_prefix("Groups:"))
            .unwrap();
        let sorted = |text: &str| {
            let mut ids: Vec<u32> = text
                .split_whitespace()
                .map(|id| id.parse().unwrap())
                .collect();
            ids.sort_unstable();
            ids.dedup();
            ids
        };
        assert_eq!(
            sorted(groups),
            sorted(&command_output("id", &["-G", user])),
            "the child does not hold the groups of {user}"
        );
    }
    transport.close().await.unwrap();
}

/// A copy of the fake CLI in a directory every user can read and search,
/// so a child that runs as another user can still start it.
#[cfg(unix)]
fn shared_fake_claude() -> tempfile::TempDir {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    std::fs::set_permissions(directory.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::copy(fake_claude(), directory.path().join("claude")).unwrap();
    directory
}

#[cfg(unix)]
#[tokio::test]
async fn the_process_runs_as_the_current_user_when_it_is_named() {
    let user = command_output("id", &["-un"]);
    let cli_path = shared_fake_claude();
    let options = claude_agent_rust_sdk::ClaudeAgentOptions::builder()
        .cli_path(cli_path.path().join("claude"))
        .user(user)
        .build()
        .unwrap();
    let transport = SubprocessTransport::new(options);
    transport.connect().await.unwrap();
    let pid = transport.process_id().unwrap().to_string();
    assert_eq!(
        command_output("ps", &["-o", "uid=", "-p", &pid]),
        command_output("id", &["-u"])
    );
    assert_eq!(
        command_output("ps", &["-o", "gid=", "-p", &pid]),
        command_output("id", &["-g"])
    );
    transport.close().await.unwrap();
}

#[cfg(unix)]
#[tokio::test]
async fn an_unknown_user_fails_connect_and_nothing_is_spawned() {
    let options = stand_in_options()
        .user("claude-agent-rust-sdk-no-such-user")
        .build()
        .unwrap();
    let transport = SubprocessTransport::new(options);
    let error = transport.connect().await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Spawn);
    assert_eq!(error.to_string(), "Failed to start Claude Code");
    assert_eq!(
        std::error::Error::source(&error)
            .map(ToString::to_string)
            .as_deref(),
        Some("unknown user: claude-agent-rust-sdk-no-such-user")
    );
    assert_eq!(transport.process_id(), None);
    assert!(!transport.is_ready());
}

#[cfg(windows)]
#[tokio::test]
async fn the_user_option_is_refused_on_windows_and_nothing_is_spawned() {
    let options = stand_in_options().user("claude").build().unwrap();
    let transport = SubprocessTransport::new(options);
    let error = transport.connect().await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Spawn);
    assert_eq!(error.to_string(), "Failed to start Claude Code");
    assert_eq!(
        std::error::Error::source(&error)
            .map(ToString::to_string)
            .as_deref(),
        Some("the user option is not supported on this platform")
    );
    assert_eq!(transport.process_id(), None);
    assert!(!transport.is_ready());
}

const CONSOLE_HOST_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_CONSOLE_HOST";

#[test]
fn host_process_for_the_console_window_test() {
    if std::env::var_os(CONSOLE_HOST_VARIABLE).is_none() {
        return;
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let transport = SubprocessTransport::new(stand_in_options().build().unwrap());
        transport.connect().await.unwrap();
        let mut stream = transport.read_messages();
        let init = next_message(&mut stream).await;
        println!("console-window={}", init["fake_console_window"]);
        transport.close().await.unwrap();
    });
}

#[cfg(windows)]
#[test]
fn the_process_gets_no_console_window_even_when_its_parent_has_one() {
    use std::os::windows::process::CommandExt;

    const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;

    let mut host = std::process::Command::new(std::env::current_exe().unwrap());
    host.args([
        "host_process_for_the_console_window_test",
        "--exact",
        "--nocapture",
        "--test-threads=1",
    ]);
    host.env(CONSOLE_HOST_VARIABLE, "1");
    host.creation_flags(CREATE_NEW_CONSOLE);
    let output = host.output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("console-window=false"), "{stdout}");
}

const STDERR_HOST_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_STDERR_HOST_SCENARIO";
const STDERR_MARKER: &str = "inherited-stderr-marker-5c1e";

#[test]
fn host_process_for_the_inherited_stderr_test() {
    let Some(scenario) = std::env::var_os(STDERR_HOST_VARIABLE) else {
        return;
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let options = common::options_for(std::path::Path::new(&scenario))
            .build()
            .unwrap();
        let transport = SubprocessTransport::new(options);
        transport.connect().await.unwrap();
        collect(transport.read_messages()).await;
        transport.close().await.unwrap();
    });
}

#[test]
fn without_a_callback_the_error_output_is_inherited_not_piped() {
    let fake = Fake::new(json!({
        "steps": [{"stderr": format!("{STDERR_MARKER}\n")}, {"exit": 0}],
    }));
    let mut host = std::process::Command::new(std::env::current_exe().unwrap());
    host.args([
        "host_process_for_the_inherited_stderr_test",
        "--exact",
        "--nocapture",
        "--test-threads=1",
    ]);
    host.env(STDERR_HOST_VARIABLE, &fake.scenario);
    let output = host.output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(STDERR_MARKER),
        "the marker did not reach the inherited error output: {output:?}"
    );
}

const SHADOWED_WARNING: &str = "can_use_tool will not be invoked for";

fn with_permission_callback(builder: ClaudeAgentOptionsBuilder) -> ClaudeAgentOptionsBuilder {
    builder.can_use_tool(
        |_tool: String, _input: Value, _context: ToolPermissionContext| async {
            Ok::<_, BoxError>(PermissionResult::allow())
        },
    )
}

fn shadowed_warnings(warnings: &Warnings) -> Vec<String> {
    warnings
        .all()
        .into_iter()
        .filter(|message| message.contains(SHADOWED_WARNING))
        .collect()
}

fn one_turn() -> Fake {
    Fake::new(json!({
        "auto_reply": true,
        "steps": [
            {"expect": {"type": "user"}},
            {"emit": {"type": "result", "subtype": "success", "duration_ms": 1, "duration_api_ms": 1,
                      "is_error": false, "num_turns": 1, "session_id": "s", "result": "ok"}},
        ],
    }))
}

#[tokio::test]
async fn building_options_with_a_shadowed_permission_callback_is_silent() {
    let (warnings, _guard) = Warnings::install();
    let options = with_permission_callback(stand_in_options())
        .allowed_tools(["Read"])
        .permission_mode(PermissionMode::BypassPermissions)
        .build()
        .unwrap();
    assert!(options.can_use_tool_shadowed_warning().is_some());
    assert_eq!(warnings.all(), Vec::<String>::new());
}

#[tokio::test]
async fn connect_warns_once_when_the_permission_callback_is_shadowed() {
    let (warnings, _guard) = Warnings::install();
    let fake = Fake::new(json!({"auto_reply": true, "steps": []}));
    let options = with_permission_callback(fake.options())
        .allowed_tools(["Read", "Bash(ls:*)"])
        .build()
        .unwrap();
    let client = ClaudeSdkClient::new(options);
    client.connect().await.unwrap();
    client.disconnect().await.unwrap();

    let messages = shadowed_warnings(&warnings);
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].starts_with("can_use_tool will not be invoked for: Read."));
}

#[tokio::test]
async fn the_shadow_warning_has_its_own_target_and_code_so_it_can_be_filtered_alone() {
    let (warnings, _guard) = Warnings::install();
    let fake = Fake::new(json!({"auto_reply": true, "steps": []}));
    let options = with_permission_callback(fake.options())
        .allowed_tools(["Read"])
        .build()
        .unwrap();
    let client = ClaudeSdkClient::new(options);
    client.connect().await.unwrap();
    client.disconnect().await.unwrap();

    let tagged: Vec<_> = warnings
        .tagged()
        .into_iter()
        .filter(|event| event.message.contains(SHADOWED_WARNING))
        .collect();
    assert_eq!(tagged.len(), 1, "{tagged:?}");
    assert_eq!(
        tagged[0].target,
        "claude_agent_rust_sdk::can_use_tool_shadowed"
    );
    assert_eq!(
        tagged[0].code.as_deref(),
        Some("CLAUDE_SDK_CAN_USE_TOOL_SHADOWED")
    );
}

#[tokio::test]
async fn options_that_fail_validation_at_connect_do_not_warn_first() {
    let (warnings, _guard) = Warnings::install();
    let fake = Fake::new(json!({"auto_reply": true, "steps": []}));
    let mut options = with_permission_callback(fake.options())
        .allowed_tools(["Read"])
        .build()
        .unwrap();
    options.permission_prompt_tool_name = Some("mcp__perm__ask".to_owned());
    let client = ClaudeSdkClient::new(options);
    let error = client.connect().await.unwrap_err();
    assert_eq!(
        error.kind(),
        claude_agent_rust_sdk::ErrorKind::Config,
        "{error}"
    );
    assert_eq!(shadowed_warnings(&warnings), Vec::<String>::new());
}

#[tokio::test]
async fn the_shadow_warning_is_logged_again_on_every_session() {
    let (warnings, _guard) = Warnings::install();
    let fake = Fake::new(json!({"auto_reply": true, "steps": []}));
    let options = with_permission_callback(fake.options())
        .allowed_tools(["Read"])
        .build()
        .unwrap();
    for _ in 0..2 {
        let client = ClaudeSdkClient::new(options.clone());
        client.connect().await.unwrap();
        client.disconnect().await.unwrap();
    }

    let messages = shadowed_warnings(&warnings);
    assert_eq!(messages.len(), 2, "{messages:?}");
    assert_eq!(messages[0], messages[1]);
}

#[tokio::test]
async fn connect_is_silent_when_only_specifier_entries_are_allowed() {
    let (warnings, _guard) = Warnings::install();
    let fake = Fake::new(json!({"auto_reply": true, "steps": []}));
    let options = with_permission_callback(fake.options())
        .allowed_tools(["Bash(ls:*)", "Read(/tmp/**)"])
        .build()
        .unwrap();
    let client = ClaudeSdkClient::new(options);
    client.connect().await.unwrap();
    client.disconnect().await.unwrap();

    assert_eq!(shadowed_warnings(&warnings), Vec::<String>::new());
}

#[tokio::test]
async fn query_warns_about_a_shadowed_permission_callback_before_connecting() {
    let (warnings, _guard) = Warnings::install();
    let directory = tempfile::tempdir().unwrap();
    let options = with_permission_callback(claude_agent_rust_sdk::ClaudeAgentOptions::builder())
        .cli_path(directory.path().join("claude-is-not-here"))
        .allowed_tools(["Write"])
        .build()
        .unwrap();

    let items: Vec<_> = query("Hello", options).collect().await;

    assert!(matches!(items.as_slice(), [Err(error)] if error.kind() == ErrorKind::CliNotFound));
    let [Err(error)] = items.as_slice() else {
        unreachable!()
    };
    assert!(error.is_cli_connection(), "{error:?}");
    assert!(!error.is_process(), "{error:?}");
    let messages = shadowed_warnings(&warnings);
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(messages[0].starts_with("can_use_tool will not be invoked for: Write."));
}

#[tokio::test]
async fn query_is_silent_for_accept_edits_with_specifier_entries() {
    let (warnings, _guard) = Warnings::install();
    let fake = one_turn();
    let options = with_permission_callback(fake.options())
        .permission_mode(PermissionMode::AcceptEdits)
        .allowed_tools(["Bash(ls:*)"])
        .build()
        .unwrap();

    let items: Vec<_> = query("Hello", options).collect().await;

    assert!(items.iter().all(Result::is_ok), "{items:?}");
    assert_eq!(shadowed_warnings(&warnings), Vec::<String>::new());
}

#[tokio::test]
async fn a_run_of_spaces_spanning_several_reads_is_delivered_intact() {
    let content = format!("S{}E", " ".repeat(400_000));
    let fake = Fake::new(json!({
        "init": false,
        "steps": [{"emit": {"type": "assistant", "data": content}}, {"exit": 0}],
    }));
    let transport = SubprocessTransport::new(fake.build());
    transport.connect().await.unwrap();
    let messages = collect(transport.read_messages()).await;
    transport.close().await.unwrap();

    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].as_ref().unwrap()["data"], content.as_str());
}

/// Upstream waits 5 s for the write lock, then closes stdin anyway, so a
/// CLI that stopped reading for longer still gets its end of input when it
/// reads again, within the 5 s grace before `SIGTERM`.
#[tokio::test]
async fn close_ends_stdin_even_while_a_write_is_blocked_on_a_full_pipe() {
    let fake = Fake::new(json!({
        "init": false,
        "stdin_pause": {"after_lines": 1, "ms": 6500},
        "steps": [],
    }));
    let record = fake.directory.path().join("record.jsonl");
    let options = fake
        .options()
        .env_var("FAKE_CLAUDE_RECORD", record.to_string_lossy())
        .build()
        .unwrap();
    let transport = Arc::new(SubprocessTransport::new(options));
    transport.connect().await.unwrap();
    transport
        .write("{\"type\": \"keep_alive\"}\n")
        .await
        .unwrap();

    let writer = {
        let transport = Arc::clone(&transport);
        tokio::spawn(async move {
            let frame = json!({"type": "user", "message": {"content": "x".repeat(1_000_000)}});
            transport.write(&format!("{frame}\n")).await
        })
    };
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!writer.is_finished(), "the pipe was expected to be full");
    transport.close().await.unwrap();
    assert!(writer.await.unwrap().is_err());

    let records = std::fs::read_to_string(&record).unwrap();
    assert!(
        records
            .lines()
            .any(|line| serde_json::from_str::<Value>(line).unwrap()["record"] == "stdin_eof"),
        "the CLI never saw the end of its input:\n{records}"
    );
}

#[tokio::test]
async fn a_dropped_write_never_cuts_a_frame_the_cli_reads() {
    let fake = Fake::new(json!({
        "auto_reply": true,
        "stdin_pause": {"after_lines": 1, "ms": 1500},
        "steps": [
            {"expect": {"type": "user", "message": {"content": "next"}}, "timeout_ms": 20_000},
            {"emit": {"type": "result", "subtype": "success", "duration_ms": 1, "duration_api_ms": 1,
                      "is_error": false, "num_turns": 1, "session_id": "s", "result": "done"}},
        ],
    }));
    let record = fake.directory.path().join("record.jsonl");
    let options = fake
        .options()
        .env_var("FAKE_CLAUDE_RECORD", record.to_string_lossy())
        .build()
        .unwrap();
    let client = ClaudeSdkClient::new(options);
    client.connect().await.unwrap();

    let big = "x".repeat(1_000_000);
    let cut_short =
        tokio::time::timeout(Duration::from_millis(300), client.query(big.as_str())).await;
    assert!(cut_short.is_err(), "the pipe was expected to be full");
    client.query("next").await.unwrap();
    let mut messages = client.receive_response();
    let mut last = None;
    while let Some(message) = tokio::time::timeout(common::STEP_LIMIT, messages.next())
        .await
        .unwrap()
    {
        last = Some(message.unwrap());
    }
    drop(messages);
    client.disconnect().await.unwrap();

    assert!(matches!(
        last,
        Some(claude_agent_rust_sdk::Message::Result(_))
    ));
    let records: Vec<Value> = std::fs::read_to_string(&record)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert!(
        records.iter().all(|record| record["record"] != "stdin_raw"),
        "the CLI read a line that is not JSON"
    );
    let prompts: Vec<usize> = records
        .iter()
        .filter(|record| record["frame"]["type"] == "user")
        .map(|record| {
            record["frame"]["message"]["content"]
                .as_str()
                .unwrap()
                .len()
        })
        .collect();
    assert_eq!(
        prompts,
        [1_000_000, 4],
        "both prompts arrive whole and in order"
    );
}

#[tokio::test]
async fn a_lone_surrogate_escape_from_the_cli_does_not_end_the_session() {
    let fake = Fake::new(json!({
        "auto_reply": true,
        "steps": [
            {"expect": {"type": "user"}},
            {"emit_raw": "{\"type\":\"assistant\",\"message\":{\"role\":\"assistant\",\"model\":\"m\",\"content\":[{\"type\":\"text\",\"text\":\"cut \\ud83d\"}]},\"parent_tool_use_id\":null,\"session_id\":\"s\"}\n"},
            {"emit": {"type": "result", "subtype": "success", "duration_ms": 1, "duration_api_ms": 1,
                      "is_error": false, "num_turns": 1, "session_id": "s", "result": "done"}},
        ],
    }));
    let messages: Vec<_> = tokio::time::timeout(
        common::STEP_LIMIT,
        query("Hi", fake.build()).collect::<Vec<_>>(),
    )
    .await
    .unwrap();
    let texts: Vec<String> = messages
        .iter()
        .filter_map(|message| match message {
            Ok(claude_agent_rust_sdk::Message::Assistant(assistant)) => {
                Some(format!("{:?}", assistant.content))
            }
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 1, "{messages:?}");
    assert!(texts[0].contains("cut \u{fffd}"), "{texts:?}");
    assert!(matches!(
        messages.last(),
        Some(Ok(claude_agent_rust_sdk::Message::Result(_)))
    ));
}

#[tokio::test]
async fn a_failed_process_keeps_the_last_lines_of_its_captured_error_output() {
    let fake = Fake::new(json!({
        "steps": [
            {"stderr": "Starting\n"},
            {"stderr": "Error: invalid API key\n"},
            {"exit": 1},
        ],
    }));
    let callback = StderrCallback::new(async |_line: String| {});
    let transport = SubprocessTransport::new(fake.options().stderr(callback).build().unwrap());
    transport.connect().await.unwrap();
    let items = collect(transport.read_messages()).await;
    let error = items.last().unwrap().as_ref().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Process);
    assert_eq!(error.stderr(), Some("Starting\nError: invalid API key"));
    assert_eq!(
        error.to_string(),
        "Command failed with exit code 1 (exit code: 1)",
        "the error output stays out of the text, so a log never holds it"
    );
    transport.close().await.unwrap();
}

#[tokio::test]
async fn invalid_utf8_from_the_cli_is_replaced_and_does_not_end_the_session() {
    let bad_line: Vec<u8> = vec![
        123, 34, 116, 121, 112, 101, 34, 58, 34, 97, 115, 115, 105, 115, 116, 97, 110, 116, 34, 44,
        34, 109, 101, 115, 115, 97, 103, 101, 34, 58, 123, 34, 114, 111, 108, 101, 34, 58, 34, 97,
        115, 115, 105, 115, 116, 97, 110, 116, 34, 44, 34, 109, 111, 100, 101, 108, 34, 58, 34,
        109, 34, 44, 34, 99, 111, 110, 116, 101, 110, 116, 34, 58, 91, 123, 34, 116, 121, 112, 101,
        34, 58, 34, 116, 101, 120, 116, 34, 44, 34, 116, 101, 120, 116, 34, 58, 34, 98, 97, 100,
        32, 255, 32, 98, 121, 116, 101, 34, 125, 93, 125, 44, 34, 112, 97, 114, 101, 110, 116, 95,
        116, 111, 111, 108, 95, 117, 115, 101, 95, 105, 100, 34, 58, 110, 117, 108, 108, 44, 34,
        115, 101, 115, 115, 105, 111, 110, 95, 105, 100, 34, 58, 34, 115, 34, 125, 10,
    ];
    let fake = Fake::new(json!({
        "auto_reply": true,
        "steps": [
            {"expect": {"type": "user"}},
            {"emit_raw": bad_line},
            {"emit": {"type": "result", "subtype": "success", "duration_ms": 1, "duration_api_ms": 1,
                      "is_error": false, "num_turns": 1, "session_id": "s", "result": "done"}},
        ],
    }));
    let messages: Vec<_> = tokio::time::timeout(
        common::STEP_LIMIT,
        query("Hi", fake.build()).collect::<Vec<_>>(),
    )
    .await
    .unwrap();
    let texts: Vec<String> = messages
        .iter()
        .filter_map(|message| match message {
            Ok(claude_agent_rust_sdk::Message::Assistant(assistant)) => {
                Some(format!("{:?}", assistant.content))
            }
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 1, "{messages:?}");
    assert!(texts[0].contains("bad \u{fffd} byte"), "{texts:?}");
    assert!(matches!(
        messages.last(),
        Some(Ok(claude_agent_rust_sdk::Message::Result(_)))
    ));
}

/// Upstream `test_query_with_async_iterable`: the CLI process reads its
/// input to the end before it answers, so the result arrives only once the
/// query has closed stdin after the last input message.
#[tokio::test]
async fn a_streamed_prompt_reaches_a_cli_process_whose_answer_waits_for_stdin_to_close() {
    let fake = Fake::new(json!({
        "auto_reply": true,
        "steps": [
            {"expect": {"type": "user", "message": {"content": "First"}}},
            {"expect": {"type": "user", "message": {"content": "Second"}}},
            {"wait_for_eof": true},
            {"emit": {
                "type": "result", "subtype": "success", "duration_ms": 100,
                "duration_api_ms": 50, "is_error": false, "num_turns": 1,
                "session_id": "test", "total_cost_usd": 0.001,
            }},
            {"exit": 0},
        ],
    }));
    let prompt = claude_agent_rust_sdk::Prompt::stream(futures_util::stream::iter([
        claude_agent_rust_sdk::InputMessage::user("First"),
        claude_agent_rust_sdk::InputMessage::user("Second"),
    ]));
    let items: Vec<_> = tokio::time::timeout(
        common::STEP_LIMIT,
        query(prompt, fake.options().build().unwrap()).collect(),
    )
    .await
    .expect("the query ends");
    let messages: Vec<_> = items
        .into_iter()
        .map(Result::unwrap)
        .filter(|message| !matches!(message, claude_agent_rust_sdk::Message::System(_)))
        .collect();
    assert_eq!(messages.len(), 1, "{messages:?}");
    let claude_agent_rust_sdk::Message::Result(result) = &messages[0] else {
        panic!("a result: {messages:?}");
    };
    assert_eq!(result.subtype, "success");
}

/// Stores only what is required, so `continue_conversation` cannot list.
#[derive(Clone, Default)]
struct AppendOnlyStore;

impl claude_agent_rust_sdk::SessionStore for AppendOnlyStore {
    async fn append(
        &self,
        _key: &claude_agent_rust_sdk::SessionKey,
        _entries: &[claude_agent_rust_sdk::SessionStoreEntry],
    ) -> Result<(), claude_agent_rust_sdk::SessionStoreError> {
        Ok(())
    }

    async fn load(
        &self,
        _key: &claude_agent_rust_sdk::SessionKey,
    ) -> Result<
        Option<Vec<claude_agent_rust_sdk::SessionStoreEntry>>,
        claude_agent_rust_sdk::SessionStoreError,
    > {
        Ok(None)
    }
}

/// Upstream checks the session store and resumes before it configures the
/// permission callback, which is where it warns: a connect the store check
/// refuses logs no shadowing warning.
#[tokio::test]
async fn a_connect_refused_by_the_store_check_logs_no_shadowing_warning() {
    let (warnings, _guard) = Warnings::install();
    let fake = Fake::new(json!({"auto_reply": true, "steps": []}));
    let options = with_permission_callback(fake.options())
        .allowed_tools(["Read"])
        .session_store(AppendOnlyStore)
        .continue_conversation(true)
        .build()
        .unwrap();
    let error = ClaudeSdkClient::new(options).connect().await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Config, "{error}");
    assert_eq!(shadowed_warnings(&warnings), Vec::<String>::new());
}

/// Upstream decodes the error output of the CLI with `errors="replace"`:
/// a line that is not UTF-8 reaches the callback with U+FFFD in place of
/// the bad bytes, and the next line is read as usual.
#[tokio::test]
async fn a_stderr_line_that_is_not_utf8_reaches_the_callback_with_replacement_characters() {
    let received = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = Arc::clone(&received);
    let callback = StderrCallback::from_sync(move |line| {
        sink.lock().unwrap().push(line.to_owned());
    });
    let fake = Fake::new(json!({
        "steps": [
            {"stderr": [98, 97, 100, 32, 255, 32, 98, 121, 116, 101, 10]},
            {"stderr": "next line\n"},
            {"wait_for_eof": true},
        ],
    }));
    let transport = SubprocessTransport::new(fake.options().stderr(callback).build().unwrap());
    transport.connect().await.unwrap();
    let deadline = tokio::time::Instant::now() + common::STEP_LIMIT;
    while received.lock().unwrap().len() < 2 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "stderr lines never arrived"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    transport.close().await.unwrap();
    assert_eq!(
        *received.lock().unwrap(),
        ["bad \u{fffd} byte", "next line"]
    );
}
