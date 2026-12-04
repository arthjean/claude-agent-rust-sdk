#![cfg(feature = "testing")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! What the CLI writes on its standard output and error, as the program
//! receives it: the error output always read, shown or handed to the
//! callback as written, and quoted redacted in process errors; every frame
//! a reference keeps; and the warnings a program with no logging sees.

mod common;

use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use claude_agent_rust_sdk::{
    BoxError, ClaudeAgentOptionsBuilder, ClaudeSdkClient, Error, ErrorKind, Message,
    PermissionResult, StderrCallback, SubprocessTransport, ToolPermissionContext, parse_message,
    query,
};
use futures_util::StreamExt;
use serde_json::{Value, json};

use common::capture::Warnings;
use common::{Fake, collect};

const HOST_SCENARIO_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_OUTPUT_HOST_SCENARIO";
const HOST_MODE_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_OUTPUT_HOST_MODE";
const SKIP_VERSION_CHECK_VARIABLE: &str = "CLAUDE_AGENT_SDK_SKIP_VERSION_CHECK";
const STDERR_MARKER: &str = "copied-stderr-marker-7d2a";
const TOO_OLD: &str = "too old to report its version";
const VERBATIM: &str = "verbatim_prompts is enabled, but";
const SHADOWED: &str = "can_use_tool will not be invoked for";

fn result_frame() -> Value {
    json!({"type": "result", "subtype": "success", "duration_ms": 1, "duration_api_ms": 1,
           "is_error": false, "num_turns": 1, "session_id": "s", "result": "ok"})
}

/// A CLI that answers the handshake, writes `raw` to its output once the
/// prompt arrives, then ends the turn.
fn turn_writing(raw: &str) -> Fake {
    Fake::new(json!({
        "auto_reply": true,
        "steps": [
            {"expect": {"type": "user"}},
            {"emit_raw": raw},
            {"emit": result_frame()},
        ],
    }))
}

/// The messages `query()` yields before the result, which must succeed.
async fn messages_before_the_result(options: ClaudeAgentOptionsBuilder) -> Vec<Message> {
    let items: Vec<_> = query("Hello", options.build().unwrap()).collect().await;
    let mut messages: Vec<Message> = items.into_iter().map(Result::unwrap).collect();
    assert!(
        matches!(messages.pop(), Some(Message::Result(_))),
        "{messages:?}"
    );
    messages
        .into_iter()
        .filter(|message| !matches!(message, Message::System(_)))
        .collect()
}

fn unknown(message: &Message) -> &Value {
    match message {
        Message::Unknown(value) => value,
        other => panic!("expected an unknown message, got {other:?}"),
    }
}

/// A callback that records each text it receives.
fn recording() -> (StderrCallback, Arc<Mutex<Vec<String>>>) {
    let received = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&received);
    let callback =
        StderrCallback::from_sync(move |text| sink.lock().unwrap().push(text.to_owned()));
    (callback, received)
}

