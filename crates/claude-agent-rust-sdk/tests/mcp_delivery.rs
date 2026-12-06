#![cfg(feature = "testing")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! How MCP server configurations reach the CLI: in the initialize request
//! for a CLI the SDK starts, on the command line with
//! `McpServersDelivery::Argv` or an `sdk-url` entry of `extra_args`, and
//! nowhere for a custom transport whose delivery is unset.

mod common;

use std::path::PathBuf;

use claude_agent_rust_sdk::testing::MockTransport;
use claude_agent_rust_sdk::{
    ClaudeAgentOptions, ClaudeAgentOptionsBuilder, ClaudeSdkClient, ErrorKind, McpServers,
    McpServersDelivery, McpStdioServerConfig, SdkMcpTool, SubprocessTransport, ToolResult,
    create_sdk_mcp_server, query, query_with_transport,
};
use futures_util::StreamExt;
use serde_json::{Value, json};

use common::capture::Warnings;
use common::mock::{cli_answering, drain, initialize_request, is_control_request, success};
use common::{Fake, STEP_LIMIT, strings};

const SECRET: &str = "token-7c1d0f";

fn options() -> ClaudeAgentOptionsBuilder {
    ClaudeAgentOptions::builder().cli_path("/usr/bin/claude")
}

/// Options asking for the initialize delivery, which a custom transport,
/// and a `SubprocessTransport` the application builds, take only when the
/// delivery is set.
fn over_initialize() -> ClaudeAgentOptionsBuilder {
    ClaudeAgentOptions::builder().mcp_servers_delivery(McpServersDelivery::Initialize)
}

fn stdio_server() -> McpStdioServerConfig {
    McpStdioServerConfig::new("/path/to/server")
        .args(["--port", "7"])
        .env([("API_TOKEN", SECRET)])
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
struct Echo {
    text: String,
}

fn sdk_server() -> claude_agent_rust_sdk::McpServerConfig {
    let echo = SdkMcpTool::typed::<Echo>("echo", "Echo the input", |args| async move {
        Ok(ToolResult::text(args.text))
    });
    create_sdk_mcp_server("calculator", None, [echo])
        .unwrap()
        .into()
}

fn with_stdio(builder: ClaudeAgentOptionsBuilder) -> ClaudeAgentOptionsBuilder {
    builder.mcp_server("local", stdio_server())
}

fn mixed(builder: ClaudeAgentOptionsBuilder) -> ClaudeAgentOptionsBuilder {
    with_stdio(builder).mcp_server("calc", sdk_server())
}

fn command(builder: ClaudeAgentOptionsBuilder) -> Vec<String> {
    strings(
        &SubprocessTransport::new(builder.build().unwrap())
            .command_arguments()
            .unwrap(),
    )
}

fn has(command: &[String], argument: &str) -> bool {
    command.iter().any(|existing| existing == argument)
}

fn value_of<'a>(command: &'a [String], flag: &str) -> Option<&'a str> {
    let index = command.iter().position(|argument| argument == flag)?;
    Some(&command[index + 1])
}

fn mcp_config(command: &[String]) -> Value {
    serde_json::from_str(value_of(command, "--mcp-config").expect("--mcp-config")).unwrap()
}

#[test]
fn the_delivery_is_unset_by_default() {
    assert_eq!(ClaudeAgentOptions::default().mcp_servers_delivery, None);
    assert_eq!(
        options()
            .mcp_servers_delivery(McpServersDelivery::Argv)
            .build()
            .unwrap()
            .mcp_servers_delivery,
        Some(McpServersDelivery::Argv)
    );
}

#[test]
fn a_stdio_server_with_initialize_delivery_leaves_the_command_line() {
    let command =
        command(with_stdio(options()).mcp_servers_delivery(McpServersDelivery::Initialize));
    assert!(has(&command, "--await-initialize"), "{command:?}");
    assert!(!has(&command, "--mcp-config"), "{command:?}");
    assert!(
        command.iter().all(|argument| !argument.contains(SECRET)),
        "{command:?}"
    );
}

