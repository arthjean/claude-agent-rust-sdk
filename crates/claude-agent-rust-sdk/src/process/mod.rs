//! Spawning and supervision of the CLI process, or of its process tree.
//!
//! A supervisor task owns the child. It publishes the exit code, and runs
//! the bounded shutdown when asked to or when every handle to the process
//! is dropped: wait, then terminate, then kill, each step limited to
//! [`SHUTDOWN_STEP`]. Because the task is detached, the shutdown finishes
//! even when the caller that requested it is cancelled.
//!
//! What the steps signal follows [`ProcessScope`]:
//!
//! - [`ProcessScope::Child`], the default, follows both references. The
//!   Python SDK starts the CLI with `anyio.open_process` and no new
//!   session, group or creation flag (`subprocess_cli.py:828-836`), closes
//!   it with `terminate()` then `kill()` on the child only (`:984-1001`),
//!   and at interpreter exit sends `SIGTERM` to each live child, or calls
//!   `terminate()` on Windows (`:68-82`). The TypeScript SDK 0.3.335 spawns
//!   with `stdio:["pipe","pipe","pipe"]` and no `detached`, closes with
//!   `kill("SIGTERM")` then `kill("SIGKILL")` on the child, and at exit
//!   sends `SIGTERM`, or on Windows ends the child's stdin
//!   (`try{e.stdin.end()}catch{}else e.kill("SIGTERM")`), which the crate
//!   follows (the parity rule's R3(a)): Windows closes the pipe to the
//!   CLI's input when the program exits.
//! - [`ProcessScope::Tree`] keeps the tree supervision that was the
//!   default before [`ProcessScope`] existed: an own process group
//!   signaled as a whole, the parent-death signal on Linux, and on Windows a kill-on-close Job Object, a hidden console
//!   window and an own console process group.
//!
//! With either scope the crate keeps one guard neither reference has
//! (clause R0(e) of the parity rule): a transport or session the program
//! drops without closing still ends the CLI process, through the shutdown
//! above, where the Python SDK leaves it running until the interpreter
//! exits. When the task itself is dropped, as when the runtime shuts down
//! because the program returns from `main`, nothing can wait any more: on
//! Unix the CLI (with [`ProcessScope::Tree`], its group) gets `SIGTERM`, so
//! it ends its transcript and exits, and the child is not killed on drop;
//! on Windows the child is killed on drop (with [`ProcessScope::Tree`], the
//! Job Object, closed with its handle, ends every process at once).

pub(crate) mod sys;

use std::io;
use std::process::ExitStatus;
use std::time::Duration;

use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command};
use tokio::sync::{oneshot, watch};
use tokio::time::{Instant, timeout, timeout_at};

use sys::ProcessTree;

#[cfg(any(windows, test))]
use crate::cli::Platform;
use crate::types::ProcessScope;

pub(crate) use sys::run_as_user;

pub(crate) const SHUTDOWN_STEP: Duration = Duration::from_secs(5);
const UNKNOWN_EXIT_CODE: i32 = -1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Exit {
    pub(crate) code: i32,
    pub(crate) forced: bool,
}

#[derive(Debug)]
pub(crate) struct ProcessHandle {
    shutdown: Option<oneshot::Sender<()>>,
    exit: watch::Receiver<Option<Exit>>,
    id: Option<u32>,
}

impl ProcessHandle {
    pub(crate) fn id(&self) -> Option<u32> {
        self.id
    }

    pub(crate) fn exit(&self) -> watch::Receiver<Option<Exit>> {
        self.exit.clone()
    }

    pub(crate) async fn shut_down(mut self, deadline: Instant) -> Option<Exit> {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        match timeout_at(deadline, self.exit.wait_for(Option::is_some)).await {
            Ok(Ok(exit)) => *exit,
            _ => None,
        }
    }
}

pub(crate) async fn wait_for_exit_code(exit: &mut watch::Receiver<Option<Exit>>) -> i32 {
    match exit.wait_for(Option::is_some).await {
        Ok(exit) => exit.map_or(UNKNOWN_EXIT_CODE, |exit| exit.code),
        Err(_) => UNKNOWN_EXIT_CODE,
    }
}

pub(crate) struct Spawned {
    pub(crate) streams: Streams,
    pub(crate) handle: ProcessHandle,
}

pub(crate) struct Streams {
    pub(crate) stdin: Option<ChildStdin>,
    pub(crate) stdout: Option<ChildStdout>,
    pub(crate) stderr: Option<ChildStderr>,
}

/// `CREATE_NO_WINDOW`: the child gets no console, not even a hidden one.
#[cfg(any(windows, test))]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// `CREATE_NEW_PROCESS_GROUP`: the child leads its own console process
/// group, so a Ctrl+C typed in the console does not reach it.
#[cfg(any(windows, test))]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

