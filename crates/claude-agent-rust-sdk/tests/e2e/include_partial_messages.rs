//! Partial message streaming.

use claude_agent_rust_sdk::{ContentBlock, Message, ThinkingConfig, ThinkingDisplay};
use serde_json::Value;

use crate::suite;

/// A model that thinks on [`THINKING_PROMPT`] under adaptive thinking, as
/// upstream's `origin/qing/swap-retiring-sonnet-4-5` branch pins it; the
/// other tests run on the suite's pinned model.
const THINKING_MODEL: &str = "claude-sonnet-5";

/// A prompt that needs working out, so adaptive thinking does not skip it.
const THINKING_PROMPT: &str =
    "Without using any tools, work out step by step what 4827 * 3916 equals";

fn stream_events(messages: &[Message]) -> Vec<&Value> {
    messages
        .iter()
        .filter_map(|message| match message {
            Message::StreamEvent(event) => Some(&event.event),
            _ => None,
        })
        .collect()
}

#[tokio::test]
#[ignore = "runs the real CLI; run with `cargo xtask e2e`"]
async fn partial_messages_arrive_as_stream_events() {
    let options = suite::options()
        .include_partial_messages(true)
        .max_turns(2)
        .build()
        .unwrap();

    let client = suite::connect(options).await;
    let messages = suite::turn(&client, "Think of three jokes, then tell one").await;
    client.disconnect().await.unwrap();

    let leading_system: Vec<&str> = messages
        .iter()
        .map_while(|message| match message {
            Message::System(system) => Some(system.subtype()),
            _ => None,
        })
        .collect();
    assert!(leading_system.contains(&"init"), "{leading_system:?}");

    let event_types: Vec<&str> = stream_events(&messages)
        .iter()
        .filter_map(|event| event["type"].as_str())
        .collect();
    for expected in [
        "message_start",
        "content_block_start",
        "content_block_delta",
        "content_block_stop",
        "message_stop",
    ] {
        assert!(
            event_types.contains(&expected),
            "no {expected} stream event"
        );
    }

    let blocks: Vec<&ContentBlock> = messages
        .iter()
        .filter_map(|message| match message {
            Message::Assistant(assistant) => Some(assistant.content.iter()),
            _ => None,
        })
        .flatten()
        .collect();
    assert!(
        blocks
            .iter()
            .any(|block| matches!(block, ContentBlock::Text(_))),
        "no text block in the assistant messages"
    );
    match messages.last() {
        Some(Message::Result(result)) => assert_eq!(result.subtype, "success"),
        other => panic!("the response should end with a result, got {other:?}"),
    }
}

#[tokio::test]
#[ignore = "runs the real CLI; run with `cargo xtask e2e`"]
async fn thinking_is_streamed_through_deltas() {
    let thinking_config = ThinkingConfig::adaptive().display(ThinkingDisplay::Summarized);
    let options = suite::options()
        .include_partial_messages(true)
        .model(THINKING_MODEL)
        .max_turns(2)
        .thinking(thinking_config.clone())
        .build()
        .unwrap();

    let client = suite::connect(options).await;
    let messages = suite::turn(&client, THINKING_PROMPT).await;
    client.disconnect().await.unwrap();

    let deltas: Vec<&Value> = stream_events(&messages)
        .into_iter()
        .filter(|event| event["type"] == "content_block_delta")
        .filter(|event| event["delta"]["type"] == "thinking_delta")
        .collect();
    assert!(
        !deltas.is_empty(),
        "no thinking delta from {THINKING_MODEL} with {thinking_config:?}"
    );
    let thinking: String = deltas
        .iter()
        .filter_map(|event| event["delta"]["thinking"].as_str())
        .collect();
    assert!(
        thinking.len() > 10,
        "thinking content too short from {THINKING_MODEL} with {thinking_config:?}: {thinking:?}"
    );
}

#[tokio::test]
#[ignore = "runs the real CLI; run with `cargo xtask e2e`"]
async fn partial_messages_are_off_by_default() {
    let options = suite::options().max_turns(2).build().unwrap();

    let client = suite::connect(options).await;
    let messages = suite::turn(&client, "Say hello").await;
    client.disconnect().await.unwrap();

    assert_eq!(stream_events(&messages).len(), 0);
    assert!(
        messages
            .iter()
            .any(|message| matches!(message, Message::System(_)))
    );
    assert!(
        messages
            .iter()
            .any(|message| matches!(message, Message::Assistant(_)))
    );
    suite::result(&messages);
}