#[test]
fn a_mixed_map_keeps_only_the_in_process_server_on_the_command_line() {
    let command = command(mixed(options()).mcp_servers_delivery(McpServersDelivery::Initialize));
    assert!(has(&command, "--await-initialize"), "{command:?}");
    assert_eq!(
        mcp_config(&command),
        json!({"mcpServers": {"calc": {"type": "sdk", "name": "calculator"}}})
    );
}

#[test]
fn in_process_servers_alone_give_the_command_line_of_argv_delivery() {
    let sdk_only = |builder: ClaudeAgentOptionsBuilder| builder.mcp_server("calc", sdk_server());
    let initialize =
        command(sdk_only(options()).mcp_servers_delivery(McpServersDelivery::Initialize));
    let argv = command(sdk_only(options()).mcp_servers_delivery(McpServersDelivery::Argv));
    assert_eq!(initialize, argv);
    assert!(!has(&initialize, "--await-initialize"));
}

/// Argv delivery writes the value the crate wrote before the option
/// existed: the whole map, in order, in one `--mcp-config`, as Python's
/// `json.dumps` writes it.
#[test]
fn argv_delivery_writes_every_server_into_mcp_config_as_before() {
    let options = mixed(options()).mcp_servers_delivery(McpServersDelivery::Argv);
    let built = options.clone().build().unwrap();
    let McpServers::Map(servers) = &built.mcp_servers else {
        unreachable!()
    };
    let command = command(options);
    let text = value_of(&command, "--mcp-config").unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(text).unwrap(),
        json!({ "mcpServers": servers })
    );
    #[cfg(feature = "preserve-order")]
    assert_eq!(
        text,
        r#"{"mcpServers": {"local": {"command": "/path/to/server", "args": ["--port", "7"], "env": {"API_TOKEN": "token-7c1d0f"}}, "calc": {"type": "sdk", "name": "calculator"}}}"#
    );
    assert!(!has(&command, "--await-initialize"));
}

#[test]
fn json_and_path_configurations_use_mcp_config_whatever_the_delivery() {
    let json = r#"{"mcpServers": {"local": {"command": "server"}}}"#;
    let path = PathBuf::from("/path/to/mcp.json");
    for delivery in [McpServersDelivery::Initialize, McpServersDelivery::Argv] {
        let from_json = command(
            options()
                .mcp_servers(McpServers::Json(json.to_owned()))
                .mcp_servers_delivery(delivery),
        );
        assert_eq!(value_of(&from_json, "--mcp-config"), Some(json));
        assert!(!has(&from_json, "--await-initialize"));
        let from_path = command(
            options()
                .mcp_servers(McpServers::Path(path.clone()))
                .mcp_servers_delivery(delivery),
        );
        assert_eq!(
            value_of(&from_path, "--mcp-config"),
            Some(path.to_string_lossy().as_ref())
        );
        assert!(!has(&from_path, "--await-initialize"));
    }
}

#[test]
fn strict_mcp_config_stays_on_the_command_line_with_either_delivery() {
    for delivery in [McpServersDelivery::Initialize, McpServersDelivery::Argv] {
        let command = command(
            with_stdio(options())
                .strict_mcp_config(true)
                .mcp_servers_delivery(delivery),
        );
        assert!(has(&command, "--strict-mcp-config"), "{delivery:?}");
    }
}

/// A mock CLI that answers initialize with `applied` as its
/// `mcp_servers_applied` (left out when `None`) and every prompt with a
/// result.
fn cli_applying(applied: Option<Value>) -> MockTransport {
    cli_answering(move |frame| {
        if is_control_request(frame, "initialize") {
            let response = match &applied {
                Some(applied) => json!({"mcp_servers_applied": applied}),
                None => json!({}),
            };
            vec![success(frame, response)]
        } else if frame["type"] == "user" {
            vec![common::mock::result("done")]
        } else {
            Vec::new()
        }
    })
}

