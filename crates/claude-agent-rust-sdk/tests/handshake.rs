#![cfg(feature = "testing")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! The order of the initialize handshake: the first prompt and the control
//! calls go right after the initialize request, as the TypeScript SDK sends
//! them, unless the session holds them for the answer (hooks, a permission
//! callback, MCP servers in the request).

mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use claude_agent_rust_sdk::testing::MockTransport;
use claude_agent_rust_sdk::{
    ClaudeAgentOptions, ClaudeSdkClient, ErrorKind, HookFailureMode, HookMatcher,
    McpServersDelivery, McpStdioServerConfig, Message, PermissionResult, Prompt,
    query_with_transport,
};
use futures_util::{StreamExt, stream};
use serde_json::{Value, json};

use common::mock::{
    assistant, drain, is_control_request, passive_hook, refusal, requests, result, settle,
    silent_cli, success, written,
};

/// A CLI that answers initialize only once it has read the user frame, and
/// answers that frame with an assistant message and a result.
fn cli_answering_initialize_after_the_prompt() -> MockTransport {
    let transport = silent_cli();
    let initialize: Arc<Mutex<Option<Value>>> = Arc::default();
    transport.respond_with(move |frame| {
        if is_control_request(frame, "initialize") {
            *initialize.lock().unwrap() = Some(frame.clone());
            return Vec::new();
        }
        if frame["type"] == "control_request" {
            return vec![success(frame, json!({}))];
        }
        if frame["type"] != "user" {
            return Vec::new();
        }
        let mut replies = Vec::new();
        if let Some(initialize) = initialize.lock().unwrap().take() {
            replies.push(success(&initialize, json!({})));
        }
        replies.extend([assistant("Hello!"), result("Hello!")]);
        replies
    });
    transport
}

fn initialize_frame(transport: &MockTransport) -> Value {
    requests(transport, "initialize")
        .into_iter()
        .next()
        .expect("the initialize request was written")
}

/// The kinds of the frames written, `control_request` ones as their
/// subtype.
fn written_kinds(transport: &MockTransport) -> Vec<String> {
    transport
        .written_frames()
        .iter()
        .map(|frame| match frame["type"].as_str() {
            Some("control_request") => frame["request"]["subtype"].as_str().unwrap().to_owned(),
            other => other.unwrap_or_default().to_owned(),
        })
        .collect()
}

fn with_permission_callback() -> ClaudeAgentOptions {
    ClaudeAgentOptions::builder()
        .can_use_tool(async |_tool_name, _input, _context| Ok(PermissionResult::allow()))
        .build()
        .unwrap()
}

#[tokio::test(start_paused = true)]
async fn query_writes_the_prompt_right_after_the_initialize_request_when_nothing_holds_it() {
    let transport = cli_answering_initialize_after_the_prompt();
    let items = drain(query_with_transport(
        "Hello",
        ClaudeAgentOptions::default(),
        transport.clone(),
    ))
    .await;
    assert!(
        matches!(items.last(), Some(Ok(Message::Result(_)))),
        "{items:?}"
    );
    assert_eq!(written_kinds(&transport)[..2], ["initialize", "user"]);
}

#[tokio::test(start_paused = true)]
async fn connect_with_prompt_returns_when_the_cli_answers_initialize_after_the_prompt() {
    let transport = cli_answering_initialize_after_the_prompt();
    let client = ClaudeSdkClient::with_transport(ClaudeAgentOptions::default(), transport.clone());
    client.connect_with_prompt("Hello").await.unwrap();
    assert_eq!(written_kinds(&transport)[..2], ["initialize", "user"]);
    client.disconnect().await.unwrap();
}

/// Runs a query with `options` against a CLI that answers initialize only
/// when told, and checks that the user frame waits for that answer.
async fn prompt_waits_for_the_initialize_answer(options: ClaudeAgentOptions, answer: Value) {
    let transport = silent_cli();
    let items = tokio::spawn(drain(query_with_transport(
        "Hello",
        options,
        transport.clone(),
    )));
    settle().await;
    assert!(written(&transport, "user").is_empty(), "the prompt is held");

    transport.push_frame(success(&initialize_frame(&transport), answer));
    settle().await;
    assert_eq!(written_kinds(&transport)[..2], ["initialize", "user"]);
    transport.push_frame(result("done"));
    let items = items.await.unwrap();
    assert!(items.iter().all(Result::is_ok), "{items:?}");
}

