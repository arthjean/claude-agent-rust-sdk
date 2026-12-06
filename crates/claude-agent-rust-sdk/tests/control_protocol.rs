#![cfg(feature = "testing")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use claude_agent_rust_sdk::ErrorKind;
use claude_agent_rust_sdk::indexmap::IndexMap;
use claude_agent_rust_sdk::{
    AgentDefinition, AsyncHookOutput, ClaudeAgentOptions, ClaudeSdkClient, Error, HookCallback,
    HookEvent, HookFailureMode, HookInput, HookMatcher, HookOutput, HookPermissionDecision,
    Message, PermissionResult, PermissionRuleValue, PermissionUpdate, PermissionUpdateDestination,
    PermissionUpdateKind, PreSkillShellCommandHookSpecificOutput, SkillInvoker, Skills,
    SyncHookOutput, SystemPrompt, SystemPromptCustom, SystemPromptFile, SystemPromptPreset,
    ToolPermissionContext, query_with_transport,
};
use futures_util::StreamExt;
use serde_json::{Value, json};

use common::capture::Warnings;
use common::mock::{
    Recorder, assistant, cli, cli_answering, cli_answering_only_initialize, connected, drain,
    hook_request, initialize_request, is_control_request, options_with_hook, passive_hook, refusal,
    requests, response_to, responses, result, result_texts, settle, success, written,
};

fn default_options() -> ClaudeAgentOptions {
    ClaudeAgentOptions::default()
}

fn answering_prompts() -> claude_agent_rust_sdk::testing::MockTransport {
    cli_answering(|frame| {
        if frame["type"] == "user" {
            vec![assistant("Hello!"), result("Hello!")]
        } else {
            Vec::new()
        }
    })
}

/// The initialize request `query` sends with `options`.
async fn initialize_sent_by_query(options: ClaudeAgentOptions) -> Value {
    let transport = answering_prompts();
    let messages = drain(query_with_transport("Hello", options, transport.clone())).await;
    assert_eq!(result_texts(&messages), ["Hello!"]);
    let frames = transport.written_frames();
    assert_eq!(frames[0]["request"]["subtype"], "initialize");
    frames[0]["request"].clone()
}

#[tokio::test(start_paused = true)]
async fn query_sends_the_snapshot_only_for_the_preset_and_custom_forms() {
    let cases: [(SystemPrompt, Option<bool>); 5] = [
        (
            SystemPromptCustom::new("Be helpful").snapshot(false).into(),
            Some(false),
        ),
        (SystemPromptPreset::new().snapshot(true).into(), Some(true)),
        (SystemPromptPreset::new().into(), None),
        (SystemPromptFile::new("/p.md").into(), None),
        ("Be helpful".into(), None),
    ];
    for (system_prompt, expected) in cases {
        let context = format!("{system_prompt:?}");
        let options = ClaudeAgentOptions::builder()
            .system_prompt(system_prompt)
            .build()
            .unwrap();
        let request = initialize_sent_by_query(options).await;
        assert_eq!(
            request.get("systemPromptSnapshot").and_then(Value::as_bool),
            expected,
            "{context}"
        );
        if expected.is_none() {
            assert!(request.get("systemPromptSnapshot").is_none(), "{context}");
        }
    }
}

#[tokio::test(start_paused = true)]
async fn forward_subagent_text_is_sent_only_when_enabled() {
    for (enabled, expected) in [(true, Some(&Value::Bool(true))), (false, None)] {
        let client_transport = cli();
        let options = ClaudeAgentOptions::builder()
            .forward_subagent_text(enabled)
            .build()
            .unwrap();
        connected(&client_transport, options).await;
        assert_eq!(
            initialize_request(&client_transport).get("forwardSubagentText"),
            expected,
            "forward_subagent_text({enabled})"
        );
    }
    let client_transport = cli();
    connected(&client_transport, ClaudeAgentOptions::default()).await;
    assert!(
        initialize_request(&client_transport)
            .get("forwardSubagentText")
            .is_none()
    );
}

#[tokio::test(start_paused = true)]
async fn control_responses_complete_the_request_with_the_same_id() {
    let transport = cli_answering(|frame| {
        if is_control_request(frame, "mcp_status") {
            vec![success(
                frame,
                json!({"mcpServers": [{"name": "files", "status": "connected"}]}),
            )]
        } else if is_control_request(frame, "get_context_usage") {
            vec![success(
                frame,
                json!({"totalTokens": 42, "maxTokens": 200_000}),
            )]
        } else {
            Vec::new()
        }
    });
    let client = connected(&transport, default_options()).await;
    transport.push_frame(json!({
        "type": "control_response",
        "response": {"subtype": "success", "request_id": "req_999_deadbeef", "response": {"stray": true}},
    }));
    transport.push_frame(json!({"type": "control_response"}));

    let (status, usage) = tokio::join!(client.mcp_status(), client.context_usage());
    let status = status.unwrap();
    assert_eq!(status.mcp_servers.len(), 1);
    assert_eq!(status.mcp_servers[0].name, "files");
    assert_eq!(usage.unwrap().total_tokens, 42);

    client.disconnect().await.unwrap();
    let leaked: Vec<_> = client.receive_messages().collect().await;
    assert_eq!(leaked.len(), 1);
    assert!(
        leaked[0]
            .as_ref()
            .err()
            .is_some_and(Error::is_cli_connection)
    );
}

#[tokio::test(start_paused = true)]
async fn outgoing_control_requests_use_the_upstream_envelope() {
    let transport = cli();
    let client = connected(&transport, default_options()).await;
    client.interrupt().await.unwrap();
    client.set_model(Some("claude-opus-5")).await.unwrap();

    let frames = written(&transport, "control_request");
    assert_eq!(frames.len(), 3);
    for (index, frame) in frames.iter().enumerate() {
        let object = frame.as_object().unwrap();
        let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["request", "request_id", "type"]);

        let request_id = frame["request_id"].as_str().unwrap();
        let parts: Vec<&str> = request_id.split('_').collect();
        assert_eq!(parts.len(), 3, "{request_id}");
        assert_eq!(parts[0], "req");
        assert_eq!(parts[1], (index + 1).to_string());
        assert_eq!(parts[2].len(), 8);
        assert!(
            parts[2]
                .chars()
                .all(|digit| digit.is_ascii_hexdigit() && !digit.is_ascii_uppercase())
        );
    }
    assert_eq!(frames[0]["request"]["subtype"], "initialize");
    assert_eq!(frames[1]["request"], json!({"subtype": "interrupt"}));
    assert_eq!(
        frames[2]["request"],
        json!({"subtype": "set_model", "model": "claude-opus-5"})
    );
    let ids: Vec<&str> = frames
        .iter()
        .map(|frame| frame["request_id"].as_str().unwrap())
        .collect();
    assert_ne!(ids[1].split('_').nth(2), ids[2].split('_').nth(2));
}