#[tokio::test(start_paused = true)]
async fn the_initialize_request_carries_each_server_as_mcp_config_wrote_it() {
    let transport = cli_applying(Some(json!(true)));
    let client = ClaudeSdkClient::with_transport(
        with_stdio(over_initialize()).build().unwrap(),
        transport.clone(),
    );
    client.connect().await.unwrap();
    let argv = command(with_stdio(options()).mcp_servers_delivery(McpServersDelivery::Argv));
    assert_eq!(
        initialize_request(&transport)["mcpServers"],
        mcp_config(&argv)["mcpServers"]
    );
    assert_eq!(
        initialize_request(&transport)["mcpServers"]["local"]["env"]["API_TOKEN"],
        SECRET
    );
    client.disconnect().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn a_mixed_map_sends_only_the_other_servers_in_the_initialize_request() {
    let transport = cli_applying(Some(json!(true)));
    let client = ClaudeSdkClient::with_transport(
        mixed(over_initialize()).build().unwrap(),
        transport.clone(),
    );
    client.connect().await.unwrap();
    let servers = initialize_request(&transport)["mcpServers"].clone();
    assert_eq!(
        servers.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["local"]
    );
    client.disconnect().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn argv_delivery_sends_the_initialize_request_of_before() {
    let transport = cli_applying(None);
    let options = mixed(over_initialize())
        .mcp_servers_delivery(McpServersDelivery::Argv)
        .build()
        .unwrap();
    let client = ClaudeSdkClient::with_transport(options, transport.clone());
    client.connect().await.unwrap();
    assert_eq!(
        initialize_request(&transport),
        json!({"subtype": "initialize", "hooks": null})
    );
    client.disconnect().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn a_session_whose_servers_were_applied_proceeds_and_exposes_the_answer() {
    let transport = cli_applying(Some(json!(true)));
    let client = ClaudeSdkClient::with_transport(
        with_stdio(over_initialize()).build().unwrap(),
        transport.clone(),
    );
    client.connect().await.unwrap();
    let info = client.server_info().unwrap().unwrap();
    assert_eq!(info["mcp_servers_applied"], true);
    client.query("hi").await.unwrap();
    let messages: Vec<_> = client.receive_response().collect().await;
    assert!(messages.iter().all(Result::is_ok), "{messages:?}");
    client.disconnect().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn servers_the_cli_did_not_apply_give_one_warning_and_the_session_proceeds() {
    let (warnings, _guard) = Warnings::install();
    let transport = cli_applying(Some(json!(false)));
    let options = mixed(over_initialize())
        .mcp_server("remote", McpStdioServerConfig::new("/other"))
        .build()
        .unwrap();
    let messages = drain(query_with_transport("hi", options, transport)).await;
    assert!(messages.iter().all(Result::is_ok), "{messages:?}");
    let tagged: Vec<_> = warnings
        .tagged()
        .into_iter()
        .filter(|event| event.code.as_deref() == Some("CLAUDE_SDK_MCP_SERVERS_NOT_APPLIED"))
        .collect();
    assert_eq!(tagged.len(), 1, "{tagged:?}");
    let message = &tagged[0].message;
    assert!(message.contains("(local, remote)"), "{message}");
    assert!(!message.contains("calc"), "{message}");
    assert!(message.contains("McpServersDelivery::Argv"), "{message}");
    assert_eq!(
        tagged[0].target,
        "claude_agent_rust_sdk::mcp_servers_not_applied"
    );
}

fn assert_too_old(error: &claude_agent_rust_sdk::Error) {
    assert_eq!(error.kind(), ErrorKind::Unsupported, "{error:?}");
    let text = error.to_string();
    assert!(
        text.contains("too old to read MCP servers over stdin"),
        "{text}"
    );
    assert!(text.contains("2.1.326"), "{text}");
    assert!(text.contains("McpServersDelivery::Argv"), "{text}");
}

#[tokio::test(start_paused = true)]
async fn a_cli_that_does_not_answer_mcp_servers_applied_is_refused_before_any_prompt() {
    let transport = cli_applying(None);
    let client = ClaudeSdkClient::with_transport(
        with_stdio(over_initialize()).build().unwrap(),
        transport.clone(),
    );
    let error = client.connect_with_prompt("hi").await.unwrap_err();
    assert_too_old(&error);
    let frames = transport.written_frames();
    assert!(
        frames.iter().all(|frame| frame["type"] != "user"),
        "{frames:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn query_yields_the_too_old_error_before_any_message() {
    let transport = cli_applying(None);
    let options = with_stdio(over_initialize()).build().unwrap();
    let messages = drain(query_with_transport("hi", options, transport.clone())).await;
    let [Err(error)] = messages.as_slice() else {
        panic!("expected one error, got {messages:?}");
    };
    assert_too_old(error);
    assert!(
        transport
            .written_frames()
            .iter()
            .all(|frame| frame["type"] != "user")
    );
}

#[tokio::test(start_paused = true)]
async fn the_answer_is_not_needed_when_no_server_went_through_initialize() {
    let argv = with_stdio(over_initialize())
        .mcp_servers_delivery(McpServersDelivery::Argv)
        .build()
        .unwrap();
    let sdk_only = ClaudeAgentOptions::builder()
        .mcp_server("calc", sdk_server())
        .build()
        .unwrap();
    for options in [argv, sdk_only] {
        let messages = drain(query_with_transport("hi", options, cli_applying(None))).await;
        assert!(messages.iter().all(Result::is_ok), "{messages:?}");
    }
}

/// What the fake CLI read on stdin, in order, from its record file.
fn stdin_frames(record: &std::path::Path) -> Vec<Value> {
    std::fs::read_to_string(record)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|record| record["record"] == "stdin")
        .map(|record| record["frame"].clone())
        .collect()
}

fn recorded(fake: &Fake) -> (ClaudeAgentOptionsBuilder, PathBuf) {
    let record = fake.directory.path().join("record.jsonl");
    let options = fake
        .options()
        .env_var("FAKE_CLAUDE_RECORD", record.to_string_lossy());
    (options, record)
}

fn one_turn() -> Fake {
    Fake::new(json!({
        "auto_reply": true,
        "steps": [
            {"expect": {"type": "user"}},
            {"emit": {"type": "result", "subtype": "success", "duration_ms": 1,
                      "duration_api_ms": 1, "is_error": false, "num_turns": 1,
                      "session_id": "s", "result": "done"}},
        ],
    }))
}

fn assert_initialize_first(record: &std::path::Path) {
    let frames = stdin_frames(record);
    assert_eq!(frames[0]["type"], "control_request", "{frames:?}");
    assert_eq!(frames[0]["request"]["subtype"], "initialize");
    assert_eq!(
        frames[0]["request"]["mcpServers"]["local"]["env"]["API_TOKEN"],
        SECRET
    );
}

#[tokio::test]
async fn query_writes_the_initialize_request_first_and_keeps_the_secret_off_argv() {
    let fake = one_turn();
    let (options, record) = recorded(&fake);
    let messages: Vec<_> = query("hi", with_stdio(options).build().unwrap())
        .collect()
        .await;
    let init = messages[0].as_ref().unwrap();
    let claude_agent_rust_sdk::Message::System(system) = init else {
        panic!("{init:?}");
    };
    let arguments = system.data()["fake_args"].to_string();
    assert!(arguments.contains("--await-initialize"), "{arguments}");
    assert!(!arguments.contains(SECRET), "{arguments}");
    assert!(messages.iter().all(Result::is_ok), "{messages:?}");
    assert_initialize_first(&record);
}

#[tokio::test]
async fn the_client_writes_the_initialize_request_first() {
    let fake = one_turn();
    let (options, record) = recorded(&fake);
    let client = ClaudeSdkClient::new(with_stdio(options).build().unwrap());
    client.connect().await.unwrap();
    assert_eq!(
        client.server_info().unwrap().unwrap()["mcp_servers_applied"],
        true
    );
    client.query("hi").await.unwrap();
    let messages: Vec<_> = client.receive_response().collect().await;
    assert!(messages.iter().all(Result::is_ok), "{messages:?}");
    client.disconnect().await.unwrap();
    assert_initialize_first(&record);
}

fn mcp_request(request_id: &str, id: u64, method: &str, params: Value) -> Value {
    json!({"emit": {
        "type": "control_request",
        "request_id": request_id,
        "request": {
            "subtype": "mcp_message",
            "server_name": "calc",
            "message": {"jsonrpc": "2.0", "id": id, "method": method, "params": params},
        },
    }})
}

/// The in-process server of a mixed map stays reachable: the CLI lists its
/// tools through the control channel while the other server came with the
/// initialize request.
#[tokio::test]
async fn the_in_process_server_of_a_mixed_map_answers_tools_list_through_the_bridge() {
    let fake = Fake::new(json!({
        "auto_reply": true,
        "steps": [
            {"expect": {"type": "control_request", "request": {"subtype": "initialize"}}},
            mcp_request("mcp-0", 0, "initialize", json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "claude-code", "version": "2.1.332"},
            })),
            {"expect": {"type": "control_response", "response": {"request_id": "mcp-0"}}},
            {"emit": {
                "type": "control_request",
                "request_id": "mcp-n",
                "request": {
                    "subtype": "mcp_message",
                    "server_name": "calc",
                    "message": {"jsonrpc": "2.0", "method": "notifications/initialized"},
                },
            }},
            {"expect": {"type": "control_response", "response": {"request_id": "mcp-n"}}},
            mcp_request("mcp-1", 1, "tools/list", json!({})),
            {"expect": {"type": "control_response", "response": {"request_id": "mcp-1"}}},
            {"emit": {"type": "fake", "subtype": "tools_listed"}},
            {"wait_for_eof": true},
        ],
    }));
    let (options, record) = recorded(&fake);
    let client = ClaudeSdkClient::new(mixed(options).build().unwrap());
    client.connect().await.unwrap();
    let mut messages = client.receive_messages();
    tokio::time::timeout(STEP_LIMIT, async {
        while let Some(message) = messages.next().await {
            if let claude_agent_rust_sdk::Message::Unknown(unknown) = message.unwrap()
                && unknown["subtype"] == "tools_listed"
            {
                return;
            }
        }
        panic!("the session ended before the tools were listed");
    })
    .await
    .unwrap();
    drop(messages);
    client.disconnect().await.unwrap();
    let frames = stdin_frames(&record);
    let answer = frames
        .iter()
        .find(|frame| frame["response"]["request_id"] == "mcp-1")
        .unwrap();
    let tools = &answer["response"]["response"]["mcp_response"]["result"]["tools"];
    assert_eq!(tools[0]["name"], "echo", "{answer}");
    assert_eq!(
        frames[0]["request"]["mcpServers"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        ["local"]
    );
}

/// A CLI older than 2.1.261 exits at once on `--await-initialize`; with no
/// `stderr` callback, the error keeps the exit and the CLI's error output,
/// and names the opt-out before the quoted output, as TypeScript 0.3.335
/// words it.
#[tokio::test]
async fn a_cli_that_does_not_know_await_initialize_fails_with_the_opt_out_hint() {
    let fake = unknown_await_initialize();
    let client = ClaudeSdkClient::new(with_stdio(fake.options()).build().unwrap());
    let error = client.connect().await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Process, "{error:?}");
    assert!(
        error
            .stderr()
            .is_some_and(|stderr| stderr.contains("unknown option '--await-initialize'")),
        "{error:?}"
    );
    let text = error.to_string();
    assert!(
        text.ends_with(
            ". This SDK sends MCP servers over stdin by default (--await-initialize), which \
             needs Claude Code 2.1.326 or newer: update the Claude Code you start, or set \
             McpServersDelivery::Argv, which puts the servers' env and headers on its command \
             line. stderr: error: unknown option '--await-initialize'"
        ),
        "{text}"
    );
    assert!(
        text.contains("2.1.326") && text.contains("McpServersDelivery::Argv"),
        "{text}"
    );
}

fn unknown_await_initialize() -> Fake {
    Fake::new(json!({
        "init": false,
        "read_stdin": false,
        "steps": [
            {"stderr": "error: unknown option '--await-initialize'\n"},
            {"exit": 1},
        ],
    }))
}

#[tokio::test]
async fn the_opt_out_hint_is_left_out_when_the_servers_go_on_the_command_line() {
    let fake = unknown_await_initialize();
    let options = with_stdio(fake.options())
        .mcp_servers_delivery(McpServersDelivery::Argv)
        .build()
        .unwrap();
    let error = ClaudeSdkClient::new(options).connect().await.unwrap_err();
    assert!(
        matches!(
            error.kind(),
            ErrorKind::Process | ErrorKind::ConnectionClosed
        ),
        "the write of the initialize request can meet the exited process first: {error:?}"
    );
    let text = error.to_string();
    assert!(!text.contains("McpServersDelivery::Argv"), "{text}");
}

#[tokio::test]
async fn the_opt_out_hint_is_left_out_when_the_cli_fails_for_another_reason() {
    let fake = Fake::new(json!({
        "init": false,
        "read_stdin": false,
        "steps": [{"stderr": "error: invalid API key\n"}, {"exit": 1}],
    }));
    let error = ClaudeSdkClient::new(with_stdio(fake.options()).build().unwrap())
        .connect()
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Process, "{error:?}");
    let text = error.to_string();
    assert!(!text.contains("McpServersDelivery::Argv"), "{text}");
    assert!(text.ends_with(". stderr: error: invalid API key"), "{text}");
}