/// Waits until the received texts joined hold `expected`.
async fn wait_for_text(received: &Mutex<Vec<String>>, expected: &str) {
    let deadline = tokio::time::Instant::now() + common::STEP_LIMIT;
    while !received.lock().unwrap().concat().contains(expected) {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the callback never received {expected:?}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// The process error a CLI that writes `stderr` and exits with code 1 ends
/// the stream with, with or without a callback.
async fn process_error(stderr: Value, callback: Option<StderrCallback>) -> Error {
    let fake = Fake::new(json!({"steps": [{"stderr": stderr}, {"exit": 1}]}));
    let mut options = fake.options();
    if let Some(callback) = callback {
        options = options.stderr(callback);
    }
    let transport = SubprocessTransport::new(options.build().unwrap());
    transport.connect().await.unwrap();
    let items = collect(transport.read_messages()).await;
    transport.close().await.unwrap();
    let error = items.last().unwrap().as_ref().unwrap_err().clone();
    assert_eq!(error.kind(), ErrorKind::Process, "{error:?}");
    error
}

fn quoted(error: &Error) -> Option<String> {
    let text = error.to_string();
    text.split_once(". stderr: ")
        .map(|(_, quoted)| quoted.to_owned())
}

/// A bearer header and an Anthropic key, built from parts so the source
/// holds no literal credential.
fn bearer_token() -> String {
    ["abcdefgh", "ijklmnop", "1234"].concat()
}

fn anthropic_key() -> String {
    format!("{}-{}-{}-{}", "sk", "ant", "api03", "q7W".repeat(14))
}

#[tokio::test]
async fn a_lone_carriage_return_ends_a_message_line() {
    let messages =
        messages_before_the_result(turn_writing("{\"type\":\"a\"}\r{\"type\":\"b\"}\n").options())
            .await;
    let types: Vec<_> = messages
        .iter()
        .map(|message| unknown(message)["type"].clone())
        .collect();
    assert_eq!(types, ["a", "b"]);
}

#[tokio::test]
async fn a_message_line_ending_in_crlf_is_delivered() {
    let messages =
        messages_before_the_result(turn_writing("{\"type\":\"crlf\"}\r\n").options()).await;
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert_eq!(unknown(&messages[0])["type"], "crlf");
}

#[tokio::test]
async fn a_json_array_line_is_delivered_as_an_unknown_message() {
    let messages = messages_before_the_result(turn_writing("[1,2]\n").options()).await;
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert_eq!(unknown(&messages[0]), &json!([1, 2]));
}

#[tokio::test]
async fn json_strings_numbers_and_booleans_are_delivered_as_unknown_messages() {
    let messages = messages_before_the_result(turn_writing("\"text\"\n42\ntrue\n").options()).await;
    let values: Vec<_> = messages
        .iter()
        .map(|message| unknown(message).clone())
        .collect();
    assert_eq!(values, [json!("text"), json!(42), json!(true)]);
}

#[tokio::test]
async fn a_null_line_is_skipped() {
    let messages =
        messages_before_the_result(turn_writing("null\n{\"type\":\"after\"}\n").options()).await;
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert_eq!(unknown(&messages[0])["type"], "after");
}

#[test]
fn parse_message_still_refuses_a_value_that_is_not_an_object() {
    let error = parse_message(json!([1])).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::MessageParse);
}

#[tokio::test]
async fn a_corrupt_line_is_skipped_and_the_session_goes_on() {
    let messages =
        messages_before_the_result(turn_writing("{\"type\":\n{\"type\":\"after\"}\n").options())
            .await;
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert_eq!(unknown(&messages[0])["type"], "after");
}

#[tokio::test]
async fn a_skipped_corrupt_line_is_logged_at_debug_with_its_first_200_characters() {
    let (events, _guard) = Warnings::install_at(tracing::Level::DEBUG);
    let corrupt = format!("{{\"type\": \"{}", "x".repeat(300));
    let messages =
        messages_before_the_result(turn_writing(&format!("{corrupt}\n")).options()).await;
    assert!(messages.is_empty(), "{messages:?}");
    let preview: String = corrupt.chars().take(200).collect();
    let longer: String = corrupt.chars().take(201).collect();
    let logged: Vec<_> = events
        .all()
        .into_iter()
        .filter(|event| event.contains(&preview))
        .collect();
    assert_eq!(logged.len(), 1, "{:?}", events.all());
    assert!(!logged[0].contains(&longer), "{}", logged[0]);
}

#[tokio::test]
async fn without_a_limit_a_three_mebibyte_message_is_delivered_whole() {
    let data = "x".repeat(3 * 1024 * 1024);
    let line = format!("{}\n", json!({"type": "large", "data": data}));
    let messages = messages_before_the_result(turn_writing(&line).options()).await;
    assert_eq!(messages.len(), 1);
    assert_eq!(
        unknown(&messages[0])["data"].as_str().map(str::len),
        Some(data.len())
    );
}

#[tokio::test]
async fn the_buffer_limit_counts_characters_not_bytes() {
    let filler = "\u{e9}".repeat(1500 - r#"{"type":"wide","d":""}"#.len());
    let line = format!("{{\"type\":\"wide\",\"d\":\"{filler}\"}}");
    assert_eq!(line.chars().count(), 1500);
    assert!(line.len() > 2048);
    let messages = messages_before_the_result(
        turn_writing(&format!("{line}\n"))
            .options()
            .max_buffer_size(2048),
    )
    .await;
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert_eq!(unknown(&messages[0])["type"], "wide");
}

fn line_of(chars: usize) -> String {
    let fixed = r#"{"type":"long","d":""}"#.len();
    format!(
        "{{\"type\":\"long\",\"d\":\"{}\"}}",
        "x".repeat(chars - fixed)
    )
}

#[tokio::test]
async fn a_line_over_the_set_limit_ends_the_stream_with_a_decode_error() {
    let line = line_of(2049);
    let items: Vec<_> = query(
        "Hello",
        turn_writing(&format!("{line}\n"))
            .options()
            .max_buffer_size(2048)
            .build()
            .unwrap(),
    )
    .collect()
    .await;
    let error = items.last().unwrap().as_ref().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::JsonDecode, "{error:?}");
    assert!(
        error.to_string().contains("maximum buffer size of 2048"),
        "{error}"
    );
}

#[tokio::test]
async fn a_partial_line_over_the_set_limit_ends_the_stream_with_the_same_error() {
    let fake = Fake::new(json!({
        "init": false,
        "steps": [{"emit_raw": line_of(2049)}, {"wait_for_eof": true}],
    }));
    let transport = SubprocessTransport::new(fake.options().max_buffer_size(2048).build().unwrap());
    transport.connect().await.unwrap();
    let mut stream = transport.read_messages();
    let error = common::next(&mut stream).await.unwrap().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::JsonDecode, "{error:?}");
    assert!(
        error.to_string().contains("maximum buffer size of 2048"),
        "{error}"
    );
    transport.close().await.unwrap();
}

