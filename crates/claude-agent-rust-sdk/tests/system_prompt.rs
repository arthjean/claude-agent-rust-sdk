#![cfg(feature = "testing")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! Where the system prompt travels for a CLI the session starts: in the
//! initialize request, as the TypeScript SDK 0.3.335 sends it, never on the
//! command line, except a prompt file, which keeps `--system-prompt-file`.

mod common;

use std::path::{Path, PathBuf};

use claude_agent_rust_sdk::{
    ClaudeAgentOptionsBuilder, Message, SystemPrompt, SystemPromptCustom, SystemPromptFile,
    SystemPromptPreset, query,
};
use futures_util::StreamExt;
use serde_json::{Value, json};

use common::Fake;
use common::capture::Warnings;

/// A one-turn CLI that records what it receives.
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

struct Run {
    messages: Vec<claude_agent_rust_sdk::Result<Message>>,
    arguments: Vec<String>,
    initialize: Value,
}

fn recorded(fake: &Fake) -> (ClaudeAgentOptionsBuilder, PathBuf) {
    let record = fake.directory.path().join("record.jsonl");
    let options = fake
        .options()
        .env_var("FAKE_CLAUDE_RECORD", record.to_string_lossy());
    (options, record)
}

fn initialize_request(record: &Path) -> Value {
    std::fs::read_to_string(record)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|record| record["record"] == "stdin")
        .map(|record| record["frame"]["request"].clone())
        .expect("an initialize request")
}

async fn run(
    configure: impl FnOnce(ClaudeAgentOptionsBuilder) -> ClaudeAgentOptionsBuilder,
) -> Run {
    let fake = one_turn();
    let (options, record) = recorded(&fake);
    let messages: Vec<_> = query("hi", configure(options).build().unwrap())
        .collect()
        .await;
    let Some(Ok(Message::System(system))) = messages.first() else {
        panic!("{messages:?}");
    };
    let arguments = serde_json::from_value(system.data()["fake_args"].clone()).unwrap();
    let initialize = initialize_request(&record);
    Run {
        messages,
        arguments,
        initialize,
    }
}

fn assert_no_prompt_flag(arguments: &[String]) {
    assert!(
        !arguments.iter().any(|argument| {
            argument.starts_with("--system-prompt")
                || argument.starts_with("--append-system-prompt")
        }),
        "{arguments:?}"
    );
}

fn assert_result(messages: &[claude_agent_rust_sdk::Result<Message>]) {
    assert!(messages.iter().all(Result::is_ok), "{messages:?}");
    assert!(
        messages
            .iter()
            .any(|message| matches!(message, Ok(Message::Result(_)))),
        "{messages:?}"
    );
}

#[tokio::test]
async fn a_text_prompt_travels_in_the_initialize_request_and_not_on_the_command_line() {
    let run = run(|options| options.system_prompt("be brief")).await;
    assert_result(&run.messages);
    assert_no_prompt_flag(&run.arguments);
    assert_eq!(run.initialize["systemPrompt"], json!(["be brief"]));
    assert!(run.initialize.get("appendSystemPrompt").is_none());
}

#[tokio::test]
async fn no_system_prompt_sends_an_empty_one_in_the_initialize_request() {
    let run = run(|options| options).await;
    assert_no_prompt_flag(&run.arguments);
    assert_eq!(run.initialize["systemPrompt"], json!([""]));
}

#[tokio::test]
async fn a_custom_prompt_sends_its_text_and_its_snapshot_in_the_initialize_request() {
    let run = run(|options| {
        options.system_prompt(SystemPrompt::Custom(
            SystemPromptCustom::new("p").snapshot(true),
        ))
    })
    .await;
    assert_no_prompt_flag(&run.arguments);
    assert_eq!(run.initialize["systemPrompt"], json!(["p"]));
    assert_eq!(run.initialize["systemPromptSnapshot"], json!(true));
}

#[tokio::test]
async fn a_preset_append_text_travels_as_append_system_prompt() {
    let run = run(|options| {
        options.system_prompt(SystemPrompt::Preset(SystemPromptPreset::new().append("a")))
    })
    .await;
    assert_no_prompt_flag(&run.arguments);
    assert_eq!(run.initialize["appendSystemPrompt"], json!("a"));
    assert!(
        run.initialize.get("systemPrompt").is_none(),
        "{}",
        run.initialize
    );
}

#[tokio::test]
async fn a_preset_without_append_text_sends_neither_key() {
    let run =
        run(|options| options.system_prompt(SystemPrompt::Preset(SystemPromptPreset::new()))).await;
    assert_no_prompt_flag(&run.arguments);
    assert!(
        run.initialize.get("systemPrompt").is_none(),
        "{}",
        run.initialize
    );
    assert!(run.initialize.get("appendSystemPrompt").is_none());
}