/// A fake CLI that predates `mcp_servers_applied` (2.1.300) answers
/// initialize without it: the session is refused.
#[tokio::test]
async fn a_cli_older_than_2_1_326_is_refused_with_the_opt_out() {
    let fake = Fake::new(json!({
        "claude_code_version": "2.1.300",
        "auto_reply": true,
        "steps": [],
    }));
    let messages: Vec<_> = query("hi", with_stdio(fake.options()).build().unwrap())
        .collect()
        .await;
    let error = messages
        .iter()
        .find_map(|message| message.as_ref().err())
        .expect("the session was refused");
    assert_too_old(error);
}

/// The arguments the fake CLI received, from its init message.
fn fake_args(
    messages: &[claude_agent_rust_sdk::Result<claude_agent_rust_sdk::Message>],
) -> Vec<String> {
    let Some(Ok(claude_agent_rust_sdk::Message::System(system))) = messages.first() else {
        panic!("{messages:?}");
    };
    serde_json::from_value(system.data()["fake_args"].clone()).unwrap()
}

#[tokio::test]
async fn an_sdk_url_extra_arg_puts_the_servers_on_mcp_config_and_out_of_the_initialize_request() {
    let fake = one_turn();
    let (options, record) = recorded(&fake);
    let options = with_stdio(options)
        .extra_arg("sdk-url", Some("wss://example.invalid/session"))
        .build()
        .unwrap();
    let messages: Vec<_> = query("hi", options).collect().await;
    assert!(messages.iter().all(Result::is_ok), "{messages:?}");
    let arguments = fake_args(&messages);
    assert!(!has(&arguments, "--await-initialize"), "{arguments:?}");
    assert_eq!(
        mcp_config(&arguments)["mcpServers"]["local"]["env"]["API_TOKEN"],
        SECRET
    );
    let frames = stdin_frames(&record);
    assert_eq!(frames[0]["request"]["subtype"], "initialize");
    assert!(
        frames[0]["request"].get("mcpServers").is_none(),
        "{frames:?}"
    );
}