#[tokio::test]
async fn the_stderr_callback_receives_each_line_with_its_newline() {
    let (callback, received) = recording();
    let fake = Fake::new(json!({
        "steps": [{"stderr": "a\n"}, {"sleep_ms": 50}, {"stderr": "b\r\n"}, {"exit": 0}],
    }));
    let transport = SubprocessTransport::new(fake.options().stderr(callback).build().unwrap());
    transport.connect().await.unwrap();
    collect(transport.read_messages()).await;
    transport.close().await.unwrap();
    assert_eq!(*received.lock().unwrap(), ["a\n", "b\r\n"]);
}

#[tokio::test]
async fn the_stderr_callback_receives_blank_lines_and_trailing_spaces() {
    let (callback, received) = recording();
    let fake = Fake::new(json!({
        "steps": [{"stderr": "\nkept  \n   \n"}, {"exit": 0}],
    }));
    let transport = SubprocessTransport::new(fake.options().stderr(callback).build().unwrap());
    transport.connect().await.unwrap();
    collect(transport.read_messages()).await;
    transport.close().await.unwrap();
    assert_eq!(*received.lock().unwrap(), ["\n", "kept  \n", "   \n"]);
}

#[tokio::test]
async fn the_texts_the_stderr_callback_receives_join_into_what_the_cli_wrote() {
    let (callback, received) = recording();
    let pieces = [
        "first line\n",
        "  indented\r\n",
        "\n",
        "half ",
        "a line\n",
        "no newline",
    ];
    let steps: Vec<Value> = pieces
        .iter()
        .map(|piece| json!({"stderr": piece}))
        .chain([json!({"exit": 0})])
        .collect();
    let fake = Fake::new(json!({"steps": steps}));
    let transport = SubprocessTransport::new(fake.options().stderr(callback).build().unwrap());
    transport.connect().await.unwrap();
    collect(transport.read_messages()).await;
    transport.close().await.unwrap();
    assert_eq!(received.lock().unwrap().concat(), pieces.concat());
}

