#![cfg(feature = "testing")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! A program that set a global default `tracing` subscriber gets the
//! crate's warnings as events and nothing on its standard error. A process
//! sets the global default once, so this file is a test binary of its own,
//! and the session runs in a host process of its own.

mod common;

use std::process::Stdio;

use claude_agent_rust_sdk::SubprocessTransport;
use serde_json::json;

use common::capture::Warnings;
use common::{Fake, collect};

const HOST_SCENARIO_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_GLOBAL_SUBSCRIBER_HOST";
const TOO_OLD: &str = "too old to report its version";

/// Sets the global default subscriber, runs one session, and prints how
/// many version warnings the subscriber recorded. Does nothing in a normal
/// test run.
#[test]
fn host_process_for_the_global_subscriber_test() {
    let Some(scenario) = std::env::var_os(HOST_SCENARIO_VARIABLE) else {
        return;
    };
    let (warnings, _guard) = Warnings::install();
    assert!(tracing::dispatcher::has_been_set());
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
    let recorded = warnings
        .all()
        .iter()
        .filter(|message| message.contains(TOO_OLD))
        .count();
    println!("recorded-warnings={recorded}");
}

#[test]
fn with_a_global_subscriber_the_warning_is_one_event_and_nothing_is_printed() {
    let fake = Fake::new(json!({
        "claude_code_version": null,
        "steps": [{"emit": {"type": "system", "subtype": "init"}}, {"exit": 0}],
    }));
    let mut host = std::process::Command::new(std::env::current_exe().unwrap());
    host.args([
        "host_process_for_the_global_subscriber_test",
        "--exact",
        "--nocapture",
        "--test-threads=1",
    ]);
    host.env(HOST_SCENARIO_VARIABLE, &fake.scenario)
        .env(common::FAKE_CLAUDE_VARIABLE, common::fake_claude())
        .env_remove("CLAUDE_AGENT_SDK_SKIP_VERSION_CHECK")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let output = host.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("recorded-warnings=1"), "{stdout}");
    assert!(!stderr.contains(TOO_OLD), "{stderr}");
}
