//! A `CLAUDE_CODE_STREAM_CLOSE_TIMEOUT` that is not an integer fails the
//! connect, as upstream's `int()` raises. The variable is read from the
//! process environment, so this file holds one test: a test binary of its
//! own keeps the value away from the other tests.
#![cfg(feature = "testing")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use claude_agent_rust_sdk::{
    ClaudeAgentOptions, ClaudeSdkClient, ErrorKind, Message, query_with_transport,
};
use futures_util::StreamExt;

use common::mock::{cli, written};

const STREAM_CLOSE_TIMEOUT_VARIABLE: &str = "CLAUDE_CODE_STREAM_CLOSE_TIMEOUT";

#[test]
fn a_stream_close_timeout_that_is_not_an_integer_fails_the_connect_and_the_query() {
    unsafe {
        std::env::set_var(STREAM_CLOSE_TIMEOUT_VARIABLE, "abc");
    }
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .unwrap()
        .block_on(async {
            let transport = cli();
            let client =
                ClaudeSdkClient::with_transport(ClaudeAgentOptions::default(), transport.clone());
            let error = client.connect_with_prompt("Hello").await.unwrap_err();
            assert_eq!(error.kind(), ErrorKind::Config);
            assert!(
                error
                    .to_string()
                    .contains("CLAUDE_CODE_STREAM_CLOSE_TIMEOUT=\"abc\""),
                "{error}"
            );
            assert!(written(&transport, "user").is_empty());
            assert_eq!(transport.connect_count(), 0);

            let transport = cli();
            let mut messages =
                query_with_transport("Hello", ClaudeAgentOptions::default(), transport.clone());
            let first: Option<Result<Message, _>> = messages.next().await;
            let error = first.unwrap().unwrap_err();
            assert_eq!(error.kind(), ErrorKind::Config);
            assert!(
                error
                    .to_string()
                    .contains("CLAUDE_CODE_STREAM_CLOSE_TIMEOUT"),
                "{error}"
            );
            assert!(messages.next().await.is_none());
            assert!(written(&transport, "user").is_empty());
        });
}