#[tokio::test]
async fn invalid_utf8_on_stderr_reaches_the_callback_as_replacement_characters() {
    let (callback, received) = recording();
    let fake = Fake::new(json!({
        "steps": [{"stderr": [98, 97, 100, 32, 255, 10]}, {"exit": 0}],
    }));
    let transport = SubprocessTransport::new(fake.options().stderr(callback).build().unwrap());
    transport.connect().await.unwrap();
    collect(transport.read_messages()).await;
    transport.close().await.unwrap();
    assert_eq!(*received.lock().unwrap(), ["bad \u{fffd}\n"]);
}

async fn delivered_before_its_newline(limit: Option<usize>, length: usize) {
    let (callback, received) = recording();
    let long = "z".repeat(length);
    let fake = Fake::new(json!({
        "steps": [{"stderr": long}, {"wait_for_eof": true}, {"stderr": "\n"}],
    }));
    let mut options = fake.options().stderr(callback);
    if let Some(limit) = limit {
        options = options.max_buffer_size(limit);
    }
    let transport = SubprocessTransport::new(options.build().unwrap());
    transport.connect().await.unwrap();
    wait_for_text(&received, &long).await;
    transport.close().await.unwrap();
}

#[tokio::test]
async fn a_stderr_line_past_the_set_limit_is_delivered_before_its_newline() {
    delivered_before_its_newline(Some(4096), 4097).await;
}

#[tokio::test]
async fn a_stderr_line_past_one_mebibyte_is_delivered_before_its_newline_by_default() {
    delivered_before_its_newline(None, 1024 * 1024 + 1).await;
}

#[tokio::test]
async fn without_a_callback_a_failed_process_keeps_and_quotes_its_error_output() {
    let error = process_error(json!("boom\n"), None).await;
    assert_eq!(error.stderr(), Some("boom"));
    assert!(error.to_string().ends_with(". stderr: boom"), "{error}");
}

#[tokio::test]
async fn the_error_output_kept_by_a_failed_process_is_its_last_eight_kibibytes() {
    let written = format!("{}{}", "a".repeat(1808), "b".repeat(8192));
    let error = process_error(json!(written), None).await;
    let kept = error.stderr().unwrap();
    assert_eq!(kept.len(), 8 * 1024);
    assert_eq!(kept, &written[written.len() - 8192..]);
}

#[tokio::test]
async fn the_message_quotes_only_the_last_2048_characters_of_the_error_output() {
    let written = format!("{}{}", "a".repeat(2952), "b".repeat(2048));
    let error = process_error(json!(written), None).await;
    assert_eq!(quoted(&error).as_deref(), Some("b".repeat(2048).as_str()));
}