#[tokio::test(start_paused = true)]
async fn control_request_without_response_times_out_after_sixty_seconds() {
    let transport = cli_answering_only_initialize();
    let client = connected(&transport, default_options()).await;

    let started = tokio::time::Instant::now();
    let error = client.interrupt().await.unwrap_err();
    assert_eq!(started.elapsed(), Duration::from_secs(60));
    assert!(error.control_subtype() == Some("interrupt"));
    assert_eq!(error.to_string(), "Control request timeout: interrupt");

    let late = success(&requests(&transport, "interrupt")[0], json!({}));
    transport.push_frame(late);
    settle().await;
    transport.respond_with(|frame| vec![success(frame, json!({}))]);
    client.interrupt().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn initialize_without_response_times_out_and_closes_the_transport() {
    let transport = common::mock::silent_cli();
    let client = ClaudeSdkClient::with_transport(default_options(), transport.clone());

    let started = tokio::time::Instant::now();
    let error = client.connect().await.unwrap_err();
    assert_eq!(started.elapsed(), Duration::from_secs(60));
    assert!(error.control_subtype() == Some("initialize"));
    assert!(transport.is_closed());
    assert!(
        client
            .interrupt()
            .await
            .as_ref()
            .err()
            .is_some_and(Error::is_cli_connection)
    );
}

#[tokio::test(start_paused = true)]
async fn error_responses_fail_the_request_with_the_text_of_the_cli() {
    let transport = cli_answering(|frame| {
        if is_control_request(frame, "mcp_reconnect") {
            vec![refusal(frame, "Server not found: files")]
        } else if is_control_request(frame, "stop_task") {
            vec![json!({
                "type": "control_response",
                "response": {"subtype": "error", "request_id": frame["request_id"]},
            })]
        } else if is_control_request(frame, "mcp_toggle") {
            vec![json!({
                "type": "control_response",
                "response": {"subtype": "error", "request_id": frame["request_id"], "error": null},
            })]
        } else {
            Vec::new()
        }
    });
    let client = connected(&transport, default_options()).await;

    let error = client.reconnect_mcp_server("files").await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Control);
    assert_eq!(error.to_string(), "Server not found: files");

    let error = client.stop_task("task-1").await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Control);
    assert_eq!(error.to_string(), "Unknown error");

    let error = client.toggle_mcp_server("files", true).await.unwrap_err();
    assert_eq!(
        error.to_string(),
        "Unknown error",
        "a null error reads as a missing one"
    );

    client.interrupt().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn reader_error_fails_every_pending_request_with_that_error() {
    let transport = cli_answering_only_initialize();
    let client = connected(&transport, default_options()).await;

    let fail = async {
        settle().await;
        assert_eq!(written(&transport, "control_request").len(), 3);
        transport.push_error(Error::process("Command failed", Some(3), None));
    };
    let (interrupt, status, ()) = tokio::join!(client.interrupt(), client.mcp_status(), fail);
    for error in [interrupt.unwrap_err(), status.unwrap_err()] {
        assert_eq!(error.kind(), ErrorKind::Process);
        assert_eq!(error.exit_code(), Some(3));
        assert!(error.to_string().starts_with("Command failed"), "{error}");
    }

    let mut messages = client.receive_messages();
    let streamed = messages.next().await.unwrap().unwrap_err();
    assert_eq!(streamed.exit_code(), Some(3));
    assert!(messages.next().await.is_none());

    assert_eq!(requests(&transport, "set_model").len(), 0);
}

#[tokio::test(start_paused = true)]
async fn a_control_request_after_the_cli_died_is_a_connection_error() {
    let transport = cli_answering_only_initialize();
    let client = connected(&transport, default_options()).await;
    transport.push_error(Error::process("Command failed", Some(3), None));
    settle().await;

    let later = client.set_model(None).await.unwrap_err();
    assert_eq!(later.kind(), ErrorKind::ConnectionClosed);
    assert!(later.is_cli_connection());
    assert!(later.is_retryable());
    assert!(
        later
            .to_string()
            .starts_with("Cannot write to process that exited with error: Command failed"),
        "{later}"
    );
    let cause = std::error::Error::source(&later)
        .and_then(|source| source.downcast_ref::<Error>())
        .unwrap();
    assert_eq!(cause.exit_code(), Some(3));
    assert_eq!(requests(&transport, "set_model").len(), 0);
}

#[tokio::test(start_paused = true)]
async fn clean_end_of_output_fails_pending_requests_at_once() {
    let transport = cli_answering_only_initialize();
    let client = connected(&transport, default_options()).await;

    let finish = async {
        settle().await;
        transport.finish();
    };
    let started = tokio::time::Instant::now();
    let (interrupt, ()) = tokio::join!(client.interrupt(), finish);
    assert_eq!(
        interrupt.as_ref().err().map(Error::kind),
        Some(ErrorKind::ConnectionClosed)
    );
    assert!(started.elapsed() < Duration::from_secs(1));
}

/// A transport whose output stream panics on a frame of type `explode`,
/// standing in for a bug in code the reader task runs.
#[derive(Clone)]
struct PanickingOutput(claude_agent_rust_sdk::testing::MockTransport);

impl claude_agent_rust_sdk::Transport for PanickingOutput {
    async fn connect(&self) -> claude_agent_rust_sdk::Result<()> {
        self.0.connect().await
    }

    async fn write(&self, data: &str) -> claude_agent_rust_sdk::Result<()> {
        self.0.write(data).await
    }

    fn read_messages(&self) -> claude_agent_rust_sdk::MessageStream {
        Box::pin(self.0.read_messages().map(|item| {
            assert!(
                item.as_ref()
                    .map_or(true, |frame| frame["type"] != "explode"),
                "a bug in the reader"
            );
            item
        }))
    }

    async fn close(&self) -> claude_agent_rust_sdk::Result<()> {
        self.0.close().await
    }

    fn is_ready(&self) -> bool {
        self.0.is_ready()
    }

    async fn end_input(&self) -> claude_agent_rust_sdk::Result<()> {
        self.0.end_input().await
    }
}

#[tokio::test(start_paused = true)]
async fn a_panic_in_the_reader_fails_pending_requests_at_once_and_ends_the_stream_with_an_error() {
    let mock = cli_answering_only_initialize();
    let client = ClaudeSdkClient::with_transport(default_options(), PanickingOutput(mock.clone()));
    client.connect().await.unwrap();

    let explode = async {
        settle().await;
        mock.push_frame(json!({"type": "explode"}));
    };
    let started = tokio::time::Instant::now();
    let (interrupt, ()) = tokio::join!(client.interrupt(), explode);
    let error = interrupt.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::ConnectionClosed, "{error}");
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "no wait for the timeout"
    );

    let mut messages = client.receive_messages();
    let streamed = messages.next().await.unwrap().unwrap_err();
    assert_eq!(streamed.kind(), ErrorKind::ConnectionClosed);
    assert!(messages.next().await.is_none());
    let later = client.set_model(None).await.unwrap_err();
    assert_eq!(later.kind(), ErrorKind::ConnectionClosed);
}

