#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use claude_agent_rust_sdk::{
    ClaudeAgentOptions, ClaudeAgentOptionsBuilder, Error, ProcessScope, SubprocessTransport,
};
use futures_util::FutureExt;
use serde_json::json;

use common::{Fake, fake_claude, next_message, process_exists, stand_in_options, wait_until_gone};

const HOST_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_HOST_SCENARIO";
/// Set to `tree` in the environment of a host process to make its session
/// use [`ProcessScope::Tree`]; the default scope otherwise.
const SCOPE_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_SCOPE";
const WORST_CASE_CLOSE: Duration = Duration::from_secs(20);

fn tree(builder: ClaudeAgentOptionsBuilder) -> ClaudeAgentOptionsBuilder {
    builder.process_scope(ProcessScope::Tree)
}

/// The scope a host process was asked for through [`SCOPE_VARIABLE`].
fn host_scope(builder: ClaudeAgentOptionsBuilder) -> ClaudeAgentOptionsBuilder {
    match std::env::var(SCOPE_VARIABLE).as_deref() {
        Ok("tree") => tree(builder),
        _ => builder,
    }
}

/// Ends a process the crate left running, as the test's own cleanup.
fn kill_process(pid: u32) {
    let mut command = if cfg!(windows) {
        let mut command = std::process::Command::new("taskkill");
        command.args(["/F", "/PID", &pid.to_string()]);
        command
    } else {
        let mut command = std::process::Command::new("kill");
        command.args(["-9", &pid.to_string()]);
        command
    };
    let _ = command
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

/// Writes an executable shell script.
#[cfg(unix)]
fn write_script(path: &std::path::Path, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(path, body).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// Waits until `path` holds a complete line, and returns its text.
fn wait_for_line(path: &std::path::Path, what: &str) -> String {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(text) = std::fs::read_to_string(path)
            && text.ends_with('\n')
        {
            return text.trim().to_owned();
        }
        assert!(Instant::now() < deadline, "{what} never started");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The process group of `pid`, as `ps -o pgid=` prints it.
#[cfg(unix)]
fn group_of(pid: u32) -> String {
    let output = std::process::Command::new("ps")
        .args(["-o", "pgid=", "-p", &pid.to_string()])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// A shell script, to run as the CLI, that starts a background server and
/// then runs `rest`. The server writes its pid to `server-pid` and
/// `ready` once it traps `SIGTERM`, and writes `server-term` if one ever
/// reaches it.
#[cfg(unix)]
fn cli_with_a_background_server(directory: &std::path::Path, rest: &str) -> PathBuf {
    let server = directory.join("background-server");
    write_script(
        &server,
        &format!(
            "#!/bin/sh\ntrap 'echo term > \"{term}\"; exit 0' TERM\necho $$ > \"{pid}\"\necho ready > \"{ready}\"\nwhile :; do sleep 1 & wait $!; done\n",
            term = directory.join("server-term").display(),
            pid = directory.join("server-pid").display(),
            ready = directory.join("ready").display(),
        ),
    );
    let script = directory.join("claude-with-a-watched-server");
    write_script(
        &script,
        &format!("#!/bin/sh\n\"{}\" &\n{rest}\n", server.display()),
    );
    script
}

async fn connected(options: ClaudeAgentOptions) -> (SubprocessTransport, u32) {
    let transport = SubprocessTransport::new(options);
    transport.connect().await.unwrap();
    let pid = transport.process_id().unwrap();
    assert!(process_exists(pid));
    (transport, pid)
}

fn stubborn_cli(fake: &Fake) -> PathBuf {
    if cfg!(windows) {
        return fake_claude();
    }
    let wrapper = fake.directory.path().join("claude-ignoring-sigterm");
    std::fs::write(
        &wrapper,
        format!(
            "#!/bin/sh\ntrap '' TERM\nexec \"{}\" \"$@\"\n",
            fake_claude().display()
        ),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    wrapper
}

#[tokio::test]
async fn close_ends_a_cooperative_process_without_escalating() {
    let (transport, pid) = connected(stand_in_options().build().unwrap()).await;
    let started = Instant::now();
    transport.close().await.unwrap();
    assert!(
        started.elapsed() < Duration::from_secs(4),
        "{:?}",
        started.elapsed()
    );
    assert!(!process_exists(pid));
    assert!(!transport.is_ready());

    let again = Instant::now();
    transport.close().await.unwrap();
    assert!(again.elapsed() < Duration::from_secs(1));
}

#[tokio::test]
async fn close_before_connect_is_a_no_op() {
    let transport = SubprocessTransport::new(stand_in_options().build().unwrap());
    transport.close().await.unwrap();
    assert!(!transport.is_ready());
    transport.connect().await.unwrap();
    assert!(transport.is_ready());
    transport.close().await.unwrap();
}

#[tokio::test]
async fn close_runs_to_completion_when_its_future_is_dropped() {
    let fake = Fake::new(json!({"read_stdin": false, "steps": [{"sleep_ms": 120_000}]}));
    let (transport, pid) = connected(fake.build()).await;
    assert!(transport.close().now_or_never().is_none());
    assert!(process_exists(pid));
    assert!(
        wait_until_gone(pid, WORST_CASE_CLOSE).await,
        "the detached shutdown did not end the process"
    );
    transport.close().await.unwrap();
}

#[tokio::test]
async fn dropping_the_transport_without_closing_still_ends_the_process() {
    let fake = Fake::new(json!({"read_stdin": false, "steps": [{"sleep_ms": 120_000}]}));
    let (transport, pid) = connected(fake.build()).await;
    drop(transport);
    assert!(
        wait_until_gone(pid, WORST_CASE_CLOSE).await,
        "the supervisor did not end the abandoned process"
    );
}

#[tokio::test]
async fn a_process_that_ignores_termination_is_dead_within_twenty_seconds() {
    let fake = Fake::new(json!({"read_stdin": false, "steps": [{"sleep_ms": 120_000}]}));
    let options = fake
        .options()
        .cli_path(stubborn_cli(&fake))
        .build()
        .unwrap();
    let (transport, pid) = connected(options).await;

    let started = Instant::now();
    transport.close().await.unwrap();
    let elapsed = started.elapsed();

    assert!(elapsed < WORST_CASE_CLOSE, "{elapsed:?}");
    let escalation_floor = if cfg!(windows) { 5 } else { 10 };
    assert!(
        elapsed >= Duration::from_secs(escalation_floor),
        "{elapsed:?}"
    );
    assert!(!process_exists(pid));
}

#[tokio::test]
async fn a_process_deaf_to_the_end_of_input_ends_at_the_first_escalation_step() {
    let fake = Fake::new(json!({"read_stdin": false, "steps": [{"sleep_ms": 120_000}]}));
    let (transport, pid) = connected(fake.build()).await;

    let started = Instant::now();
    transport.close().await.unwrap();
    let elapsed = started.elapsed();

    assert!(elapsed >= Duration::from_secs(5), "{elapsed:?}");
    assert!(elapsed < Duration::from_secs(10), "{elapsed:?}");
    assert!(!process_exists(pid));
}

#[tokio::test]
async fn close_returns_at_once_when_the_process_has_already_exited() {
    let fake = Fake::new(json!({"steps": [{"exit": 0}]}));
    let transport = SubprocessTransport::new(fake.build());
    transport.connect().await.unwrap();
    let pid = transport.process_id().unwrap();
    assert!(wait_until_gone(pid, Duration::from_secs(10)).await);

    let started = Instant::now();
    transport.close().await.unwrap();

    assert!(
        started.elapsed() < Duration::from_secs(1),
        "{:?}",
        started.elapsed()
    );
    assert!(!transport.is_ready());
}

/// With [`ProcessScope::Tree`], a process the CLI started ends with the
/// session.
#[tokio::test]
async fn descendants_end_with_the_session() {
    let fake = Fake::new(json!({
        "steps": [{"spawn_descendant": {"sleep_ms": 120_000}}, {"wait_for_eof": true}],
    }));
    let (transport, pid) = connected(tree(fake.options()).build().unwrap()).await;
    let mut stream = transport.read_messages();
    assert_eq!(next_message(&mut stream).await["subtype"], "init");
    let descendant = next_message(&mut stream).await;
    assert_eq!(descendant["subtype"], "descendant");
    let descendant = u32::try_from(descendant["pid"].as_u64().unwrap()).unwrap();
    assert!(process_exists(descendant));

    transport.close().await.unwrap();
    assert!(!process_exists(pid));
    assert!(
        wait_until_gone(descendant, Duration::from_secs(5)).await,
        "the descendant outlived the session"
    );
}

/// With [`ProcessScope::Tree`], a descendant left in the group when the CLI
/// exits gets `SIGTERM` first, so a server the agent started in the
/// background can clean up.
#[cfg(unix)]
#[tokio::test]
async fn descendants_left_at_exit_get_sigterm_before_sigkill() {
    let fake = Fake::new(json!({"steps": [{"wait_for_eof": true}]}));
    let marker = fake.directory.path().join("cleaned");
    let ready = fake.directory.path().join("ready");
    let wrapper = fake
        .directory
        .path()
        .join("claude-with-a-background-server");
    std::fs::write(
        &wrapper,
        format!(
            "#!/bin/sh\n( trap 'echo cleaned > \"{}\"; exit 0' TERM; echo ready > \"{}\"; while :; do sleep 1 & wait $!; done ) &\nexec \"{}\" \"$@\"\n",
            marker.display(),
            ready.display(),
            fake_claude().display()
        ),
    )
    .unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let (transport, _pid) =
        connected(tree(fake.options()).cli_path(&wrapper).build().unwrap()).await;
    let deadline = Instant::now() + Duration::from_secs(10);
    while !std::fs::read_to_string(&ready).is_ok_and(|text| text.ends_with('\n')) {
        assert!(
            Instant::now() < deadline,
            "the background server never started"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    transport.close().await.unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while std::fs::read_to_string(&marker).ok().as_deref() != Some("cleaned\n") {
        assert!(
            Instant::now() < deadline,
            "the background server was killed without a chance to clean up"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// With [`ProcessScope::Tree`], the descendants of a CLI the close had to
/// end end too.
#[tokio::test]
async fn descendants_of_a_killed_process_end_too() {
    let fake = Fake::new(json!({
        "read_stdin": false,
        "steps": [{"spawn_descendant": {"sleep_ms": 120_000}}, {"sleep_ms": 120_000}],
    }));
    let (transport, pid) = connected(tree(fake.options()).build().unwrap()).await;
    let mut stream = transport.read_messages();
    next_message(&mut stream).await;
    let descendant = next_message(&mut stream).await;
    let descendant = u32::try_from(descendant["pid"].as_u64().unwrap()).unwrap();

    let started = Instant::now();
    transport.close().await.unwrap();
    assert!(started.elapsed() < WORST_CASE_CLOSE);
    assert!(!process_exists(pid));
    assert!(wait_until_gone(descendant, Duration::from_secs(5)).await);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_blocked_writer_cannot_hold_the_shutdown() {
    let fake = Fake::new(json!({"read_stdin": false, "steps": [{"sleep_ms": 120_000}]}));
    let (transport, pid) = connected(fake.build()).await;
    let transport = Arc::new(transport);

    let writer = {
        let transport = Arc::clone(&transport);
        tokio::spawn(async move {
            let payload = "x".repeat(64 * 1024 * 1024);
            transport.write(&payload).await
        })
    };
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(
        !writer.is_finished(),
        "the writer should be blocked on a full pipe"
    );

    let started = Instant::now();
    transport.close().await.unwrap();
    let elapsed = started.elapsed();
    assert!(elapsed >= Duration::from_secs(5), "{elapsed:?}");
    assert!(elapsed < WORST_CASE_CLOSE, "{elapsed:?}");
    assert!(!process_exists(pid));

    let written = tokio::time::timeout(Duration::from_secs(10), writer)
        .await
        .expect("the blocked writer was never released")
        .unwrap();
    assert!(
        written.as_ref().err().is_some_and(Error::is_cli_connection),
        "{written:?}"
    );
}

/// With [`ProcessScope::Tree`], the CLI leads its own process group.
#[cfg(unix)]
#[tokio::test]
async fn the_process_leads_its_own_process_group() {
    let (transport, pid) = connected(tree(stand_in_options()).build().unwrap()).await;
    assert_eq!(group_of(pid), pid.to_string());
    assert_ne!(group_of(std::process::id()), pid.to_string());
    transport.close().await.unwrap();
}

/// By default the CLI stays in the process group of the program, as the
/// Python SDK (`anyio.open_process` with no new session) and the
/// TypeScript SDK (no `detached`) start it.
#[cfg(unix)]
#[tokio::test]
async fn the_cli_stays_in_the_process_group_of_the_program() {
    let (transport, pid) = connected(stand_in_options().build().unwrap()).await;
    assert_eq!(group_of(pid), group_of(std::process::id()));
    assert_ne!(group_of(pid), pid.to_string());
    transport.close().await.unwrap();
}

/// Reads the `child-pid=` line a host process prints.
fn reported_child_pid(stdout: &mut impl std::io::BufRead) -> u32 {
    let mut line = String::new();
    loop {
        line.clear();
        assert!(
            stdout.read_line(&mut line).unwrap() > 0,
            "the host did not report a pid"
        );
        if let Some((_, pid)) = line.split_once("child-pid=") {
            return pid.trim().parse().unwrap();
        }
    }
}

/// A Ctrl+C in a terminal sends `SIGINT` to the foreground process group.
/// The host leads its own group here, as a program a shell starts does,
/// and the CLI of its session, in that group, gets the signal.
#[cfg(unix)]
#[test]
fn an_interrupt_sent_to_the_program_group_reaches_the_cli() {
    use std::os::unix::process::CommandExt;

    let fake = Fake::new(json!({"read_stdin": false, "steps": [{"sleep_ms": 120_000}]}));
    let (mut host, pid) = waiting_host(&fake, |host| {
        host.process_group(0);
    });
    let group = host.id();
    assert_eq!(group_of(pid), group.to_string());

    let sent = std::process::Command::new("kill")
        .args(["-INT", "--", &format!("-{group}")])
        .status()
        .unwrap();
    assert!(sent.success());
    let _ = host.wait();

    let deadline = Instant::now() + Duration::from_secs(5);
    let ended = loop {
        if !process_exists(pid) {
            break true;
        }
        if Instant::now() >= deadline {
            break false;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    if !ended {
        kill_process(pid);
    }
    assert!(ended, "the CLI {pid} did not get the interrupt");
}

/// By default a process the CLI started in the background is the CLI's to
/// end: as in both references, only the CLI is signaled, so it survives a
/// close that ends the CLI.
#[tokio::test]
async fn a_process_the_cli_started_outlives_close() {
    let fake = Fake::new(json!({
        "steps": [{"spawn_descendant": {"sleep_ms": 120_000}}, {"wait_for_eof": true}],
    }));
    let (transport, pid) = connected(fake.build()).await;
    let mut stream = transport.read_messages();
    assert_eq!(next_message(&mut stream).await["subtype"], "init");
    let descendant = next_message(&mut stream).await;
    assert_eq!(descendant["subtype"], "descendant");
    let descendant = u32::try_from(descendant["pid"].as_u64().unwrap()).unwrap();

    transport.close().await.unwrap();
    assert!(!process_exists(pid));
    tokio::time::sleep(Duration::from_millis(500)).await;
    let survived = process_exists(descendant);
    kill_process(descendant);
    assert!(survived, "the close ended a process the CLI started");
}

/// By default a CLI deaf to the end of its input is terminated at the
/// first escalation step, and a process it started is not.
#[tokio::test]
async fn a_cli_deaf_to_the_end_of_input_is_terminated_and_its_descendant_is_not() {
    let fake = Fake::new(json!({
        "read_stdin": false,
        "steps": [{"spawn_descendant": {"sleep_ms": 120_000}}, {"sleep_ms": 120_000}],
    }));
    let (transport, pid) = connected(fake.build()).await;
    let mut stream = transport.read_messages();
    assert_eq!(next_message(&mut stream).await["subtype"], "init");
    let descendant = next_message(&mut stream).await;
    let descendant = u32::try_from(descendant["pid"].as_u64().unwrap()).unwrap();

    let started = Instant::now();
    transport.close().await.unwrap();
    let elapsed = started.elapsed();
    assert!(elapsed >= Duration::from_secs(5), "{elapsed:?}");
    assert!(elapsed < Duration::from_secs(10), "{elapsed:?}");
    assert!(!process_exists(pid));
    let survived = process_exists(descendant);
    kill_process(descendant);
    assert!(survived, "the close ended a process the CLI started");
}

/// By default a CLI that ignores `SIGTERM` is killed within the
/// escalation steps, and the background server it started gets no signal:
/// it is still running, and its `SIGTERM` trap never ran.
#[cfg(unix)]
#[tokio::test]
async fn a_cli_deaf_to_sigterm_is_killed_and_nothing_else_is_signaled() {
    let fake = Fake::new(json!({"read_stdin": false, "steps": [{"sleep_ms": 120_000}]}));
    let directory = fake.directory.path();
    let cli = cli_with_a_background_server(
        directory,
        &format!("trap '' TERM\nexec \"{}\" \"$@\"", fake_claude().display()),
    );
    let (transport, pid) = connected(fake.options().cli_path(&cli).build().unwrap()).await;
    wait_for_line(&directory.join("ready"), "the background server");
    let server: u32 = wait_for_line(&directory.join("server-pid"), "the background server")
        .parse()
        .unwrap();

    let started = Instant::now();
    transport.close().await.unwrap();
    let elapsed = started.elapsed();
    assert!(elapsed >= Duration::from_secs(10), "{elapsed:?}");
    assert!(elapsed < WORST_CASE_CLOSE, "{elapsed:?}");
    assert!(!process_exists(pid));
    tokio::time::sleep(Duration::from_millis(500)).await;
    let survived = process_exists(server);
    let signaled = directory.join("server-term").exists();
    kill_process(server);
    assert!(survived, "the close ended the background server");
    assert!(!signaled, "the close signaled the background server");
}

/// By default a runtime dropped with a session open ends the CLI: on Unix
/// it gets `SIGTERM`, on Windows it is killed on drop.
#[test]
fn dropping_the_runtime_kills_the_process() {
    let fake = Fake::new(json!({"read_stdin": false, "steps": [{"sleep_ms": 120_000}]}));
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let (transport, pid) = runtime.block_on(connected(fake.build()));
    drop(runtime);

    let deadline = Instant::now() + Duration::from_secs(5);
    while process_exists(pid) {
        assert!(
            Instant::now() < deadline,
            "the process outlived its runtime"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    drop(transport);
}

#[test]
fn host_process_for_the_parent_death_test() {
    let Some(scenario) = std::env::var_os(HOST_VARIABLE) else {
        return;
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let options = host_scope(common::options_for(std::path::Path::new(&scenario)))
        .build()
        .unwrap();
    let (transport, pid) = runtime.block_on(connected(options));
    println!("child-pid={pid}");
    std::mem::forget(transport);
    std::process::abort();
}

const WAITING_HOST_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_WAITING_HOST";

/// Opens a session with the default options, reports the CLI's pid, and
/// waits to be interrupted or killed.
#[test]
fn host_process_that_waits_with_a_session_open() {
    let Some(scenario) = std::env::var_os(WAITING_HOST_VARIABLE) else {
        return;
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let options = common::options_for(std::path::Path::new(&scenario))
        .build()
        .unwrap();
    let (transport, pid) = runtime.block_on(connected(options));
    println!("child-pid={pid}");
    std::thread::sleep(Duration::from_secs(60));
    drop(transport);
}

/// Starts [`host_process_that_waits_with_a_session_open`] and returns it
/// with the pid of its CLI.
fn waiting_host(
    fake: &Fake,
    prepare: impl FnOnce(&mut std::process::Command),
) -> (std::process::Child, u32) {
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "host_process_that_waits_with_a_session_open",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(WAITING_HOST_VARIABLE, &fake.scenario)
        .stdout(std::process::Stdio::piped());
    prepare(&mut command);
    let mut host = command.spawn().unwrap();
    let mut stdout = std::io::BufReader::new(host.stdout.take().unwrap());
    let pid = reported_child_pid(&mut stdout);
    (host, pid)
}

const LEAVING_HOST_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_LEAVING_HOST";
/// How the leaving host leaves: `exit` through `std::process::exit`,
/// `return` by returning from its test function, after which the test
/// harness returns from `main`.
const LEAVING_MODE_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_LEAVING_MODE";
/// Optional: the CLI the leaving host runs, instead of the fake.
const LEAVING_CLI_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_LEAVING_CLI";
/// Optional: the file the fake records what it received in.
const LEAVING_RECORD_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_LEAVING_RECORD";
/// Optional: a file the leaving host waits for before it leaves.
const LEAVING_READY_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_LEAVING_READY";

/// Opens a session and leaves with it open: the session and the runtime
/// are never dropped, as in a program whose runtime lives until the
/// process ends, so only what runs at process exit can end the CLI.
#[test]
fn host_process_that_leaves_with_a_session_open() {
    let Some(scenario) = std::env::var_os(LEAVING_HOST_VARIABLE) else {
        return;
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let mut options = host_scope(common::options_for(std::path::Path::new(&scenario)));
    if let Some(cli) = std::env::var_os(LEAVING_CLI_VARIABLE) {
        options = options.cli_path(cli);
    }
    if let Some(record) = std::env::var_os(LEAVING_RECORD_VARIABLE) {
        options = options.env_var("FAKE_CLAUDE_RECORD", record.to_string_lossy());
    }
    let (transport, _) = runtime.block_on(connected(options.build().unwrap()));
    if let Some(ready) = std::env::var_os(LEAVING_READY_VARIABLE) {
        wait_for_line(std::path::Path::new(&ready), "the CLI");
    }
    std::mem::forget(transport);
    std::mem::forget(runtime);
    if std::env::var(LEAVING_MODE_VARIABLE).as_deref() == Ok("exit") {
        std::process::exit(0);
    }
}

/// Runs [`host_process_that_leaves_with_a_session_open`] to its end.
fn leaving_host(fake: &Fake, mode: &str, prepare: impl FnOnce(&mut std::process::Command)) {
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "host_process_that_leaves_with_a_session_open",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(LEAVING_HOST_VARIABLE, &fake.scenario)
        .env(LEAVING_MODE_VARIABLE, mode);
    prepare(&mut command);
    let status = command.status().unwrap();
    assert!(status.success(), "the host process exits with 0");
}

/// Waits up to five seconds for `done`.
fn eventually(mut done: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if done() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// By default a program that leaves with a session open tells its CLI to
/// end, as the TypeScript SDK does at process exit (the Python SDK says
/// its `atexit` hook mirrors it, `subprocess_cli.py:68-71`).
///
/// On Unix the program returns from `main`, and the CLI gets `SIGTERM`,
/// sent to its process id: its trap runs, and the background server it
/// started gets nothing.
#[cfg(unix)]
#[test]
fn a_program_that_leaves_with_a_session_open_tells_its_cli_to_end() {
    let fake = Fake::new(json!({"read_stdin": false, "steps": [{"sleep_ms": 120_000}]}));
    let directory = fake.directory.path().to_path_buf();
    let cli_term = directory.join("cli-term");
    let cli = cli_with_a_background_server(
        &directory,
        &format!(
            "trap 'echo term > \"{}\"; exit 0' TERM\nwhile :; do sleep 1 & wait $!; done",
            cli_term.display()
        ),
    );
    leaving_host(&fake, "return", |host| {
        host.env(LEAVING_CLI_VARIABLE, &cli)
            .env(LEAVING_READY_VARIABLE, directory.join("ready"));
    });

    let told = eventually(|| cli_term.exists());
    let server: u32 = wait_for_line(&directory.join("server-pid"), "the background server")
        .parse()
        .unwrap();
    std::thread::sleep(Duration::from_millis(500));
    let survived = process_exists(server);
    let signaled = directory.join("server-term").exists();
    kill_process(server);
    assert!(told, "the CLI got no SIGTERM when the program returned");
    assert!(survived, "the background server ended with the program");
    assert!(!signaled, "the background server was signaled");
}

/// On Windows the program leaves through `std::process::exit`, and the CLI
/// sees the end of its input, as the TypeScript SDK ends it at exit.
#[cfg(windows)]
#[test]
fn a_program_that_leaves_with_a_session_open_tells_its_cli_to_end() {
    let fake = Fake::new(json!({"steps": [{"wait_for_eof": true}]}));
    let record = fake.directory.path().join("record.jsonl");
    leaving_host(&fake, "exit", |host| {
        host.env(LEAVING_RECORD_VARIABLE, &record);
    });
    assert!(
        eventually(|| std::fs::read_to_string(&record).is_ok_and(|text| text.contains("stdin_eof"))),
        "the CLI never saw the end of its input: {:?}",
        std::fs::read_to_string(&record)
    );
}

/// On Windows, a program that returns from `main` with a session open lets
/// its CLI see the end of its input.
#[cfg(windows)]
#[test]
fn a_program_that_returns_from_main_with_a_session_open_ends_the_cli_input() {
    let fake = Fake::new(json!({"steps": [{"wait_for_eof": true}]}));
    let record = fake.directory.path().join("record.jsonl");
    leaving_host(&fake, "return", |host| {
        host.env(LEAVING_RECORD_VARIABLE, &record);
    });
    assert!(
        eventually(|| std::fs::read_to_string(&record).is_ok_and(|text| text.contains("stdin_eof"))),
        "the CLI never saw the end of its input: {:?}",
        std::fs::read_to_string(&record)
    );
}

#[cfg(unix)]
const EXIT_HOST_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_EXIT_HOST";
#[cfg(unix)]
const BACKGROUND_WRAPPER: &str = "claude-with-a-background-server";

/// Opens a session through a wrapper whose background server traps
/// `SIGTERM`, waits until the server is up, then leaves through
/// `std::process::exit`, which runs no destructor.
#[cfg(unix)]
#[test]
fn host_process_for_the_exit_test() {
    let Some(scenario) = std::env::var_os(EXIT_HOST_VARIABLE) else {
        return;
    };
    let scenario = PathBuf::from(scenario);
    let directory = scenario.parent().unwrap().to_path_buf();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let options = host_scope(common::options_for(&scenario))
        .cli_path(directory.join(BACKGROUND_WRAPPER))
        .build()
        .unwrap();
    let (transport, _) = runtime.block_on(connected(options));
    let deadline = Instant::now() + Duration::from_secs(10);
    while !std::fs::read_to_string(directory.join("ready")).is_ok_and(|text| text.ends_with('\n')) {
        assert!(
            Instant::now() < deadline,
            "the background server never started"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    std::mem::forget(transport);
    std::mem::forget(runtime);
    std::process::exit(0);
}

/// With [`ProcessScope::Tree`], the background server is not the direct
/// child of the program, so the parent-death signal of Linux does not
/// reach it: only the exit hook, which signals the whole group, lets it
/// clean up.
#[cfg(unix)]
#[test]
fn a_program_that_exits_without_closing_gives_its_sessions_sigterm() {
    let fake = Fake::new(json!({"steps": [{"wait_for_eof": true}]}));
    let directory = fake.scenario.parent().unwrap().to_path_buf();
    let marker = directory.join("cleaned");
    let ready = directory.join("ready");
    let server = directory.join("server-pid");
    let wrapper = directory.join(BACKGROUND_WRAPPER);
    write_script(
        &wrapper,
        &format!(
            "#!/bin/sh\nsh -c 'echo $$ > \"{}\"; trap \"echo cleaned > {}; exit 0\" TERM; echo ready > \"{}\"; while :; do sleep 1 & wait $!; done' &\nexec \"{}\" \"$@\"\n",
            server.display(),
            marker.display(),
            ready.display(),
            fake_claude().display()
        ),
    );
    let mut host = std::process::Command::new(std::env::current_exe().unwrap());
    host.args([
        "host_process_for_the_exit_test",
        "--exact",
        "--nocapture",
        "--test-threads=1",
    ]);
    host.env(EXIT_HOST_VARIABLE, &fake.scenario)
        .env(SCOPE_VARIABLE, "tree");
    let status = host.status().unwrap();
    assert!(status.success(), "the host process exits with 0");

    let cleaned =
        eventually(|| std::fs::read_to_string(&marker).ok().as_deref() == Some("cleaned\n"));
    if !cleaned && let Ok(pid) = std::fs::read_to_string(&server) {
        let _ = std::process::Command::new("kill")
            .args(["-9", pid.trim()])
            .status();
    }
    assert!(
        cleaned,
        "the background server outlived the program without SIGTERM"
    );
}

/// By default, the CLI itself, when it does not stop at the end of its
/// input, ends when the program leaves through `exit` without closing the
/// session: the exit hook sends it `SIGTERM`.
#[cfg(unix)]
#[test]
fn a_cli_that_ignores_the_end_of_its_input_ends_when_the_program_exits() {
    let fake = Fake::new(json!({"read_stdin": false, "steps": [{"sleep_ms": 120_000}]}));
    let directory = fake.scenario.parent().unwrap().to_path_buf();
    let cli_pid = directory.join("cli-pid");
    let wrapper = directory.join(BACKGROUND_WRAPPER);
    write_script(
        &wrapper,
        &format!(
            "#!/bin/sh\necho $$ > \"{}\"\necho ready > \"{}\"\nexec \"{}\" \"$@\"\n",
            cli_pid.display(),
            directory.join("ready").display(),
            fake_claude().display()
        ),
    );
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "host_process_for_the_exit_test",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(EXIT_HOST_VARIABLE, &fake.scenario)
        .status()
        .unwrap();
    assert!(status.success(), "the host process exits with 0");

    let pid: u32 = std::fs::read_to_string(&cli_pid)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let ended = eventually(|| !process_exists(pid));
    if !ended {
        kill_process(pid);
    }
    assert!(ended, "the CLI {pid} outlived the program that exited");
}

/// With [`ProcessScope::Tree`], the CLI ends when the program dies
/// abruptly: the parent-death signal on Linux, the kill-on-close Job
/// Object on Windows.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn the_process_dies_when_its_parent_dies_abruptly() {
    let fake = Fake::new(json!({"read_stdin": false, "steps": [{"sleep_ms": 120_000}]}));
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "host_process_for_the_parent_death_test",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(HOST_VARIABLE, &fake.scenario)
        .env(SCOPE_VARIABLE, "tree")
        .output()
        .unwrap();
    assert!(!output.status.success(), "the host process aborts");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let pid: u32 = stdout
        .lines()
        .find_map(|line| line.split_once("child-pid=").map(|(_, pid)| pid))
        .unwrap_or_else(|| panic!("the host did not report a pid: {stdout}"))
        .trim()
        .parse()
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(10);
    while process_exists(pid) {
        assert!(Instant::now() < deadline, "the process outlived its parent");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// By default the crate does not end the CLI of a program killed
/// abruptly, as neither reference does: no parent-death signal is armed
/// on Linux, and no kill-on-close Job Object holds the CLI on Windows.
/// The CLI is left to notice the end of its input; this one does not read
/// it, so it runs on until the test ends it.
#[cfg(any(windows, target_os = "linux"))]
#[test]
fn the_cli_outlives_a_parent_killed_abruptly() {
    let fake = Fake::new(json!({"read_stdin": false, "steps": [{"sleep_ms": 120_000}]}));
    let (mut host, pid) = waiting_host(&fake, |_| {});
    kill_process(host.id());
    let _ = host.wait();

    std::thread::sleep(Duration::from_secs(2));
    let survived = process_exists(pid);
    kill_process(pid);
    assert!(survived, "the CLI {pid} ended with its parent");
}

/// Runs the CLI through a wrapper that ends only through its `TERM` trap,
/// or by being killed: it does not wait on the fake CLI it starts in the
/// background. It writes its pid once the trap is set, and the runtime is
/// dropped only then, because `connect` returns as soon as the process is
/// spawned: a `SIGTERM` that arrived before the trap would end the shell
/// by its default action, which the test would take for a kill. Returns
/// whether the trap ran, and the pid of the fake CLI.
#[cfg(unix)]
fn drop_the_runtime_under(scope: ProcessScope) -> (bool, u32) {
    let fake = Fake::new(json!({"read_stdin": false, "steps": [{"sleep_ms": 120_000}]}));
    let directory = fake.directory.path();
    let marker = directory.join("terminated");
    let shell_pid = directory.join("shell-pid");
    let fake_pid = directory.join("fake-pid");
    let wrapper = directory.join("claude-handling-sigterm");
    write_script(
        &wrapper,
        &format!(
            "#!/bin/sh\ntrap 'echo flushed > \"{}\"; exit 0' TERM\n\"{}\" \"$@\" &\necho $! > \"{}\"\necho $$ > \"{}\"\nwhile :; do sleep 1 & wait $!; done\n",
            marker.display(),
            fake_claude().display(),
            fake_pid.display(),
            shell_pid.display(),
        ),
    );
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let options = fake
        .options()
        .cli_path(&wrapper)
        .process_scope(scope)
        .build()
        .unwrap();
    let (transport, pid) = runtime.block_on(connected(options));
    let shell = wait_for_line(&shell_pid, "the wrapper");
    let fake_pid: u32 = wait_for_line(&fake_pid, "the fake CLI").parse().unwrap();
    drop(runtime);

    let gone = eventually(|| !process_exists(pid));
    let flushed =
        eventually(|| std::fs::read_to_string(&marker).ok().as_deref() == Some("flushed\n"));
    let shell_state = {
        let output = std::process::Command::new("ps")
            .args(["-o", "stat=,command=", "-p", &shell])
            .output()
            .unwrap();
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    };
    drop(transport);
    if !gone {
        kill_process(pid);
    }
    assert!(gone, "the process outlived its runtime");
    assert!(
        flushed,
        "the process got SIGTERM and ran its handler, instead of being killed \
         (wrapper shell {shell}, its state now: {shell_state:?})"
    );
    (flushed, fake_pid)
}

/// By default a runtime dropped with a session open sends `SIGTERM` to the
/// CLI's process id: the CLI runs its handler and ends, and the process it
/// started in the background is not signaled.
#[cfg(unix)]
#[test]
fn dropping_the_runtime_lets_the_process_handle_termination() {
    let (_, background) = drop_the_runtime_under(ProcessScope::Child);
    std::thread::sleep(Duration::from_millis(500));
    let survived = process_exists(background);
    kill_process(background);
    assert!(survived, "the process the CLI started was signaled");
}

/// With [`ProcessScope::Tree`], a runtime dropped with a session open sends
/// `SIGTERM` to the CLI's group: the CLI runs its handler, and the process
/// it started in the background ends too.
#[cfg(unix)]
#[test]
fn dropping_the_runtime_terminates_the_process_group_under_the_tree_scope() {
    let (_, background) = drop_the_runtime_under(ProcessScope::Tree);
    let ended = eventually(|| !process_exists(background));
    if !ended {
        kill_process(background);
    }
    assert!(ended, "the process the CLI started outlived the runtime");
}

#[cfg(unix)]
#[tokio::test]
async fn a_cli_killed_by_a_signal_gives_a_retryable_process_error() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    let script = directory.path().join("claude-killed");
    std::fs::write(&script, "#!/bin/sh\nkill -9 $$\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let options = ClaudeAgentOptions::builder()
        .cli_path(&script)
        .build()
        .unwrap();
    let transport = SubprocessTransport::new(options);
    transport.connect().await.unwrap();
    let mut stream = transport.read_messages();
    let error = loop {
        match common::next(&mut stream).await {
            Some(Err(error)) => break error,
            Some(Ok(_)) => {}
            None => panic!("the stream ended without the process error"),
        }
    };
    assert_eq!(error.kind(), claude_agent_rust_sdk::ErrorKind::Process);
    assert_eq!(error.exit_code(), Some(-9));
    assert!(error.is_retryable(), "{error}");
    transport.close().await.unwrap();
}