#[cfg(unix)]
#[tokio::test]
async fn a_cli_killed_by_a_signal_quotes_its_error_output_too() {
    let fake = Fake::new(json!({
        "steps": [{"stderr": "about to be killed\n"}, {"sleep_ms": 60_000}],
    }));
    let transport = SubprocessTransport::new(fake.build());
    transport.connect().await.unwrap();
    let mut stream = transport.read_messages();
    let init = common::next_message(&mut stream).await;
    assert_eq!(init["subtype"], "init");
    let pid = transport.process_id().unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    let killed = std::process::Command::new("kill")
        .args(["-KILL", &pid.to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    let error = common::next(&mut stream).await.unwrap().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Process, "{error:?}");
    assert!(
        error.to_string().ends_with(". stderr: about to be killed"),
        "{error}"
    );
    transport.close().await.unwrap();
}

#[tokio::test]
async fn a_failed_process_that_wrote_no_error_output_quotes_nothing() {
    let fake = Fake::new(json!({"steps": [{"exit": 1}]}));
    let transport = SubprocessTransport::new(fake.build());
    transport.connect().await.unwrap();
    let items = collect(transport.read_messages()).await;
    transport.close().await.unwrap();
    let error = items.last().unwrap().as_ref().unwrap_err();
    assert_eq!(error.stderr(), None);
    assert_eq!(
        error.to_string(),
        "Command failed with exit code 1 (exit code: 1)"
    );
}

#[tokio::test]
async fn credentials_in_the_quoted_error_output_are_redacted_and_kept_in_stderr() {
    let written = format!(
        "Authorization: Bearer {}\nkey {}\n",
        bearer_token(),
        anthropic_key()
    );
    let error = process_error(json!(written), None).await;
    let text = error.to_string();
    assert!(text.contains("Bearer <token>"), "{text}");
    assert!(text.contains("key <token>"), "{text}");
    assert!(!text.contains(&bearer_token()), "{text}");
    assert!(!text.contains("q7W"), "{text}");
    assert_eq!(error.stderr(), Some(written.trim_end()));
}

#[tokio::test]
async fn a_bearer_token_after_a_no_break_space_is_redacted() {
    let token = ["a1b2c3d4", "e5f6g7h8", "i9j0"].concat();
    let written = format!("Bearer\u{a0}{token}\n");
    let error = process_error(json!(written), None).await;
    let text = error.to_string();
    assert!(text.contains("Bearer <token>"), "{text}");
    assert!(!text.contains(&token), "{text}");
    assert_eq!(error.stderr(), Some(written.trim_end()));
}

#[tokio::test]
async fn a_key_that_crosses_the_cut_is_left_out_whole() {
    let key = anthropic_key();
    let written = format!("{} {key} {}", "x".repeat(3000), "y".repeat(2011));
    let cut = written.len() - 2048;
    assert!(
        cut > 3001 && cut < 3001 + key.len(),
        "the cut falls inside the key"
    );
    let error = process_error(json!(written), None).await;
    let quoted = quoted(&error).unwrap();
    assert!(!quoted.contains("q7W"), "{quoted}");
    assert!(!quoted.contains("sk-"), "{quoted}");
    assert!(quoted.ends_with(&"y".repeat(2011)), "{quoted}");
}

/// A token longer than the quoted 2,048 characters whose start lies more
/// than 4,096 characters from the end: the TypeScript SDK redacts its
/// buffer before each cut, so the token is replaced whole there, and the
/// quoted end must hold none of it here either.
#[tokio::test]
async fn a_token_longer_than_the_quote_is_left_out_even_when_it_starts_far_back() {
    let token: String = ["q7W", "x2Z", "m9K"].concat().repeat(500);
    let written = format!("{} Authorization: Bearer {token}\n", "x".repeat(1000));
    assert!(written.len() < 8 * 1024 && written.len() - written.find(&token).unwrap() > 4096);
    let error = process_error(json!(written), None).await;
    let quoted = quoted(&error).unwrap();
    assert!(!quoted.contains("q7Wx2Z"), "{quoted}");
    assert!(quoted.ends_with("Bearer <token>"), "{quoted}");
}

#[tokio::test]
async fn the_stderr_callback_receives_credentials_unredacted() {
    let (callback, received) = recording();
    let written = format!("Authorization: Bearer {}\n", bearer_token());
    let error = process_error(json!(written), Some(callback)).await;
    assert_eq!(*received.lock().unwrap(), std::slice::from_ref(&written));
    assert!(!error.to_string().contains(&bearer_token()), "{error}");
}

#[tokio::test]
async fn with_a_callback_a_failed_process_still_quotes_its_error_output() {
    let (callback, _received) = recording();
    let error = process_error(json!("Starting\nError: invalid API key\n"), Some(callback)).await;
    assert_eq!(error.stderr(), Some("Starting\nError: invalid API key"));
    assert!(
        error
            .to_string()
            .ends_with(". stderr: Starting\nError: invalid API key"),
        "{error}"
    );
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn without_a_callback_the_cli_error_output_is_a_pipe() {
    let fake = Fake::new(json!({"steps": [{"wait_for_eof": true}]}));
    let transport = SubprocessTransport::new(fake.build());
    transport.connect().await.unwrap();
    let pid = transport.process_id().unwrap();
    let target = std::fs::read_link(format!("/proc/{pid}/fd/2")).unwrap();
    transport.close().await.unwrap();
    assert!(
        target.to_string_lossy().starts_with("pipe:["),
        "{}",
        target.display()
    );
}

fn with_permission_callback(builder: ClaudeAgentOptionsBuilder) -> ClaudeAgentOptionsBuilder {
    builder.can_use_tool(
        |_tool: String, _input: Value, _context: ToolPermissionContext| async {
            Ok::<_, BoxError>(PermissionResult::allow())
        },
    )
}

async fn connect_and_disconnect(options: ClaudeAgentOptionsBuilder) {
    let client = ClaudeSdkClient::new(options.build().unwrap());
    client.connect().await.unwrap();
    client.disconnect().await.unwrap();
}

#[tokio::test]
async fn the_shadow_warning_is_emitted_once_per_process_for_each_text() {
    let (warnings, _guard) = Warnings::install();
    let fake = Fake::new(json!({"auto_reply": true, "steps": []}));
    for _ in 0..2 {
        connect_and_disconnect(with_permission_callback(fake.options()).allowed_tools(["Glob"]))
            .await;
    }
    let shadowed = |warnings: &Warnings| -> Vec<String> {
        warnings
            .all()
            .into_iter()
            .filter(|message| message.contains(SHADOWED))
            .collect()
    };
    let first = shadowed(&warnings);
    assert_eq!(first.len(), 1, "{first:?}");
    assert!(first[0].contains("Glob"), "{}", first[0]);

    for _ in 0..2 {
        connect_and_disconnect(
            with_permission_callback(fake.options()).allowed_tools(["WebFetch"]),
        )
        .await;
    }
    let both = shadowed(&warnings);
    assert_eq!(both.len(), 2, "{both:?}");
    assert!(both[1].contains("WebFetch"), "{}", both[1]);
}

#[tokio::test]
async fn a_cli_version_other_than_the_tested_one_logs_no_warning() {
    let (warnings, _guard) = Warnings::install();
    for version in ["2.0.20", "99.99.99"] {
        let fake = Fake::new(json!({"claude_code_version": version, "steps": [{"exit": 0}]}));
        let transport = SubprocessTransport::new(fake.build());
        transport.connect().await.unwrap();
        collect(transport.read_messages()).await;
        transport.close().await.unwrap();
    }
    assert_eq!(warnings.all(), Vec::<String>::new());
}

/// Runs one session in a process of its own, as the scenario and mode in
/// the environment say, so what the session writes to the standard error
/// of the process can be read. Does nothing in a normal test run.
#[test]
fn host_process_for_the_output_tests() {
    let Some(scenario) = std::env::var_os(HOST_SCENARIO_VARIABLE) else {
        return;
    };
    let mode = std::env::var(HOST_MODE_VARIABLE).unwrap_or_default();
    let options = common::options_for(std::path::Path::new(&scenario));
    let run = move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            match mode.as_str() {
                "shadowed" => {
                    connect_and_disconnect(
                        with_permission_callback(options).allowed_tools(["Read"]),
                    )
                    .await;
                }
                "verbatim" => run_transport(options.verbatim_prompts(true)).await,
                _ => run_transport(options).await,
            }
        });
        println!("host-session-ended");
    };
    if std::env::var(HOST_MODE_VARIABLE).as_deref() == Ok("scoped") {
        tracing::subscriber::with_default(tracing::subscriber::NoSubscriber::default(), run);
    } else {
        run();
    }
}