/// The creation flags the CLI is started with on `platform`. With
/// [`ProcessScope::Child`] Windows gets none, as the Python SDK passes none:
/// the CLI shares the program's console and console process group. Other
/// platforms have no creation flags.
#[cfg(any(windows, test))]
pub(crate) const fn creation_flags(scope: ProcessScope, platform: Platform) -> u32 {
    match (platform, scope) {
        (Platform::Windows, ProcessScope::Tree) => CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP,
        _ => 0,
    }
}

pub(crate) async fn spawn(mut command: Command, scope: ProcessScope) -> io::Result<Spawned> {
    command.kill_on_drop(cfg!(windows));
    sys::prepare(&mut command, scope);
    let mut child = spawn_child(command, scope).await?;
    let tree = ProcessTree::attach(&child, scope);
    let id = child.id();
    let streams = Streams {
        stdin: child.stdin.take(),
        stdout: child.stdout.take(),
        stderr: child.stderr.take(),
    };

    let (shutdown, shutdown_requested) = oneshot::channel();
    let (exit_sender, exit) = watch::channel(None);
    tokio::spawn(supervise(
        Supervised { tree, child },
        shutdown_requested,
        exit_sender,
    ));

    Ok(Spawned {
        streams,
        handle: ProcessHandle {
            shutdown: Some(shutdown),
            exit,
            id,
        },
    })
}

#[cfg(not(target_os = "linux"))]
async fn spawn_child(mut command: Command, _scope: ProcessScope) -> io::Result<Child> {
    command.spawn()
}

/// Only [`ProcessScope::Tree`] arms the parent-death signal, so only it
/// needs the spawning thread.
#[cfg(target_os = "linux")]
async fn spawn_child(mut command: Command, scope: ProcessScope) -> io::Result<Child> {
    match scope {
        ProcessScope::Tree => spawn_thread::spawn(command).await,
        _ => command.spawn(),
    }
}

/// Spawning thread for Linux.
///
/// The kernel delivers the parent-death signal when the thread that
/// spawned the child exits, not when the whole process does. Spawning from
/// one thread that lives as long as the process ties the signal to the
/// death of the process, whichever runtime thread asked for the spawn.
#[cfg(target_os = "linux")]
mod spawn_thread {
    use std::io;
    use std::sync::OnceLock;
    use std::sync::mpsc::{Sender, channel};

    use tokio::process::{Child, Command};
    use tokio::runtime::Handle;
    use tokio::sync::oneshot;

    const THREAD_NAME: &str = "claude-agent-rust-sdk-spawn";

    type Request = (Command, Handle, oneshot::Sender<io::Result<Handoff>>);

    /// A child on its way from the spawning thread to the task that asked
    /// for it. If that task was cancelled, the hand-off is dropped on
    /// either side of the channel (the send fails, or the value is dropped
    /// with the receiver) and the child is ended instead of left to run.
    struct Handoff(Option<Child>);

    impl Drop for Handoff {
        fn drop(&mut self) {
            if let Some(child) = &self.0 {
                abandon(child);
            }
        }
    }

    fn queue() -> Option<&'static Sender<Request>> {
        static QUEUE: OnceLock<Option<Sender<Request>>> = OnceLock::new();
        QUEUE
            .get_or_init(|| {
                let (sender, receiver) = channel::<Request>();
                std::thread::Builder::new()
                    .name(THREAD_NAME.to_owned())
                    .spawn(move || {
                        for (mut command, runtime, reply) in receiver {
                            let _context = runtime.enter();
                            let _ = reply.send(command.spawn().map(|child| Handoff(Some(child))));
                        }
                    })
                    .ok()
                    .map(|_| sender)
            })
            .as_ref()
    }

    /// Ends a child whose spawn was cancelled before it was handed over
    /// (the `connect` that asked for it was dropped): its group gets
    /// the `SIGTERM` a dropped [`ProcessTree`](super::ProcessTree) sends, so
    /// no CLI runs on unsupervised. Dropping the child leaves its exit
    /// status to the runtime, which reaps orphaned children.
    fn abandon(child: &Child) {
        drop(super::ProcessTree::attach(
            child,
            crate::types::ProcessScope::Tree,
        ));
    }

    pub(super) async fn spawn(mut command: Command) -> io::Result<Child> {
        let Some(queue) = queue() else {
            return command.spawn();
        };
        let (reply, spawned) = oneshot::channel();
        match queue.send((command, Handle::current(), reply)) {
            Ok(()) => spawned
                .await
                .unwrap_or_else(|_| Err(io::Error::other("the spawning thread stopped")))
                .and_then(|mut handoff| {
                    handoff
                        .0
                        .take()
                        .ok_or_else(|| io::Error::other("the child was already handed over"))
                }),
            Err(rejected) => {
                let (mut command, _, _) = rejected.0;
                command.spawn()
            }
        }
    }
}