#[test]
fn an_extra_arg_key_starting_with_sdk_url_equals_puts_the_servers_on_mcp_config() {
    let command = command(
        with_stdio(options())
            .mcp_servers_delivery(McpServersDelivery::Initialize)
            .extra_arg("sdk-url=wss://example.invalid/session", None),
    );
    assert!(!has(&command, "--await-initialize"), "{command:?}");
    assert!(mcp_config(&command)["mcpServers"]["local"].is_object());
}

#[test]
fn an_sdk_url_extra_arg_wins_over_an_explicit_initialize_delivery() {
    let command = command(
        with_stdio(options())
            .mcp_servers_delivery(McpServersDelivery::Initialize)
            .extra_arg("sdk-url", Some("wss://example.invalid/session")),
    );
    assert!(!has(&command, "--await-initialize"), "{command:?}");
    assert!(mcp_config(&command)["mcpServers"]["local"].is_object());
}

#[tokio::test(start_paused = true)]
async fn an_sdk_url_extra_arg_needs_no_mcp_servers_applied_answer() {
    let transport = cli_applying(None);
    let options = with_stdio(over_initialize())
        .extra_arg("sdk-url", Some("wss://example.invalid/session"))
        .build()
        .unwrap();
    let client = ClaudeSdkClient::with_transport(options, transport.clone());
    client.connect().await.unwrap();
    assert!(initialize_request(&transport).get("mcpServers").is_none());
    client.disconnect().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn an_mcp_servers_applied_answer_that_is_not_a_boolean_is_refused_like_a_missing_one() {
    let transport = cli_applying(Some(json!("yes")));
    let client = ClaudeSdkClient::with_transport(
        with_stdio(over_initialize()).build().unwrap(),
        transport.clone(),
    );
    let error = client.connect_with_prompt("hi").await.unwrap_err();
    assert_too_old(&error);
    let frames = transport.written_frames();
    assert!(
        frames.iter().all(|frame| frame["type"] != "user"),
        "{frames:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_custom_transport_with_the_delivery_unset_receives_no_server_and_its_query_runs() {
    let transport = cli_applying(None);
    let options = with_stdio(ClaudeAgentOptions::builder()).build().unwrap();
    let messages = drain(query_with_transport("hi", options, transport.clone())).await;
    assert!(
        initialize_request(&transport).get("mcpServers").is_none(),
        "{:?}",
        initialize_request(&transport)
    );
    assert!(messages.iter().all(Result::is_ok), "{messages:?}");
    assert!(
        messages
            .iter()
            .any(|message| matches!(message, Ok(claude_agent_rust_sdk::Message::Result(_)))),
        "{messages:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_client_over_a_custom_transport_with_the_delivery_unset_sends_no_server() {
    let transport = cli_applying(None);
    let client = ClaudeSdkClient::with_transport(
        with_stdio(ClaudeAgentOptions::builder()).build().unwrap(),
        transport.clone(),
    );
    client.connect().await.unwrap();
    assert!(initialize_request(&transport).get("mcpServers").is_none());
    client.disconnect().await.unwrap();
}

#[test]
fn a_subprocess_transport_the_application_builds_writes_unset_servers_on_mcp_config() {
    let command = command(with_stdio(options()));
    assert!(!has(&command, "--await-initialize"), "{command:?}");
    assert_eq!(
        mcp_config(&command)["mcpServers"]["local"]["env"]["API_TOKEN"],
        SECRET
    );
}

fn typed_stdio_server() -> McpStdioServerConfig {
    serde_json::from_value(json!({"type": "stdio", "command": "node"})).unwrap()
}

#[test]
fn a_stdio_server_read_with_its_type_writes_it_first_on_mcp_config() {
    let command = command(
        options()
            .mcp_server("local", typed_stdio_server())
            .mcp_servers_delivery(McpServersDelivery::Argv),
    );
    assert_eq!(
        mcp_config(&command),
        json!({"mcpServers": {"local": {"type": "stdio", "command": "node"}}})
    );
    #[cfg(feature = "preserve-order")]
    assert_eq!(
        value_of(&command, "--mcp-config"),
        Some(r#"{"mcpServers": {"local": {"type": "stdio", "command": "node"}}}"#)
    );
}

#[tokio::test]
async fn a_stdio_server_read_with_its_type_keeps_it_first_in_the_initialize_request() {
    let fake = one_turn();
    let (options, record) = recorded(&fake);
    let options = options
        .mcp_server("local", typed_stdio_server())
        .build()
        .unwrap();
    let messages: Vec<_> = query("hi", options).collect().await;
    assert!(messages.iter().all(Result::is_ok), "{messages:?}");
    let frames = stdin_frames(&record);
    let local = &frames[0]["request"]["mcpServers"]["local"];
    assert_eq!(local, &json!({"type": "stdio", "command": "node"}));
    let text = std::fs::read_to_string(&record).unwrap();
    let initialize_line = text
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|record| record["record"] == "stdin")
        .unwrap();
    let written = initialize_line["text"].as_str().unwrap();
    #[cfg(feature = "preserve-order")]
    assert!(
        written.contains(r#""local":{"type":"stdio","command":"node"}"#),
        "{written}"
    );
}

#[test]
fn a_stdio_server_built_without_a_type_is_written_without_one() {
    let written = serde_json::to_value(claude_agent_rust_sdk::McpServerConfig::from(
        McpStdioServerConfig::new("node"),
    ))
    .unwrap();
    assert_eq!(written, json!({"command": "node"}));
}