async fn run_transport(options: ClaudeAgentOptionsBuilder) {
    let transport = SubprocessTransport::new(options.build().unwrap());
    transport.connect().await.unwrap();
    collect(transport.read_messages()).await;
    transport.close().await.unwrap();
}

/// What a host process running `scenario` in `mode` printed: its standard
/// output and standard error. With `closed_stderr`, the standard error of
/// the host is a pipe nobody reads, closed at once.
fn host_output(
    scenario: &Fake,
    mode: &str,
    environment: &[(&str, &str)],
    closed_stderr: bool,
) -> (String, String) {
    let mut host = std::process::Command::new(std::env::current_exe().unwrap());
    host.args([
        "host_process_for_the_output_tests",
        "--exact",
        "--nocapture",
        "--test-threads=1",
    ]);
    host.env(HOST_SCENARIO_VARIABLE, &scenario.scenario)
        .env(HOST_MODE_VARIABLE, mode)
        .env_remove(SKIP_VERSION_CHECK_VARIABLE)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    host.env(common::FAKE_CLAUDE_VARIABLE, common::fake_claude());
    for (name, value) in environment {
        host.env(name, value);
    }
    let mut child = host.spawn().unwrap();
    if closed_stderr {
        drop(child.stderr.take());
    }
    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("host-session-ended"), "{stdout}\n{stderr}");
    (stdout, stderr)
}