#[tokio::test(start_paused = true)]
async fn a_stdio_server_in_the_initialize_request_holds_the_prompt_until_the_answer() {
    let options = ClaudeAgentOptions::builder()
        .mcp_servers_delivery(McpServersDelivery::Initialize)
        .mcp_server("files", McpStdioServerConfig::new("/path/to/server"))
        .build()
        .unwrap();
    prompt_waits_for_the_initialize_answer(options, json!({"mcp_servers_applied": true})).await;
}

#[tokio::test(start_paused = true)]
async fn a_hook_set_to_block_holds_the_prompt_until_the_answer() {
    let options = ClaudeAgentOptions::builder()
        .hook(
            "PreToolUse",
            HookMatcher::new()
                .hook(passive_hook())
                .on_failure(HookFailureMode::Block),
        )
        .build()
        .unwrap();
    prompt_waits_for_the_initialize_answer(options, json!({"hook_on_failure_supported": true}))
        .await;
}

#[tokio::test(start_paused = true)]
async fn a_hook_without_on_failure_holds_the_prompt_until_the_answer() {
    let options = ClaudeAgentOptions::builder()
        .hook("PreToolUse", HookMatcher::new().hook(passive_hook()))
        .build()
        .unwrap();
    prompt_waits_for_the_initialize_answer(options, json!({})).await;
}

#[tokio::test(start_paused = true)]
async fn a_permission_callback_holds_the_prompt_until_the_initialize_answer() {
    prompt_waits_for_the_initialize_answer(with_permission_callback(), json!({})).await;
}

#[tokio::test(start_paused = true)]
async fn a_held_prompt_is_not_written_after_a_failed_initialize() {
    let transport = silent_cli();
    transport.respond_with(|frame| {
        if is_control_request(frame, "initialize") {
            vec![refusal(frame, "Initialize refused")]
        } else {
            Vec::new()
        }
    });
    let items = drain(query_with_transport(
        "Hello",
        with_permission_callback(),
        transport.clone(),
    ))
    .await;
    assert_eq!(items.len(), 1, "{items:?}");
    let error = items[0].as_ref().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Control);
    assert!(error.to_string().contains("Initialize refused"), "{error}");
    assert!(written(&transport, "user").is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_held_prompt_is_not_written_when_the_cli_cannot_honor_a_blocking_hook() {
    let transport = silent_cli();
    transport.respond_with(|frame| {
        if is_control_request(frame, "initialize") {
            vec![success(frame, json!({}))]
        } else {
            Vec::new()
        }
    });
    let options = ClaudeAgentOptions::builder()
        .hook(
            "PreToolUse",
            HookMatcher::new()
                .hook(passive_hook())
                .on_failure(HookFailureMode::Block),
        )
        .build()
        .unwrap();
    let items = drain(query_with_transport("Hello", options, transport.clone())).await;
    assert_eq!(
        items[0]
            .as_ref()
            .err()
            .map(claude_agent_rust_sdk::Error::kind),
        Some(ErrorKind::Unsupported)
    );
    assert!(written(&transport, "user").is_empty());
}

#[tokio::test(start_paused = true)]
async fn an_unheld_prompt_with_a_failed_initialize_ends_with_the_control_error_and_closes_the_cli()
{
    let transport = silent_cli();
    transport.respond_with(|frame| {
        if frame["type"] == "user" {
            vec![assistant("too late")]
        } else {
            Vec::new()
        }
    });
    let items = tokio::spawn(drain(query_with_transport(
        "Hello",
        ClaudeAgentOptions::default(),
        transport.clone(),
    )));
    settle().await;
    assert_eq!(
        written(&transport, "user").len(),
        1,
        "the prompt is not held"
    );
    transport.push_frame(refusal(&initialize_frame(&transport), "Initialize refused"));
    let items = items.await.unwrap();
    assert_eq!(items.len(), 1, "{items:?}");
    let error = items[0].as_ref().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Control);
    assert!(error.to_string().contains("Initialize refused"), "{error}");
    assert!(transport.is_closed());
}