struct Supervised {
    tree: ProcessTree,
    child: Child,
}

impl Supervised {
    async fn shut_down(&mut self) -> (io::Result<ExitStatus>, bool) {
        if let Ok(status) = timeout(SHUTDOWN_STEP, self.child.wait()).await {
            return (status, false);
        }
        self.tree.terminate(&mut self.child);
        if let Ok(status) = timeout(SHUTDOWN_STEP, self.child.wait()).await {
            return (status, true);
        }
        self.tree.kill(&mut self.child);
        match timeout(SHUTDOWN_STEP, self.child.wait()).await {
            Ok(status) => (status, true),
            Err(elapsed) => (Err(io::Error::new(io::ErrorKind::TimedOut, elapsed)), true),
        }
    }
}

async fn supervise(
    mut supervised: Supervised,
    mut shutdown_requested: oneshot::Receiver<()>,
    exit: watch::Sender<Option<Exit>>,
) {
    let (status, forced) = tokio::select! {
        status = supervised.child.wait() => (status, false),
        _ = &mut shutdown_requested => supervised.shut_down().await,
    };
    match status {
        Ok(status) => {
            supervised.tree.sweep(SHUTDOWN_STEP);
            let _ = exit.send(Some(Exit {
                code: exit_code(status),
                forced,
            }));
        }
        Err(error) => {
            tracing::warn!(%error, "the Claude Code process could not be reaped");
        }
    }
}

#[cfg(unix)]
fn exit_code(status: ExitStatus) -> i32 {
    use std::os::unix::process::ExitStatusExt;

    status
        .code()
        .or_else(|| status.signal().map(|signal| -signal))
        .unwrap_or(UNKNOWN_EXIT_CODE)
}

#[cfg(not(unix))]
fn exit_code(status: ExitStatus) -> i32 {
    status.code().unwrap_or(UNKNOWN_EXIT_CODE)
}

#[cfg(test)]
mod flag_tests {
    use super::{CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, creation_flags};
    use crate::cli::Platform;
    use crate::types::ProcessScope;

    #[test]
    fn the_child_scope_starts_the_cli_on_windows_with_no_creation_flag() {
        let flags = creation_flags(ProcessScope::Child, Platform::Windows);
        assert_eq!(flags & CREATE_NEW_PROCESS_GROUP, 0);
        assert_eq!(flags & CREATE_NO_WINDOW, 0);
        assert_eq!(flags, 0);
    }

    #[test]
    fn the_tree_scope_hides_the_console_and_starts_a_console_process_group_on_windows() {
        assert_eq!(
            creation_flags(ProcessScope::Tree, Platform::Windows),
            CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP
        );
        assert_eq!(creation_flags(ProcessScope::Tree, Platform::Unix), 0);
        assert_eq!(creation_flags(ProcessScope::Child, Platform::Unix), 0);
    }

    /// The constants are the values `windows-sys` gives.
    #[cfg(windows)]
    #[test]
    fn the_creation_flags_are_the_ones_windows_defines() {
        use windows_sys::Win32::System::Threading;
        assert_eq!(CREATE_NO_WINDOW, Threading::CREATE_NO_WINDOW);
        assert_eq!(
            CREATE_NEW_PROCESS_GROUP,
            Threading::CREATE_NEW_PROCESS_GROUP
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::time::Duration;

    use tokio::process::Command;

    /// A `connect` cancelled while the spawning thread starts the CLI
    /// leaves no child running: without the hand-off, the child would be
    /// dropped unsupervised and run on. The child leaves a file after half
    /// a second, so the file shows that it outlived the cancellation.
    #[tokio::test]
    async fn a_spawn_cancelled_before_the_hand_off_ends_the_child() {
        let directory = tempfile::tempdir().unwrap();
        let survived = directory.path().join("survived");
        let mut command = Command::new("sh");
        command
            .arg("-c")
            .arg(format!("sleep 0.5; touch '{}'", survived.display()));
        super::sys::prepare(&mut command, crate::types::ProcessScope::Tree);
        let spawning = super::spawn_thread::spawn(command);
        assert!(
            futures_util::FutureExt::now_or_never(spawning).is_none(),
            "one poll only queues the spawn"
        );
        tokio::time::sleep(Duration::from_millis(1500)).await;
        assert!(!survived.exists(), "the child of a cancelled spawn ran on");
    }
}