fn versionless() -> Fake {
    Fake::new(json!({
        "claude_code_version": null,
        "steps": [{"emit": {"type": "system", "subtype": "init"}}, {"exit": 0}],
    }))
}

#[test]
fn without_a_callback_the_cli_error_output_appears_on_the_program_stderr() {
    let fake = Fake::new(json!({
        "steps": [{"stderr": format!("{STDERR_MARKER}\n")}, {"exit": 0}],
    }));
    let (_, stderr) = host_output(&fake, "", &[], false);
    assert!(stderr.contains(STDERR_MARKER), "{stderr}");
}

#[test]
fn a_program_whose_stderr_is_closed_runs_the_session_to_its_end() {
    let fake = Fake::new(json!({
        "auto_reply": true,
        "steps": [
            {"stderr": format!("{STDERR_MARKER}\n").repeat(2000)},
            {"emit": result_frame()},
            {"exit": 0},
        ],
    }));
    host_output(&fake, "", &[], true);
}

#[test]
fn without_a_global_subscriber_the_version_warning_is_printed() {
    let (_, stderr) = host_output(&versionless(), "", &[], false);
    let line = stderr
        .lines()
        .find(|line| line.contains(TOO_OLD))
        .unwrap_or_else(|| panic!("{stderr}"));
    assert!(line.starts_with("Claude Code at "), "{line}");
}

#[test]
fn a_subscriber_scoped_with_with_default_still_lets_the_warning_print() {
    let (_, stderr) = host_output(&versionless(), "scoped", &[], false);
    assert!(stderr.contains(TOO_OLD), "{stderr}");
}

#[test]
fn without_a_global_subscriber_the_verbatim_prompts_warning_is_printed() {
    let fake = Fake::new(json!({"claude_code_version": "2.1.200", "steps": [{"exit": 0}]}));
    let (_, stderr) = host_output(&fake, "verbatim", &[], false);
    assert!(stderr.contains(VERBATIM), "{stderr}");
    assert!(stderr.contains("version 2.1.200 at"), "{stderr}");
}

#[test]
fn an_untested_cli_version_prints_no_warning() {
    let fake = Fake::new(json!({"claude_code_version": "2.0.20", "steps": [{"exit": 0}]}));
    let (_, stderr) = host_output(&fake, "", &[], false);
    assert!(!stderr.contains("Claude Code"), "{stderr}");
}

#[test]
fn the_skip_variable_silences_the_version_warning() {
    let (_, stderr) = host_output(
        &versionless(),
        "",
        &[(SKIP_VERSION_CHECK_VARIABLE, "1")],
        false,
    );
    assert!(!stderr.contains(TOO_OLD), "{stderr}");
}

#[test]
fn without_a_global_subscriber_the_shadow_warning_is_printed() {
    let fake = Fake::new(json!({"auto_reply": true, "steps": []}));
    let (_, stderr) = host_output(&fake, "shadowed", &[], false);
    assert!(stderr.contains(SHADOWED), "{stderr}");
}

#[test]
fn a_warning_due_on_a_closed_stderr_does_not_stop_the_session() {
    host_output(&versionless(), "", &[], true);
    let fake = Fake::new(json!({"auto_reply": true, "steps": []}));
    host_output(&fake, "shadowed", &[], true);
}