#[tokio::test(start_paused = true)]
async fn interrupt_during_the_handshake_is_sent_after_the_initialize_request_and_answered() {
    let transport = silent_cli();
    transport.respond_with(|frame| {
        if is_control_request(frame, "interrupt") {
            vec![success(frame, json!({}))]
        } else {
            Vec::new()
        }
    });
    let client = ClaudeSdkClient::with_transport(ClaudeAgentOptions::default(), transport.clone());
    let answer = async {
        settle().await;
        settle().await;
        assert_eq!(written_kinds(&transport), ["initialize", "interrupt"]);
        transport.push_frame(success(&initialize_frame(&transport), json!({})));
    };
    let interrupt = async {
        settle().await;
        client.interrupt().await
    };
    let (connected, interrupted, ()) = tokio::join!(client.connect(), interrupt, answer);
    connected.unwrap();
    interrupted.unwrap();
    client.disconnect().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn interrupt_during_a_held_handshake_waits_for_the_initialize_answer() {
    let transport = silent_cli();
    transport.respond_with(|frame| {
        if is_control_request(frame, "interrupt") {
            vec![success(frame, json!({}))]
        } else {
            Vec::new()
        }
    });
    let client = ClaudeSdkClient::with_transport(with_permission_callback(), transport.clone());
    let answer = async {
        settle().await;
        settle().await;
        assert_eq!(written_kinds(&transport), ["initialize"]);
        transport.push_frame(success(&initialize_frame(&transport), json!({})));
        settle().await;
        assert_eq!(written_kinds(&transport), ["initialize", "interrupt"]);
    };
    let interrupt = async {
        settle().await;
        client.interrupt().await
    };
    let (connected, interrupted, ()) = tokio::join!(client.connect(), interrupt, answer);
    connected.unwrap();
    interrupted.unwrap();
    client.disconnect().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn receive_messages_during_the_handshake_yields_what_the_cli_writes_before_its_answer() {
    let transport = silent_cli();
    let client = ClaudeSdkClient::with_transport(ClaudeAgentOptions::default(), transport.clone());
    let read = async {
        let mut messages = client.receive_messages();
        messages.next().await
    };
    let answer = async {
        settle().await;
        transport.push_frame(assistant("early"));
        settle().await;
        transport.push_frame(success(&initialize_frame(&transport), json!({})));
    };
    let (connected, first, ()) = tokio::join!(client.connect(), read, answer);
    connected.unwrap();
    let Some(Ok(Message::Assistant(message))) = first else {
        panic!("expected the assistant message, got {first:?}");
    };
    assert_eq!(message.content[0].as_text(), Some("early"));
    client.disconnect().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn receive_messages_during_a_connect_that_fails_ends() {
    let transport = silent_cli();
    let client = ClaudeSdkClient::with_transport(ClaudeAgentOptions::default(), transport.clone());
    let read = async {
        let mut messages = client.receive_messages();
        messages.next().await
    };
    let answer = async {
        settle().await;
        transport.push_frame(refusal(&initialize_frame(&transport), "Initialize refused"));
    };
    let (connected, first, ()) = tokio::join!(client.connect(), read, answer);
    assert_eq!(connected.unwrap_err().kind(), ErrorKind::Control);
    assert!(first.is_none(), "{first:?}");
}

#[tokio::test(start_paused = true)]
async fn an_empty_prompt_stream_keeps_the_input_open_until_the_initialize_answer() {
    let transport = silent_cli();
    let items = tokio::spawn(drain(query_with_transport(
        Prompt::stream(stream::empty::<Value>()),
        ClaudeAgentOptions::default(),
        transport.clone(),
    )));
    settle().await;
    assert!(
        !transport.input_ended(),
        "the input stays open while the CLI owes the initialize answer"
    );

    transport.push_frame(success(&initialize_frame(&transport), json!({})));
    settle().await;
    assert!(transport.input_ended());
    transport.finish();
    let items = items.await.unwrap();
    assert!(items.iter().all(Result::is_ok), "{items:?}");
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_connect_closes_the_cli_although_a_message_stream_holds_the_session() {
    let transport = silent_cli();
    let client = ClaudeSdkClient::with_transport(ClaudeAgentOptions::default(), transport.clone());
    let connect = tokio::time::timeout(Duration::from_secs(1), client.connect());
    let read = async {
        settle().await;
        let mut messages = client.receive_messages();
        tokio::time::timeout(Duration::from_secs(600), messages.next()).await
    };
    let (connected, first) = tokio::join!(connect, read);
    assert!(connected.is_err(), "the connect was cancelled");
    let first = first.expect("the message stream ends once the connect is cancelled");
    assert!(!matches!(first, Some(Ok(_))), "nothing was read: {first:?}");
    settle().await;
    assert!(transport.is_closed());
}