#[tokio::test]
async fn a_prompt_file_stays_on_the_command_line_and_out_of_the_initialize_request() {
    let run = run(|options| {
        options.system_prompt(SystemPrompt::File(SystemPromptFile::new(
            "/prompts/system.md",
        )))
    })
    .await;
    let at = run
        .arguments
        .iter()
        .position(|argument| argument == "--system-prompt-file")
        .unwrap_or_else(|| panic!("{:?}", run.arguments));
    assert_eq!(run.arguments[at + 1], "/prompts/system.md");
    assert!(
        run.initialize.get("systemPrompt").is_none(),
        "{}",
        run.initialize
    );
    assert!(run.initialize.get("appendSystemPrompt").is_none());

    let dashed = run_dashed_file().await;
    assert!(
        dashed.contains(&"--system-prompt-file=-prompt.md".to_owned()),
        "{dashed:?}"
    );
}

/// A path that starts with `-` takes the equals form, as US-102 gives it.
async fn run_dashed_file() -> Vec<String> {
    run(|options| options.system_prompt(SystemPrompt::File(SystemPromptFile::new("-prompt.md"))))
        .await
        .arguments
}

#[tokio::test]
async fn the_json_schema_stays_on_the_command_line_and_out_of_the_initialize_request() {
    let schema = json!({"type": "object", "properties": {"answer": {"type": "string"}}});
    let run = run(|options| {
        options.output_format(json!({"type": "json_schema", "schema": schema.clone()}))
    })
    .await;
    assert!(
        run.arguments
            .iter()
            .any(|argument| argument.starts_with("--json-schema")),
        "{:?}",
        run.arguments
    );
    assert!(
        run.initialize.get("jsonSchema").is_none(),
        "{}",
        run.initialize
    );
}

/// 200,000 characters: over the 128 KiB Linux limit on one argument and the
/// 32,767-character Windows command line, so the spawn failed while the
/// prompt was an argument.
#[tokio::test]
async fn a_prompt_too_long_for_the_command_line_runs_a_session_and_arrives_whole() {
    let prompt = "p".repeat(200_000);
    let run = run(|options| options.system_prompt(prompt.as_str())).await;
    assert_result(&run.messages);
    assert_eq!(run.initialize["systemPrompt"], json!([prompt]));
}

async fn warnings_for(version: &str, system_prompt: Option<SystemPrompt>) -> Vec<String> {
    let (warnings, _guard) = Warnings::install();
    let fake = Fake::new(json!({
        "claude_code_version": version,
        "auto_reply": true,
        "steps": [
            {"expect": {"type": "user"}},
            {"emit": {"type": "result", "subtype": "success", "duration_ms": 1,
                      "duration_api_ms": 1, "is_error": false, "num_turns": 1,
                      "session_id": "s", "result": "done"}},
        ],
    }));
    let mut options = fake.options();
    if let Some(system_prompt) = system_prompt {
        options = options.system_prompt(system_prompt);
    }
    let messages: Vec<_> = query("hi", options.build().unwrap()).collect().await;
    assert!(messages.iter().all(Result::is_ok), "{messages:?}");
    warnings
        .all()
        .into_iter()
        .filter(|message| message.contains("The system prompt is sent in the initialize request"))
        .collect()
}

#[tokio::test]
async fn a_cli_older_than_the_first_to_read_the_prompt_there_warns_once_naming_both_versions() {
    let warnings = warnings_for("2.1.109", Some("be brief".into())).await;
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("version 2.1.109"), "{}", warnings[0]);
    assert!(
        warnings[0].contains("2.1.110 or later is required"),
        "{}",
        warnings[0]
    );

    let append = warnings_for(
        "2.1.109",
        Some(SystemPrompt::Preset(SystemPromptPreset::new().append("a"))),
    )
    .await;
    assert_eq!(append.len(), 1, "{append:?}");
}

/// The session sends `[""]` for an unset prompt, Python's empty prompt; an
/// older CLI skips it and runs with its own default prompt, so it warns too.
#[tokio::test]
async fn an_unset_prompt_on_a_cli_older_than_the_first_to_read_it_warns_once() {
    let warnings = warnings_for("2.1.109", None).await;
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("version 2.1.109"), "{}", warnings[0]);
}

#[tokio::test]
async fn no_prompt_warning_for_a_prompt_file_or_on_a_cli_that_reads_it() {
    assert_eq!(
        warnings_for("2.1.110", Some("be brief".into())).await,
        Vec::<String>::new()
    );
    assert_eq!(warnings_for("2.1.110", None).await, Vec::<String>::new());
    assert_eq!(
        warnings_for(
            "2.1.109",
            Some(SystemPrompt::File(SystemPromptFile::new(
                "/prompts/system.md"
            )))
        )
        .await,
        Vec::<String>::new()
    );
}