#[tokio::test(start_paused = true)]
async fn unsupported_control_request_gets_an_error_and_the_session_continues() {
    let transport = cli();
    let client = connected(&transport, default_options()).await;
    transport.push_frame(json!({
        "type": "control_request",
        "request_id": "cli-1",
        "request": {"subtype": "teleport", "where": "anywhere"},
    }));
    transport.push_frame(json!({
        "type": "control_request",
        "request_id": "cli-2",
        "request": {},
    }));
    settle().await;

    assert_eq!(
        written(&transport, "control_response")[0],
        json!({
            "type": "control_response",
            "response": {
                "subtype": "error",
                "request_id": "cli-1",
                "error": "Unsupported control request subtype: teleport",
            },
        })
    );
    assert_eq!(
        response_to(&transport, "cli-2").unwrap()["error"],
        "Unsupported control request subtype: null"
    );
    client.interrupt().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn a_control_response_whose_response_is_not_an_object_is_ignored_and_the_session_goes_on() {
    let (warnings, _guard) = Warnings::install();
    let transport = cli();
    let client = connected(&transport, default_options()).await;
    transport.push_frame(json!({"type": "control_response", "response": "not an object"}));
    transport.push_frame(json!({"type": "control_response"}));
    settle().await;
    client.interrupt().await.unwrap();
    let logged = warnings.all();
    assert_eq!(
        logged
            .iter()
            .filter(|line| line.contains("control response without a request id"))
            .count(),
        2,
        "{logged:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn server_info_returns_an_initialize_answer_that_is_not_an_object_as_sent() {
    let transport = cli_answering(|frame| {
        if is_control_request(frame, "initialize") {
            vec![success(frame, json!("ok"))]
        } else {
            Vec::new()
        }
    });
    let client = connected(&transport, default_options()).await;
    assert_eq!(client.server_info().unwrap(), Some(json!("ok")));
}

#[tokio::test(start_paused = true)]
async fn a_control_request_without_request_id_is_answered_with_an_error_that_has_no_id() {
    let transport = cli();
    let client = connected(&transport, default_options()).await;
    let before = responses(&transport).len();
    transport.push_frame(json!({"type": "control_request", "request": {"subtype": "interrupt"}}));
    settle().await;

    let answers = responses(&transport);
    assert_eq!(answers.len(), before + 1, "{answers:?}");
    let answer = answers.last().unwrap().as_object().unwrap();
    assert_eq!(answer["subtype"], "error");
    assert!(!answer.contains_key("request_id"), "{answer:?}");

    client.interrupt().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn disconnect_fails_pending_requests_at_once() {
    let transport = cli_answering_only_initialize();
    let client = connected(&transport, default_options()).await;
    let started = tokio::time::Instant::now();
    let close = async {
        settle().await;
        client.disconnect().await.unwrap();
    };
    let (interrupt, ()) = tokio::join!(client.interrupt(), close);
    assert!(interrupt.is_err());
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[tokio::test(start_paused = true)]
async fn a_permission_request_without_input_names_the_field_before_the_missing_callback() {
    let transport = cli();
    let _client = connected(&transport, default_options()).await;
    transport.push_frame(json!({
        "type": "control_request",
        "request_id": "cli-perm",
        "request": {"subtype": "can_use_tool", "tool_name": "Bash"},
    }));
    settle().await;
    assert_eq!(
        response_to(&transport, "cli-perm").unwrap()["error"],
        "Missing required field in can_use_tool request: 'input'"
    );
}

#[tokio::test(start_paused = true)]
async fn cancel_request_aborts_the_handler_which_writes_no_response() {
    let started = Arc::new(AtomicBool::new(false));
    let dropped = Arc::new(AtomicBool::new(false));
    struct SetOnDrop(Arc<AtomicBool>);
    impl Drop for SetOnDrop {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }
    let blocking = {
        let (started, dropped) = (Arc::clone(&started), Arc::clone(&dropped));
        HookCallback::new(move |_input, _tool_use_id, _context| {
            let guard = SetOnDrop(Arc::clone(&dropped));
            started.store(true, Ordering::SeqCst);
            async move {
                let _guard = guard;
                std::future::pending::<()>().await;
                Ok(HookOutput::default())
            }
        })
    };
    let options = ClaudeAgentOptions::builder()
        .hook(
            "PreToolUse",
            HookMatcher::new().hook(blocking).hook(passive_hook()),
        )
        .build()
        .unwrap();
    let transport = cli();
    let client = connected(&transport, options).await;

    transport.push_frame(hook_request("hook-1", "hook_0"));
    settle().await;
    assert!(started.load(Ordering::SeqCst));
    assert!(!dropped.load(Ordering::SeqCst));

    transport.push_frame(json!({"type": "control_cancel_request", "request_id": "hook-1"}));
    transport.push_frame(json!({"type": "control_cancel_request", "request_id": "never-seen"}));
    transport.push_frame(json!({"type": "control_cancel_request"}));
    settle().await;
    assert!(dropped.load(Ordering::SeqCst));
    assert!(response_to(&transport, "hook-1").is_none());

    transport.push_frame(hook_request("hook-2", "hook_1"));
    settle().await;
    assert_eq!(
        response_to(&transport, "hook-2").unwrap()["subtype"],
        "success"
    );
    assert_eq!(responses(&transport).len(), 1);
    client.disconnect().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn two_control_requests_with_one_id_are_both_answered_as_upstream() {
    let release = Arc::new(tokio::sync::Notify::new());
    let slow = {
        let release = Arc::clone(&release);
        HookCallback::new(move |_input, _tool_use_id, _context| {
            let release = Arc::clone(&release);
            async move {
                release.notified().await;
                Ok(HookOutput::default())
            }
        })
    };
    let options = ClaudeAgentOptions::builder()
        .hook("PreToolUse", HookMatcher::new().hook(slow))
        .build()
        .unwrap();
    let transport = cli();
    let client = connected(&transport, options).await;

    transport.push_frame(hook_request("dup", "hook_0"));
    transport.push_frame(hook_request("dup", "hook_0"));
    settle().await;
    assert!(responses(&transport).is_empty());
    release.notify_waiters();
    settle().await;
    let answered = responses(&transport)
        .iter()
        .filter(|response| response["request_id"] == "dup")
        .count();
    assert_eq!(answered, 2, "{:?}", responses(&transport));
    client.disconnect().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn a_hook_is_answered_while_unread_messages_wait_for_the_application() {
    let transport = cli();
    let client = connected(&transport, options_with_hook()).await;
    for index in 0..150 {
        transport.push_frame(json!({"type": "system", "subtype": "status", "index": index}));
    }
    transport.push_frame(hook_request("hook-1", "hook_0"));
    settle().await;

    assert_eq!(transport.pending_frames(), 0);
    assert_eq!(
        response_to(&transport, "hook-1").unwrap()["subtype"],
        "success"
    );

    let mut messages = client.receive_messages();
    for index in 0..150 {
        let Message::System(system) = messages.next().await.unwrap().unwrap() else {
            panic!("expected a system message");
        };
        assert_eq!(system.data()["index"], index);
    }
}

#[tokio::test(start_paused = true)]
async fn interrupt_is_answered_while_unread_messages_wait_for_the_application() {
    let transport = cli();
    let client = connected(&transport, default_options()).await;
    for index in 0..150 {
        transport.push_frame(assistant(&format!("step {index}")));
    }
    settle().await;

    let started = tokio::time::Instant::now();
    client.interrupt().await.unwrap();
    assert!(started.elapsed() < Duration::from_secs(1));

    let mut messages = client.receive_messages();
    for index in 0..150 {
        let Message::Assistant(message) = messages.next().await.unwrap().unwrap() else {
            panic!("expected an assistant message");
        };
        assert_eq!(
            message.content[0].as_text(),
            Some(format!("step {index}").as_str())
        );
    }
}

#[tokio::test(start_paused = true)]
async fn a_permission_request_is_answered_behind_thirty_two_mebibytes_of_unread_messages() {
    let options = ClaudeAgentOptions::builder()
        .can_use_tool(async |_tool_name: String, _input: Value, _context| {
            Ok(PermissionResult::allow())
        })
        .build()
        .unwrap();
    let transport = cli();
    let client = connected(&transport, options).await;
    let large = "x".repeat(1024 * 1024);
    for index in 0..32 {
        transport.push_frame(json!({"type": "system", "subtype": "large", "index": index,
                                    "text": large}));
    }
    transport.push_frame(json!({
        "type": "control_request",
        "request_id": "perm-1",
        "request": {"subtype": "can_use_tool", "tool_name": "Bash", "input": {}},
    }));
    settle().await;

    assert_eq!(transport.pending_frames(), 0);
    assert_eq!(
        response_to(&transport, "perm-1").unwrap()["subtype"],
        "success"
    );
    let mut messages = client.receive_messages();
    for index in 0..32 {
        let Message::System(message) = messages.next().await.unwrap().unwrap() else {
            panic!("expected a system message");
        };
        assert_eq!(message.data()["index"], index);
    }
}

#[tokio::test(start_paused = true)]
async fn control_and_mirror_frames_never_reach_the_message_stream() {
    let transport = cli_answering(|frame| {
        if frame["type"] == "user" {
            vec![
                json!({
                    "type": "transcript_mirror",
                    "filePath": "/tmp/projects/p/s.jsonl",
                    "entries": [{"type": "user", "uuid": "u1"}],
                }),
                json!({"type": "control_response", "response": {"request_id": "unknown"}}),
                json!({"type": "control_cancel_request", "request_id": "unknown"}),
                json!({
                    "type": "control_request",
                    "request_id": "cli-1",
                    "request": {"subtype": "can_use_tool", "tool_name": "Bash", "input": {}},
                }),
                assistant("Hello!"),
                result("Hello!"),
            ]
        } else {
            Vec::new()
        }
    });
    let messages = drain(query_with_transport("Hello", default_options(), transport)).await;

    assert_eq!(messages.len(), 2);
    assert!(matches!(messages[0], Ok(Message::Assistant(_))));
    assert!(matches!(messages[1], Ok(Message::Result(_))));
}

#[tokio::test(start_paused = true)]
async fn initialize_is_sent_before_the_prompt_with_every_configured_field() {
    let options = ClaudeAgentOptions::builder()
        .agent(
            "reviewer",
            AgentDefinition::new("Reviews code", "You review code.")
                .tools(["Read", "Grep"])
                .max_turns(3),
        )
        .system_prompt(
            SystemPromptPreset::new()
                .exclude_dynamic_sections(true)
                .snapshot(false),
        )
        .skills(Skills::list(["pdf", "docx"]))
        .forward_subagent_text(true)
        .build()
        .unwrap();
    let transport = answering_prompts();
    let messages = drain(query_with_transport("Hello", options, transport.clone())).await;
    assert_eq!(result_texts(&messages), ["Hello!"]);

    let frames = transport.written_frames();
    assert_eq!(frames[0]["type"], "control_request");
    assert_eq!(frames[1]["type"], "user");
    assert_eq!(
        frames[0]["request"],
        json!({
            "subtype": "initialize",
            "hooks": null,
            "agents": {
                "reviewer": {
                    "description": "Reviews code",
                    "prompt": "You review code.",
                    "tools": ["Read", "Grep"],
                    "maxTurns": 3,
                },
            },
            "excludeDynamicSections": true,
            "systemPromptSnapshot": false,
            "skills": ["pdf", "docx"],
            "forwardSubagentText": true,
        })
    );
}

#[tokio::test(start_paused = true)]
async fn initialize_leaves_out_what_is_not_set() {
    let bare = cli();
    connected(&bare, default_options()).await;
    assert_eq!(
        initialize_request(&bare),
        json!({"subtype": "initialize", "hooks": null})
    );

    let every_skill = cli();
    let options = ClaudeAgentOptions::builder()
        .skills(Skills::All)
        .system_prompt("You are terse.")
        .hooks([(HookEvent::Stop, Vec::new())])
        .build()
        .unwrap();
    connected(&every_skill, options).await;
    assert_eq!(
        initialize_request(&every_skill),
        json!({"subtype": "initialize", "hooks": null})
    );

    let preset = cli();
    let options = ClaudeAgentOptions::builder()
        .system_prompt(SystemPromptPreset::new())
        .build()
        .unwrap();
    connected(&preset, options).await;
    assert_eq!(
        initialize_request(&preset),
        json!({"subtype": "initialize", "hooks": null}),
        "a preset without a snapshot sends no systemPromptSnapshot"
    );

    let custom = cli();
    let options = ClaudeAgentOptions::builder()
        .system_prompt(SystemPromptCustom::new("You are terse.").snapshot(true))
        .skills(Skills::list(Vec::<String>::new()))
        .build()
        .unwrap();
    connected(&custom, options).await;
    assert_eq!(
        initialize_request(&custom),
        json!({
            "subtype": "initialize",
            "hooks": null,
            "systemPromptSnapshot": true,
            "skills": [],
        })
    );
}

#[tokio::test(start_paused = true)]
async fn hooks_get_ids_from_one_counter_and_matchers_use_the_wire_shape() {
    let called = Recorder::<&'static str>::new();
    let named = |name: &'static str| {
        let called = called.clone();
        HookCallback::new(move |_input, _tool_use_id, _context| {
            called.push(name);
            async { Ok(HookOutput::default()) }
        })
    };
    let options = ClaudeAgentOptions::builder()
        .hook(
            "PreToolUse",
            HookMatcher::new()
                .matcher("Bash")
                .hook(named("first"))
                .hook(named("second"))
                .timeout(Duration::from_secs(30))
                .on_failure(HookFailureMode::Continue),
        )
        .hook("PreToolUse", HookMatcher::new().matcher("Write|Edit"))
        .hook(
            "PostToolUse",
            HookMatcher::new()
                .hook(named("third"))
                .timeout(Duration::from_millis(1500)),
        )
        .build()
        .unwrap();
    let transport = cli();
    let client = connected(&transport, options).await;

    assert_eq!(
        initialize_request(&transport)["hooks"],
        json!({
            "PreToolUse": [
                {
                    "matcher": "Bash",
                    "hookCallbackIds": ["hook_0", "hook_1"],
                    "timeout": 30,
                    "onFailure": "continue",
                },
                {"matcher": "Write|Edit", "hookCallbackIds": []},
            ],
            "PostToolUse": [
                {"matcher": null, "hookCallbackIds": ["hook_2"], "timeout": 1.5},
            ],
        })
    );

    for (request_id, callback_id) in [("h-3", "hook_2"), ("h-1", "hook_0"), ("h-2", "hook_1")] {
        transport.push_frame(hook_request(request_id, callback_id));
        settle().await;
    }
    assert_eq!(called.all(), ["third", "first", "second"]);
    client.disconnect().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn hook_callback_receives_the_typed_input_and_answers_with_wire_names() {
    let seen = Recorder::<(HookInput, Option<String>)>::new();
    let synchronous = {
        let seen = seen.clone();
        HookCallback::new(move |input, tool_use_id, _context| {
            seen.push((input, tool_use_id));
            async {
                Ok(SyncHookOutput::default()
                    .continue_(false)
                    .stop_reason("Policy forbids writes")
                    .suppress_output(true)
                    .into())
            }
        })
    };
    let deferred = HookCallback::new(async |_input, _tool_use_id, _context| {
        Ok(AsyncHookOutput::new().async_timeout(5000).into())
    });
    let options = ClaudeAgentOptions::builder()
        .hook(
            "PreToolUse",
            HookMatcher::new().hook(synchronous).hook(deferred),
        )
        .build()
        .unwrap();
    let transport = cli();
    let _client = connected(&transport, options).await;

    transport.push_frame(hook_request("hook-1", "hook_0"));
    let mut without_tool_use = hook_request("hook-2", "hook_1");
    without_tool_use["request"]
        .as_object_mut()
        .unwrap()
        .retain(|name, _| name.as_str() != "tool_use_id");
    transport.push_frame(without_tool_use);
    settle().await;

    let seen = seen.all();
    assert_eq!(seen.len(), 1);
    let (input, tool_use_id) = &seen[0];
    let HookInput::PreToolUse(input) = input else {
        panic!("expected a PreToolUse input, got {input:?}");
    };
    assert_eq!(input.tool_name, "Write");
    assert_eq!(input.tool_input, json!({"file_path": "a.txt"}));
    assert_eq!(input.base.cwd, "/work");
    assert_eq!(tool_use_id.as_deref(), Some("toolu_1"));

    assert_eq!(
        response_to(&transport, "hook-1").unwrap(),
        json!({
            "subtype": "success",
            "request_id": "hook-1",
            "response": {
                "continue": false,
                "stopReason": "Policy forbids writes",
                "suppressOutput": true,
            },
        })
    );
    assert_eq!(
        response_to(&transport, "hook-2").unwrap()["response"],
        json!({"async": true, "asyncTimeout": 5000})
    );
}

/// The raw text of the answer to `request_id`, as written to the CLI.
fn raw_answer(
    transport: &claude_agent_rust_sdk::testing::MockTransport,
    request_id: &str,
) -> String {
    let needle = format!("\"request_id\":\"{request_id}\"");
    transport
        .written()
        .into_iter()
        .find(|line| line.contains("\"control_response\"") && line.contains(&needle))
        .expect("no answer was written")
}

/// The offsets of `keys` in `text`, in the order given.
fn key_offsets(text: &str, keys: &[&str]) -> Vec<usize> {
    keys.iter()
        .map(|key| text.find(&format!("\"{key}\":")).expect(key))
        .collect()
}

/// The answer the CLI receives to a hook callback that returns `output`.
async fn answer_to_raw_hook(output: Vec<(&'static str, Value)>) -> (String, Value) {
    let output: IndexMap<String, Value> = output
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect();
    let raw = HookCallback::new(move |_input, _tool_use_id, _context| {
        let output = output.clone();
        async move { Ok(HookOutput::Raw(output)) }
    });
    let options = ClaudeAgentOptions::builder()
        .hook("PreToolUse", HookMatcher::new().hook(raw))
        .build()
        .unwrap();
    let transport = cli();
    let _client = connected(&transport, options).await;
    transport.push_frame(hook_request("hook-1", "hook_0"));
    settle().await;
    (
        raw_answer(&transport, "hook-1"),
        response_to(&transport, "hook-1").unwrap(),
    )
}

#[tokio::test(start_paused = true)]
async fn a_raw_hook_output_reaches_the_cli_with_its_keys_in_the_order_written() {
    let (text, answer) = answer_to_raw_hook(vec![
        ("decision", json!("block")),
        ("reason", json!("Writes are off")),
        ("systemMessage", json!("Blocked a write")),
        (
            "hookSpecificOutput",
            json!({"hookEventName": "PreToolUse", "permissionDecision": "deny"}),
        ),
    ])
    .await;
    let offsets = key_offsets(
        &text,
        &["decision", "reason", "systemMessage", "hookSpecificOutput"],
    );
    assert!(offsets.is_sorted(), "{text}");
    assert_eq!(answer["subtype"], "success");
    assert_eq!(answer["response"]["reason"], "Writes are off");
}

#[tokio::test(start_paused = true)]
async fn a_raw_hook_output_sends_continue_and_stop_reason_under_those_names_in_order() {
    let (text, answer) = answer_to_raw_hook(vec![
        ("stopReason", json!("Policy forbids writes")),
        ("continue", json!(false)),
    ])
    .await;
    let offsets = key_offsets(&text, &["stopReason", "continue"]);
    assert!(offsets.is_sorted(), "{text}");
    assert_eq!(
        answer["response"],
        json!({"stopReason": "Policy forbids writes", "continue": false})
    );
}

#[tokio::test(start_paused = true)]
async fn a_raw_hook_output_whose_hook_specific_output_is_a_string_is_sent_as_given() {
    let (_, answer) =
        answer_to_raw_hook(vec![("hookSpecificOutput", json!("not an object"))]).await;
    assert_eq!(
        answer["response"],
        json!({"hookSpecificOutput": "not an object"})
    );
}

#[tokio::test(start_paused = true)]
async fn a_typed_sync_hook_output_is_written_in_declaration_order() {
    let typed = HookCallback::new(async |_input, _tool_use_id, _context| {
        Ok(SyncHookOutput::default()
            .system_message("Blocked a write")
            .reason("Writes are off")
            .stop_reason("Policy forbids writes")
            .continue_(false)
            .into())
    });
    let options = ClaudeAgentOptions::builder()
        .hook("PreToolUse", HookMatcher::new().hook(typed))
        .build()
        .unwrap();
    let transport = cli();
    let _client = connected(&transport, options).await;
    transport.push_frame(hook_request("hook-1", "hook_0"));
    settle().await;
    let text = raw_answer(&transport, "hook-1");
    let offsets = key_offsets(
        &text,
        &["continue", "stopReason", "systemMessage", "reason"],
    );
    assert!(offsets.is_sorted(), "{text}");
}

#[tokio::test(start_paused = true)]
async fn failing_or_unknown_hook_gets_an_error_response_and_the_session_continues() {
    let failing = HookCallback::new(async |_input, _tool_use_id, _context| {
        Err("the policy service is down".into())
    });
    let panicking = HookCallback::new(
        async |_input,
               _tool_use_id,
               _context|
               -> Result<HookOutput, claude_agent_rust_sdk::BoxError> {
            panic!("hook exploded")
        },
    );
    let options = ClaudeAgentOptions::builder()
        .hook(
            "PreToolUse",
            HookMatcher::new()
                .hook(failing)
                .hook(passive_hook())
                .hook(panicking),
        )
        .build()
        .unwrap();
    let transport = cli();
    let client = connected(&transport, options).await;

    transport.push_frame(hook_request("hook-1", "hook_0"));
    transport.push_frame(hook_request("hook-2", "hook_99"));
    transport.push_frame(hook_request("hook-4", "hook_2"));
    settle().await;
    assert_eq!(
        response_to(&transport, "hook-1").unwrap(),
        json!({
            "subtype": "error",
            "request_id": "hook-1",
            "error": "the policy service is down",
        })
    );
    assert_eq!(
        response_to(&transport, "hook-2").unwrap(),
        json!({
            "subtype": "error",
            "request_id": "hook-2",
            "error": "No hook callback found for ID: hook_99",
        })
    );
    assert_eq!(
        response_to(&transport, "hook-4").unwrap()["subtype"],
        "error"
    );
    let mut numeric = hook_request("hook-5", "unused");
    numeric["request"]["callback_id"] = json!(7);
    transport.push_frame(numeric);
    settle().await;
    assert_eq!(
        response_to(&transport, "hook-5").unwrap()["error"],
        "No hook callback found for ID: 7",
        "the id is shown as upstream formats it"
    );

    transport.push_frame(hook_request("hook-3", "hook_1"));
    settle().await;
    assert_eq!(
        response_to(&transport, "hook-3").unwrap(),
        json!({"subtype": "success", "request_id": "hook-3", "response": {}})
    );
    client.interrupt().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn initialize_response_is_stored_and_returned_as_server_info() {
    let transport = cli_answering(|frame| {
        if is_control_request(frame, "initialize") {
            vec![success(
                frame,
                json!({"commands": [{"name": "compact"}], "output_style": "default"}),
            )]
        } else {
            Vec::new()
        }
    });
    let client = ClaudeSdkClient::with_transport(default_options(), transport.clone());
    assert!(
        client
            .server_info()
            .as_ref()
            .err()
            .is_some_and(Error::is_cli_connection)
    );
    client.connect().await.unwrap();
    assert_eq!(
        client.server_info().unwrap(),
        Some(json!({"commands": [{"name": "compact"}], "output_style": "default"}))
    );
}

fn blocking_options(mode: HookFailureMode) -> ClaudeAgentOptions {
    ClaudeAgentOptions::builder()
        .hook(
            "PreToolUse",
            HookMatcher::new().hook(passive_hook()).on_failure(mode),
        )
        .build()
        .unwrap()
}

fn initialize_answering(response: Value) -> claude_agent_rust_sdk::testing::MockTransport {
    cli_answering(move |frame| {
        if is_control_request(frame, "initialize") {
            vec![success(frame, response.clone())]
        } else {
            Vec::new()
        }
    })
}

#[tokio::test(start_paused = true)]
async fn block_on_failure_is_refused_when_the_cli_cannot_honor_it() {
    for mode in [HookFailureMode::Block, HookFailureMode::from("halt")] {
        let transport = initialize_answering(json!({}));
        let client = ClaudeSdkClient::with_transport(blocking_options(mode), transport.clone());
        let error = client.connect().await.unwrap_err();
        assert!(
            error.is_cli_connection()
                && error
                    .to_string()
                    .contains("does not honor on_failure on hook matchers")
        );
        assert!(transport.is_closed());
        assert!(
            client
                .server_info()
                .as_ref()
                .err()
                .is_some_and(Error::is_cli_connection)
        );
    }

    let transport =
        initialize_answering(json!({"hook_on_failure_supported": true, "hooks_applied": false}));
    let client = ClaudeSdkClient::with_transport(
        blocking_options(HookFailureMode::Block),
        transport.clone(),
    );
    let error = client.connect().await.unwrap_err();
    assert!(error.is_cli_connection() && error.to_string().contains("did not register your hooks"));
    assert!(transport.is_closed());

    let stream = query_with_transport(
        "Hello",
        blocking_options(HookFailureMode::Block),
        initialize_answering(json!({})),
    );
    let items = drain(stream).await;
    assert_eq!(items.len(), 1);
    assert!(
        items[0]
            .as_ref()
            .err()
            .is_some_and(Error::is_cli_connection)
    );
}

#[tokio::test(start_paused = true)]
async fn block_on_failure_is_accepted_when_the_cli_honors_it() {
    let transport = initialize_answering(json!({"hook_on_failure_supported": true}));
    let client = ClaudeSdkClient::with_transport(
        blocking_options(HookFailureMode::Block),
        transport.clone(),
    );
    client.connect().await.unwrap();
    assert_eq!(
        initialize_request(&transport)["hooks"]["PreToolUse"][0]["onFailure"],
        "block"
    );

    let lenient = initialize_answering(json!({}));
    let client =
        ClaudeSdkClient::with_transport(blocking_options(HookFailureMode::Continue), lenient);
    client.connect().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn hook_on_failure_supported_is_read_as_python_truthiness() {
    for (value, honored) in [
        (json!(1), true),
        (json!("yes"), true),
        (json!({"v": 1}), true),
        (json!(0), false),
        (json!(""), false),
        (json!([]), false),
        (json!(false), false),
        (Value::Null, false),
    ] {
        let transport = initialize_answering(json!({"hook_on_failure_supported": value}));
        let client =
            ClaudeSdkClient::with_transport(blocking_options(HookFailureMode::Block), transport);
        assert_eq!(client.connect().await.is_ok(), honored, "{value}");
    }
}

fn permission_request(request_id: &str) -> Value {
    json!({
        "type": "control_request",
        "request_id": request_id,
        "request": {
            "subtype": "can_use_tool",
            "tool_name": "Bash",
            "input": {"command": "rm -rf build"},
            "permission_suggestions": [
                {
                    "type": "addRules",
                    "rules": [{"toolName": "Bash", "ruleContent": "rm:*"}],
                    "behavior": "allow",
                    "destination": "session",
                },
            ],
            "tool_use_id": "toolu_7",
            "agent_id": "agent-3",
            "blocked_path": "/work/build",
            "decision_reason": "Path is outside allowed directories",
            "title": "Claude wants to delete build",
            "display_name": "Delete build",
            "description": "Removes the build directory",
        },
    })
}

#[tokio::test(start_paused = true)]
async fn permission_callback_receives_the_tool_the_input_and_the_full_context() {
    let seen = Recorder::<(String, Value, ToolPermissionContext)>::new();
    let options = {
        let seen = seen.clone();
        ClaudeAgentOptions::builder()
            .can_use_tool(move |tool_name, input, context| {
                seen.push((tool_name, input, context));
                async { Ok(PermissionResult::allow()) }
            })
            .build()
            .unwrap()
    };
    let transport = cli();
    let _client = connected(&transport, options).await;

    transport.push_frame(permission_request("perm-1"));
    let mut bare = permission_request("perm-2");
    bare["request"] =
        json!({"subtype": "can_use_tool", "tool_name": "Read", "input": {"file_path": "a"}});
    transport.push_frame(bare);
    settle().await;

    let seen = seen.all();
    assert_eq!(seen.len(), 2);
    let (tool_name, input, context) = &seen[0];
    assert_eq!(tool_name, "Bash");
    assert_eq!(input, &json!({"command": "rm -rf build"}));
    assert_eq!(
        context.suggestions,
        [PermissionUpdate::new(PermissionUpdateKind::AddRules)
            .rules([PermissionRuleValue::new("Bash", Some("rm:*".to_owned()))])
            .behavior("allow")
            .destination(PermissionUpdateDestination::Session)]
    );
    assert_eq!(context.tool_use_id.as_deref(), Some("toolu_7"));
    assert_eq!(context.agent_id.as_deref(), Some("agent-3"));
    assert_eq!(context.blocked_path.as_deref(), Some("/work/build"));
    assert_eq!(
        context.decision_reason.as_deref(),
        Some("Path is outside allowed directories")
    );
    assert_eq!(
        context.title.as_deref(),
        Some("Claude wants to delete build")
    );
    assert_eq!(context.display_name.as_deref(), Some("Delete build"));
    assert_eq!(
        context.description.as_deref(),
        Some("Removes the build directory")
    );
    assert!(context.extra.is_empty(), "{:?}", context.extra);
    assert_eq!(seen[1].2, ToolPermissionContext::default());

    assert_eq!(
        response_to(&transport, "perm-1").unwrap(),
        json!({
            "subtype": "success",
            "request_id": "perm-1",
            "response": {"behavior": "allow", "updatedInput": {"command": "rm -rf build"}},
        })
    );
    assert_eq!(
        response_to(&transport, "perm-2").unwrap()["response"],
        json!({"behavior": "allow", "updatedInput": {"file_path": "a"}})
    );
}

#[tokio::test(start_paused = true)]
async fn permission_callback_reads_the_keys_the_context_does_not_type_in_extra() {
    let seen = Recorder::<ToolPermissionContext>::new();
    let options = {
        let seen = seen.clone();
        ClaudeAgentOptions::builder()
            .can_use_tool(move |_tool_name, _input, context| {
                seen.push(context);
                async { Ok(PermissionResult::allow()) }
            })
            .build()
            .unwrap()
    };
    let transport = cli();
    let _client = connected(&transport, options).await;

    let mut newer = permission_request("perm-1");
    let request = newer["request"].as_object_mut().unwrap();
    for (key, value) in [
        ("protected_file", json!(true)),
        ("hook_asked", json!(true)),
        ("decision_reason_type", json!("rule")),
        ("hook_ask_reason", json!("a hook asked")),
        ("ask_rule_source", json!({"source": "projectSettings"})),
    ] {
        request.insert(key.to_owned(), value);
    }
    transport.push_frame(newer);

    let mut mistyped = permission_request("perm-2");
    let request = mistyped["request"].as_object_mut().unwrap();
    request.insert("title".to_owned(), json!(5));
    request.insert("agent_id".to_owned(), Value::Null);
    request.insert(
        "permission_suggestions".to_owned(),
        json!({"not": "a list"}),
    );
    transport.push_frame(mistyped);
    settle().await;

    let seen = seen.all();
    assert_eq!(seen.len(), 2);
    let newer = &seen[0];
    assert_eq!(
        Value::Object(newer.extra.clone()),
        json!({
            "protected_file": true,
            "hook_asked": true,
            "decision_reason_type": "rule",
            "hook_ask_reason": "a hook asked",
            "ask_rule_source": {"source": "projectSettings"},
        })
    );
    assert_eq!(newer.title.as_deref(), Some("Claude wants to delete build"));
    assert_eq!(newer.tool_use_id.as_deref(), Some("toolu_7"));
    assert_eq!(newer.suggestions.len(), 1);

    let mistyped = &seen[1];
    assert_eq!(mistyped.title, None);
    assert_eq!(mistyped.agent_id, None);
    assert!(mistyped.suggestions.is_empty());
    assert_eq!(
        Value::Object(mistyped.extra.clone()),
        json!({"title": 5, "permission_suggestions": {"not": "a list"}})
    );
    assert_eq!(
        response_to(&transport, "perm-2").unwrap()["response"]["behavior"],
        "allow"
    );
}

#[tokio::test(start_paused = true)]
async fn permission_results_use_the_wire_shapes() {
    let options = ClaudeAgentOptions::builder()
        .can_use_tool(async |tool_name: String, input: Value, _context| {
            Ok(match tool_name.as_str() {
                "Write" => PermissionResult::allow_with_input(
                    json!({"file_path": "safe.txt", "was": input}),
                )
                .updated_permissions([PermissionUpdate::new(
                    PermissionUpdateKind::SetMode,
                )
                .mode("acceptEdits")
                .destination(PermissionUpdateDestination::Session)]),
                "Bash" => PermissionResult::deny("Shell access is off"),
                _ => PermissionResult::deny_and_interrupt("Stop everything"),
            })
        })
        .build()
        .unwrap();
    let transport = cli();
    let _client = connected(&transport, options).await;

    for (request_id, tool_name) in [("p-1", "Write"), ("p-2", "Bash"), ("p-3", "WebFetch")] {
        transport.push_frame(json!({
            "type": "control_request",
            "request_id": request_id,
            "request": {"subtype": "can_use_tool", "tool_name": tool_name, "input": {"a": 1}},
        }));
    }
    settle().await;

    assert_eq!(
        response_to(&transport, "p-1").unwrap()["response"],
        json!({
            "behavior": "allow",
            "updatedInput": {"file_path": "safe.txt", "was": {"a": 1}},
            "updatedPermissions": [
                {"type": "setMode", "mode": "acceptEdits", "destination": "session"},
            ],
        })
    );
    assert_eq!(
        response_to(&transport, "p-2").unwrap()["response"],
        json!({"behavior": "deny", "message": "Shell access is off"})
    );
    assert_eq!(
        response_to(&transport, "p-3").unwrap()["response"],
        json!({"behavior": "deny", "message": "Stop everything", "interrupt": true})
    );
}

#[tokio::test(start_paused = true)]
async fn a_blank_deny_message_is_sent_as_the_cli_sentence() {
    let options = ClaudeAgentOptions::builder()
        .can_use_tool(async |_tool_name: String, input: Value, _context| {
            let message = input["message"].as_str().unwrap_or_default().to_owned();
            Ok(if input["interrupt"] == json!(true) {
                PermissionResult::deny_and_interrupt(message)
            } else {
                PermissionResult::deny(message)
            })
        })
        .build()
        .unwrap();
    let transport = cli();
    let _client = connected(&transport, options).await;

    let sentence = "Permission to use Bash has been denied.";
    let cases = [
        (
            "d-1",
            "",
            false,
            json!({"behavior": "deny", "message": sentence}),
        ),
        (
            "d-2",
            " \n\t",
            false,
            json!({"behavior": "deny", "message": sentence}),
        ),
        (
            "d-3",
            "\u{1c}\u{1d}\u{1e}\u{1f}",
            false,
            json!({"behavior": "deny", "message": sentence}),
        ),
        (
            "d-4",
            "\u{a0}",
            false,
            json!({"behavior": "deny", "message": sentence}),
        ),
        (
            "d-5",
            " not allowed ",
            false,
            json!({"behavior": "deny", "message": " not allowed "}),
        ),
        (
            "d-6",
            "",
            true,
            json!({"behavior": "deny", "message": sentence, "interrupt": true}),
        ),
    ];
    for (request_id, message, interrupt, _) in &cases {
        transport.push_frame(json!({
            "type": "control_request",
            "request_id": request_id,
            "request": {
                "subtype": "can_use_tool",
                "tool_name": "Bash",
                "input": {"message": message, "interrupt": interrupt},
            },
        }));
    }
    settle().await;

    for (request_id, _, _, expected) in cases {
        assert_eq!(
            response_to(&transport, request_id).unwrap()["response"],
            expected,
            "{request_id}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn permission_callback_echoes_whole_tool_suggestions() {
    let options = ClaudeAgentOptions::builder()
        .can_use_tool(async |_tool_name, _input, context: ToolPermissionContext| {
            Ok(PermissionResult::allow().updated_permissions(context.suggestions))
        })
        .build()
        .unwrap();
    let transport = cli();
    let _client = connected(&transport, options).await;

    let suggestions = json!([
        {
            "type": "addRules",
            "destination": "localSettings",
            "behavior": "allow",
            "rules": [{"toolName": "WebSearch"}],
        },
        {
            "type": "addRules",
            "destination": "session",
            "behavior": "allow",
            "rules": [{"toolName": "Bash", "ruleContent": "git status"}],
        },
        {"type": "setMode", "mode": "acceptEdits", "destination": "session"},
    ]);
    transport.push_frame(json!({
        "type": "control_request",
        "request_id": "test-whole-tool",
        "request": {
            "subtype": "can_use_tool",
            "tool_name": "WebSearch",
            "input": {"query": "weather"},
            "permission_suggestions": suggestions,
        },
    }));
    settle().await;

    let response = response_to(&transport, "test-whole-tool").unwrap();
    assert_eq!(response["subtype"], "success");
    assert_eq!(response["response"]["updatedPermissions"], suggestions);
}

#[tokio::test(start_paused = true)]
async fn permission_callback_sends_no_updates_if_one_is_malformed() {
    let (warnings, _guard) = Warnings::install();
    let options = ClaudeAgentOptions::builder()
        .can_use_tool(async |_tool_name, _input, _context| {
            Ok(PermissionResult::allow().updated_permissions([
                PermissionUpdate::new(PermissionUpdateKind::AddRules)
                    .rules([PermissionRuleValue::new("Read", None)])
                    .behavior("allow")
                    .destination(PermissionUpdateDestination::Session),
                PermissionUpdate::new(PermissionUpdateKind::AddRules)
                    .rules([PermissionRuleValue::new("Bash", Some("ls".to_owned()))]),
                PermissionUpdate::new(PermissionUpdateKind::SetMode).mode("acceptEdits"),
            ]))
        })
        .build()
        .unwrap();
    let transport = cli();
    let _client = connected(&transport, options).await;

    transport.push_frame(json!({
        "type": "control_request",
        "request_id": "test-malformed-update",
        "request": {
            "subtype": "can_use_tool",
            "tool_name": "Read",
            "input": {"file_path": "/tmp/x"},
            "permission_suggestions": [],
        },
    }));
    settle().await;

    let response = response_to(&transport, "test-malformed-update").unwrap();
    assert_eq!(response["subtype"], "success");
    assert_eq!(response["response"]["behavior"], "allow");
    assert!(response["response"].get("updatedPermissions").is_none());
    let warnings = warnings.all().join("\n");
    assert!(
        warnings.contains("updated_permissions[1] cannot be sent"),
        "{warnings}"
    );
    assert!(warnings.contains("has no behavior"), "{warnings}");
}

#[tokio::test(start_paused = true)]
async fn permission_request_without_a_callback_gets_the_upstream_error() {
    let transport = cli();
    let client = connected(&transport, options_with_hook()).await;
    transport.push_frame(permission_request("perm-1"));
    settle().await;

    assert_eq!(
        response_to(&transport, "perm-1").unwrap(),
        json!({
            "subtype": "error",
            "request_id": "perm-1",
            "error": "canUseTool callback is not provided",
        })
    );
    client.interrupt().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn failing_permission_callback_or_malformed_request_gets_an_error_response() {
    let options = ClaudeAgentOptions::builder()
        .can_use_tool(async |_tool_name, _input, _context| Err("the approver is offline".into()))
        .build()
        .unwrap();
    let transport = cli();
    let client = connected(&transport, options).await;

    transport.push_frame(permission_request("perm-1"));
    transport.push_frame(json!({
        "type": "control_request",
        "request_id": "perm-2",
        "request": {"subtype": "can_use_tool", "input": {}},
    }));
    let mut bad_suggestion = permission_request("perm-3");
    bad_suggestion["request"]["permission_suggestions"] = json!([{"rules": []}]);
    transport.push_frame(bad_suggestion);
    settle().await;

    assert_eq!(
        response_to(&transport, "perm-1").unwrap(),
        json!({
            "subtype": "error",
            "request_id": "perm-1",
            "error": "the approver is offline",
        })
    );
    assert_eq!(
        response_to(&transport, "perm-2").unwrap()["error"],
        "Missing required field in can_use_tool request: 'tool_name'"
    );
    assert_eq!(
        response_to(&transport, "perm-3").unwrap()["subtype"],
        "error"
    );
    client.interrupt().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn sixty_four_concurrent_sessions_keep_their_control_channels_apart() {
    let sessions = (0..64).map(|index| async move {
        let options = ClaudeAgentOptions::builder()
            .hook(
                "PreToolUse",
                HookMatcher::new().hook(HookCallback::new(
                    move |_input, _tool_use_id, _context| async move {
                        Ok(SyncHookOutput::default()
                            .system_message(format!("session {index}"))
                            .into())
                    },
                )),
            )
            .build()
            .unwrap();
        let transport = cli_answering(move |frame| {
            if frame["type"] == "user" {
                vec![hook_request("hook-1", "hook_0")]
            } else if frame["type"] == "control_response" {
                let text = frame["response"]["response"]["systemMessage"]
                    .as_str()
                    .unwrap();
                vec![assistant(text), result(text)]
            } else {
                Vec::new()
            }
        });
        let prompt = format!("prompt {index}");
        let messages = drain(query_with_transport(
            prompt.as_str(),
            options,
            transport.clone(),
        ))
        .await;
        assert_eq!(result_texts(&messages), [format!("session {index}")]);
        assert_eq!(
            written(&transport, "user")[0]["message"]["content"],
            json!(prompt)
        );
    });
    futures_util::future::join_all(sessions).await;
}

#[tokio::test(start_paused = true)]
async fn hooks_under_notification_subagent_start_and_permission_request_are_registered() {
    let events = ["Notification", "SubagentStart", "PermissionRequest"];
    let mut builder = ClaudeAgentOptions::builder();
    for event in events {
        builder = builder.hook(event, HookMatcher::new().hook(passive_hook()));
    }
    let options = builder.build().unwrap();
    let registered: Vec<String> = options
        .hooks
        .as_ref()
        .unwrap()
        .keys()
        .map(|event| event.as_str().to_owned())
        .collect();
    assert_eq!(registered, events);

    let transport = cli();
    let client = connected(&transport, options).await;
    let hooks = initialize_request(&transport)["hooks"].clone();
    let sent: Vec<&str> = hooks
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(sent.len(), 3, "{hooks}");
    for event in events {
        assert!(sent.contains(&event), "{event}: {hooks}");
        assert_eq!(
            hooks[event][0]["hookCallbackIds"].as_array().unwrap().len(),
            1
        );
    }
    client.disconnect().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn pre_skill_shell_command_hook_is_registered_and_answers_with_its_output() {
    let seen = Recorder::<HookInput>::new();
    let guard = {
        let seen = seen.clone();
        HookCallback::new(move |input: HookInput, _tool_use_id, _context| {
            seen.push(input);
            async {
                Ok(SyncHookOutput::default()
                    .hook_specific_output(
                        PreSkillShellCommandHookSpecificOutput::default()
                            .permission_decision(HookPermissionDecision::Deny)
                            .permission_decision_reason("no deploys on Friday"),
                    )
                    .into())
            }
        })
    };
    let options = ClaudeAgentOptions::builder()
        .hook(
            HookEvent::PreSkillShellCommand,
            HookMatcher::new().matcher("Bash").hook(guard),
        )
        .build()
        .unwrap();
    let transport = cli();
    let client = connected(&transport, options).await;

    let hooks = initialize_request(&transport)["hooks"].clone();
    assert_eq!(
        hooks,
        json!({"PreSkillShellCommand": [{"matcher": "Bash", "hookCallbackIds": ["hook_0"]}]})
    );

    let wire_input = json!({
        "hook_event_name": "PreSkillShellCommand",
        "session_id": "test",
        "transcript_path": "/tmp/transcript.jsonl",
        "cwd": "/work",
        "tool_name": "Bash",
        "tool_input": {"command": "./deploy.sh prod"},
        "tool_use_id": "skill-shell-1",
        "command_name": "deploy",
        "command_source": "projectSettings",
        "invoked_by": "user",
    });
    transport.push_frame(json!({
        "type": "control_request",
        "request_id": "skill-1",
        "request": {
            "subtype": "hook_callback",
            "callback_id": "hook_0",
            "input": wire_input,
            "tool_use_id": "skill-shell-1",
        },
    }));
    settle().await;

    let seen = seen.all();
    assert_eq!(seen.len(), 1);
    let HookInput::PreSkillShellCommand(input) = &seen[0] else {
        panic!("expected a PreSkillShellCommand input, got {:?}", seen[0]);
    };
    assert_eq!(input.tool_name, "Bash");
    assert_eq!(input.tool_input["command"], "./deploy.sh prod");
    assert_eq!(input.tool_use_id, "skill-shell-1");
    assert_eq!(input.command_name, "deploy");
    assert_eq!(input.command_source.as_deref(), Some("projectSettings"));
    assert_eq!(input.invoked_by, SkillInvoker::User);
    assert_eq!(seen[0].to_wire(), wire_input);

    assert_eq!(
        response_to(&transport, "skill-1").unwrap(),
        json!({
            "subtype": "success",
            "request_id": "skill-1",
            "response": {
                "hookSpecificOutput": {
                    "hookEventName": "PreSkillShellCommand",
                    "permissionDecision": "deny",
                    "permissionDecisionReason": "no deploys on Friday",
                },
            },
        })
    );
    client.disconnect().await.unwrap();
}

/// A transport whose writes never complete once `stalled` is set, as a CLI
/// that stopped reading its stdin leaves a full pipe.
struct StallingTransport {
    inner: claude_agent_rust_sdk::testing::MockTransport,
    stalled: Arc<AtomicBool>,
}

impl claude_agent_rust_sdk::Transport for StallingTransport {
    async fn connect(&self) -> claude_agent_rust_sdk::Result<()> {
        self.inner.connect().await
    }

    async fn write(&self, data: &str) -> claude_agent_rust_sdk::Result<()> {
        if self.stalled.load(Ordering::SeqCst) {
            std::future::pending::<()>().await;
        }
        self.inner.write(data).await
    }

    fn read_messages(&self) -> claude_agent_rust_sdk::MessageStream {
        self.inner.read_messages()
    }

    async fn close(&self) -> claude_agent_rust_sdk::Result<()> {
        self.inner.close().await
    }

    fn is_ready(&self) -> bool {
        self.inner.is_ready()
    }

    async fn end_input(&self) -> claude_agent_rust_sdk::Result<()> {
        self.inner.end_input().await
    }
}

#[tokio::test(start_paused = true)]
async fn a_control_request_whose_write_never_completes_times_out() {
    let stalled = Arc::new(AtomicBool::new(false));
    let transport = StallingTransport {
        inner: cli(),
        stalled: Arc::clone(&stalled),
    };
    let client = ClaudeSdkClient::with_transport(default_options(), transport);
    client.connect().await.unwrap();
    stalled.store(true, Ordering::SeqCst);

    let outcome = tokio::time::timeout(Duration::from_secs(3600), client.interrupt())
        .await
        .expect("interrupt waited past its control timeout");

    assert_eq!(outcome.unwrap_err().kind(), ErrorKind::ControlTimeout);
}

#[tokio::test(start_paused = true)]
async fn a_control_call_whose_future_is_dropped_leaves_the_session_usable_and_its_late_answer_ignored()
 {
    let transport = cli_answering(|frame| {
        if is_control_request(frame, "set_model") {
            vec![json!({"type": "ignored"})]
        } else {
            Vec::new()
        }
    });
    let client = connected(&transport, default_options()).await;
    let abandoned = tokio::time::timeout(Duration::from_secs(1), client.set_model(Some("x"))).await;
    assert!(abandoned.is_err(), "the call was still waiting");
    let request = requests(&transport, "set_model").pop().unwrap();
    transport.push_frame(success(&request, json!({"late": true})));
    settle().await;

    client.interrupt().await.unwrap();
    assert_eq!(requests(&transport, "interrupt").len(), 1);
    transport.push_frame(success(&request, json!({"late": "again"})));
    settle().await;
    client.interrupt().await.unwrap();
}

/// Upstream reads `request["request_id"]` whatever its type and echoes it:
/// a number is answered with the same number, and `5` and `"5"` are two
/// requests.
#[tokio::test(start_paused = true)]
async fn a_request_id_that_is_not_a_string_is_answered_with_the_same_value() {
    let transport = cli();
    let _client = connected(&transport, default_options()).await;
    transport.push_frame(json!({
        "type": "control_request",
        "request_id": 5,
        "request": {"subtype": "teleport"},
    }));
    transport.push_frame(json!({
        "type": "control_request",
        "request_id": "5",
        "request": {"subtype": "teleport"},
    }));
    settle().await;
    let ids: Vec<Value> = written(&transport, "control_response")
        .into_iter()
        .map(|frame| frame["response"]["request_id"].clone())
        .collect();
    assert!(ids.contains(&json!(5)), "{ids:?}");
    assert!(ids.contains(&json!("5")), "{ids:?}");
}

/// Upstream's close cancels every task it spawned, so two handlers that
/// share a request id both stop; the second must not hide the first.
#[tokio::test(start_paused = true)]
async fn closing_stops_both_handlers_of_a_reused_request_id() {
    let dropped = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    struct CountOnDrop(Arc<std::sync::atomic::AtomicUsize>);
    impl Drop for CountOnDrop {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }
    let blocking = {
        let dropped = Arc::clone(&dropped);
        HookCallback::new(move |_input, _tool_use_id, _context| {
            let guard = CountOnDrop(Arc::clone(&dropped));
            async move {
                let _guard = guard;
                std::future::pending::<()>().await;
                Ok(HookOutput::default())
            }
        })
    };
    let options = ClaudeAgentOptions::builder()
        .hook("PreToolUse", HookMatcher::new().hook(blocking))
        .build()
        .unwrap();
    let transport = cli();
    let client = connected(&transport, options).await;
    transport.push_frame(hook_request("same", "hook_0"));
    transport.push_frame(hook_request("same", "hook_0"));
    settle().await;
    assert_eq!(dropped.load(Ordering::SeqCst), 0);

    client.disconnect().await.unwrap();
    for _ in 0..5 {
        settle().await;
    }
    assert_eq!(dropped.load(Ordering::SeqCst), 2);
}

/// Upstream answers an exception of a callback with `str(e)`; a panic is
/// answered with its message.
#[tokio::test(start_paused = true)]
async fn a_callback_that_panics_is_answered_with_the_message_of_the_panic() {
    let options = ClaudeAgentOptions::builder()
        .can_use_tool(|_tool_name, _input, _context| async {
            panic!("the policy file is missing");
        })
        .build()
        .unwrap();
    let transport = cli();
    let _client = connected(&transport, options).await;
    transport.push_frame(json!({
        "type": "control_request",
        "request_id": "perm-panic",
        "request": {"subtype": "can_use_tool", "tool_name": "Bash", "input": {}},
    }));
    settle().await;
    assert_eq!(
        response_to(&transport, "perm-panic").unwrap()["error"],
        "the policy file is missing"
    );
}
