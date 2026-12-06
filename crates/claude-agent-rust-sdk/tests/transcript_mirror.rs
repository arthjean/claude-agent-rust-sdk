#![cfg(feature = "testing")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

common::transcripts::shared_config_dir_before_main!();

use std::path::PathBuf;
use std::time::Duration;

use claude_agent_rust_sdk::testing::MockTransport;
use claude_agent_rust_sdk::{
    ClaudeAgentOptions, ClaudeSdkClient, InMemorySessionStore, Message, SessionKey, SessionStore,
    SessionStoreEntry, SessionStoreError, SessionStoreFlushMode, SystemMessage,
    file_path_to_session_key, query_with_transport,
};
use futures_util::StreamExt;
use serde_json::{Value, json};

use common::mock::{Recorder, assistant, cli_answering, result, silent_cli, success};

fn config_dir() -> PathBuf {
    std::env::temp_dir().join("claude-agent-rust-sdk-mirror-test-config")
}

fn transcript_path(session: &str) -> String {
    config_dir()
        .join("projects")
        .join("proj")
        .join(format!("{session}.jsonl"))
        .to_string_lossy()
        .into_owned()
}

fn mirror_frame(session: &str, uuids: &[&str]) -> Value {
    let entries: Vec<Value> = uuids
        .iter()
        .map(|uuid| json!({"type": "user", "uuid": uuid, "sessionId": session}))
        .collect();
    json!({"type": "transcript_mirror", "filePath": transcript_path(session), "entries": entries})
}

fn options(store: impl SessionStore) -> ClaudeAgentOptions {
    ClaudeAgentOptions::builder()
        .session_store(store)
        .env([(
            "CLAUDE_CONFIG_DIR",
            config_dir().to_string_lossy().into_owned(),
        )])
        .build()
        .unwrap()
}

fn uuids(store: &InMemorySessionStore, session: &str) -> Vec<String> {
    store
        .get_entries(&SessionKey::new("proj", session))
        .iter()
        .map(|entry| entry["uuid"].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[tokio::test]
async fn the_store_holds_the_turn_before_its_result_is_delivered() {
    let store = InMemorySessionStore::new();
    let transport = cli_answering(|frame| {
        if frame["type"] == "user" {
            vec![
                mirror_frame("s1", &["u1"]),
                assistant("hi"),
                mirror_frame("s1", &["a1", "a2"]),
                mirror_frame("s2", &["x1"]),
                result("hi"),
            ]
        } else {
            Vec::new()
        }
    });
    let mut messages = query_with_transport("hello", options(store.clone()), transport.clone());
    let mut seen_result = false;
    while let Some(message) = messages.next().await {
        match message.unwrap() {
            Message::Result(_) => {
                assert_eq!(uuids(&store, "s1"), ["u1", "a1", "a2"]);
                assert_eq!(uuids(&store, "s2"), ["x1"]);
                seen_result = true;
            }
            Message::System(system) => {
                panic!("no mirror frame reaches the application: {system:?}")
            }
            _ => {}
        }
    }
    assert!(seen_result);
}

#[tokio::test]
async fn pending_entries_are_flushed_when_the_output_ends() {
    let store = InMemorySessionStore::new();
    let transport = cli_answering(|frame| {
        if frame["type"] == "user" {
            vec![mirror_frame("s3", &["late"])]
        } else {
            Vec::new()
        }
    });
    let messages = query_with_transport("hello", options(store.clone()), transport.clone());
    let collected: Vec<_> = messages.collect().await;
    assert!(collected.iter().all(Result::is_ok));
    assert_eq!(uuids(&store, "s3"), ["late"]);
}

#[tokio::test]
async fn pending_entries_are_flushed_on_disconnect() {
    let store = InMemorySessionStore::new();
    let transport = silent_cli();
    transport.respond_with(|frame| {
        if frame["type"] == "control_request" {
            vec![success(frame, json!({}))]
        } else {
            Vec::new()
        }
    });
    let client = ClaudeSdkClient::with_transport(options(store.clone()), transport.clone());
    client.connect().await.unwrap();
    transport.push_frame(mirror_frame("s4", &["c1"]));
    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    assert!(uuids(&store, "s4").is_empty());
    client.disconnect().await.unwrap();
    assert_eq!(uuids(&store, "s4"), ["c1"]);
}

#[tokio::test]
async fn eager_mode_mirrors_without_waiting_for_the_result() {
    let store = RecordingStore {
        inner: InMemorySessionStore::new(),
        appends: Recorder::new(),
    };
    let transport = silent_cli();
    transport.respond_with(|frame| {
        if frame["type"] == "control_request" {
            vec![success(frame, json!({}))]
        } else {
            Vec::new()
        }
    });
    let mut options = options(store.clone());
    options.session_store_flush = SessionStoreFlushMode::Eager;
    let client = ClaudeSdkClient::with_transport(options, transport.clone());
    client.connect().await.unwrap();
    for (count, uuid) in [(1, "e1"), (2, "e2")] {
        transport.push_frame(mirror_frame("s5", &[uuid]));
        for _ in 0..100 {
            if store.appends.all().len() >= count {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
    }
    assert_eq!(
        store.appends.all(),
        [
            (SessionKey::new("proj", "s5"), vec!["e1".to_owned()]),
            (SessionKey::new("proj", "s5"), vec!["e2".to_owned()]),
        ],
        "one append per frame, without waiting for a result"
    );
    client.disconnect().await.unwrap();
}

struct DownStore;

impl SessionStore for DownStore {
    async fn append(
        &self,
        _key: &SessionKey,
        _entries: &[SessionStoreEntry],
    ) -> Result<(), SessionStoreError> {
        Err("the store is down".into())
    }

    async fn load(
        &self,
        _key: &SessionKey,
    ) -> Result<Option<Vec<SessionStoreEntry>>, SessionStoreError> {
        Ok(None)
    }
}

#[tokio::test(start_paused = true)]
async fn a_dropped_batch_is_delivered_as_a_mirror_error_message() {
    let transport = cli_answering(|frame| {
        if frame["type"] == "user" {
            vec![mirror_frame("s6", &["d1"]), result("done")]
        } else {
            Vec::new()
        }
    });
    let messages: Vec<Message> =
        query_with_transport("hello", options(DownStore), transport.clone())
            .map(Result::unwrap)
            .collect()
            .await;
    let mirror_errors: Vec<_> = messages
        .iter()
        .filter_map(|message| match message {
            Message::System(SystemMessage::MirrorError(error)) => Some(error.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(mirror_errors.len(), 1, "{messages:?}");
    let mirror_error = &mirror_errors[0];
    assert_eq!(mirror_error.error, "the store is down");
    assert_eq!(mirror_error.key, Some(SessionKey::new("proj", "s6")));
    assert!(matches!(messages.last(), Some(Message::Result(_))));
}

struct PanickingStore;

impl SessionStore for PanickingStore {
    async fn append(
        &self,
        _key: &SessionKey,
        _entries: &[SessionStoreEntry],
    ) -> Result<(), SessionStoreError> {
        panic!("the adapter has a bug");
    }

    async fn load(
        &self,
        _key: &SessionKey,
    ) -> Result<Option<Vec<SessionStoreEntry>>, SessionStoreError> {
        Ok(None)
    }
}

#[tokio::test(start_paused = true)]
async fn a_store_that_panics_is_reported_and_the_result_is_still_delivered() {
    let transport = cli_answering(|frame| {
        if frame["type"] == "user" {
            vec![mirror_frame("s7", &["p1"]), result("done")]
        } else {
            Vec::new()
        }
    });
    let messages: Vec<Message> =
        query_with_transport("hello", options(PanickingStore), transport.clone())
            .map(Result::unwrap)
            .collect()
            .await;
    let mirror_error = messages
        .iter()
        .find_map(|message| match message {
            Message::System(SystemMessage::MirrorError(error)) => Some(error.clone()),
            _ => None,
        })
        .expect("a mirror_error message");
    assert_eq!(mirror_error.error, "Session store append panicked");
    assert!(matches!(messages.last(), Some(Message::Result(_))));
}

#[tokio::test]
async fn frames_outside_the_projects_directory_are_dropped() {
    let store = InMemorySessionStore::new();
    let transport = cli_answering(|frame| {
        if frame["type"] == "user" {
            vec![
                json!({"type": "transcript_mirror", "filePath": "/somewhere/else/proj/s7.jsonl", "entries": [{"type": "user", "uuid": "o"}]}),
                result("done"),
            ]
        } else {
            Vec::new()
        }
    });
    let collected: Vec<_> = query_with_transport("hello", options(store.clone()), transport)
        .collect()
        .await;
    assert!(collected.iter().all(Result::is_ok));
    assert_eq!(store.size(), 0);
}

#[derive(Clone)]
struct RecordingStore {
    inner: InMemorySessionStore,
    appends: Recorder<(SessionKey, Vec<String>)>,
}

impl SessionStore for RecordingStore {
    async fn append(
        &self,
        key: &SessionKey,
        entries: &[SessionStoreEntry],
    ) -> Result<(), SessionStoreError> {
        let uuids = entries
            .iter()
            .map(|entry| entry["uuid"].as_str().unwrap_or_default().to_owned())
            .collect();
        self.appends.push((key.clone(), uuids));
        self.inner.append(key, entries).await
    }

    async fn load(
        &self,
        key: &SessionKey,
    ) -> Result<Option<Vec<SessionStoreEntry>>, SessionStoreError> {
        self.inner.load(key).await
    }
}

#[tokio::test]
async fn a_flush_appends_once_per_file_in_first_seen_order() {
    let store = RecordingStore {
        inner: InMemorySessionStore::new(),
        appends: Recorder::new(),
    };
    let transport = cli_answering(|frame| {
        if frame["type"] == "user" {
            vec![
                mirror_frame("s8", &["n1"]),
                mirror_frame("s9", &["n2"]),
                mirror_frame("s8", &["n3"]),
                result("done"),
            ]
        } else {
            Vec::new()
        }
    });
    let collected: Vec<_> = query_with_transport("hello", options(store.clone()), transport)
        .collect()
        .await;
    assert!(collected.iter().all(Result::is_ok));
    assert_eq!(
        store.appends.all(),
        [
            (
                SessionKey::new("proj", "s8"),
                vec!["n1".to_owned(), "n3".to_owned()]
            ),
            (SessionKey::new("proj", "s9"), vec!["n2".to_owned()]),
        ]
    );
}

fn idle_cli() -> MockTransport {
    let transport = silent_cli();
    transport.respond_with(|frame| {
        if frame["type"] == "control_request" {
            vec![success(frame, json!({}))]
        } else {
            Vec::new()
        }
    });
    transport
}

fn blob_frame(session: &str, uuid: &str, size: usize) -> Value {
    json!({
        "type": "transcript_mirror",
        "filePath": transcript_path(session),
        "entries": [{"type": "user", "uuid": uuid, "blob": "x".repeat(size)}],
    })
}

async fn mirrored(store: &InMemorySessionStore, session: &str, count: usize) -> Vec<String> {
    for _ in 0..400 {
        if uuids(store, session).len() >= count {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    uuids(store, session)
}

#[tokio::test]
async fn pending_entries_are_mirrored_early_only_above_500_entries_or_1_mib() {
    const MEBIBYTE: usize = 1 << 20;
    let store = InMemorySessionStore::new();
    let transport = idle_cli();
    let client = ClaudeSdkClient::with_transport(options(store.clone()), transport.clone());
    client.connect().await.unwrap();

    let names: Vec<String> = (0..500).map(|index| format!("e{index}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    transport.push_frame(mirror_frame("s10", &names));
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(
        uuids(&store, "s10").is_empty(),
        "500 pending entries are not above the threshold"
    );
    transport.push_frame(mirror_frame("s10", &["e500"]));
    assert_eq!(mirrored(&store, "s10", 501).await.len(), 501);

    transport.push_frame(blob_frame("s11", "under", MEBIBYTE - 1024));
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(
        uuids(&store, "s11").is_empty(),
        "just under 1 MiB pending is not above the threshold"
    );
    transport.push_frame(blob_frame("s11", "over", 2048));
    assert_eq!(mirrored(&store, "s11", 2).await, ["under", "over"]);

    client.disconnect().await.unwrap();
}

#[tokio::test]
async fn an_empty_config_dir_in_the_options_falls_back_to_the_process_environment() {
    let file_path = common::transcripts::projects_dir()
        .join("proj")
        .join("s12.jsonl")
        .to_string_lossy()
        .into_owned();
    let store = InMemorySessionStore::new();
    let options = ClaudeAgentOptions::builder()
        .session_store(store.clone())
        .env([("CLAUDE_CONFIG_DIR", String::new())])
        .build()
        .unwrap();
    let transport = cli_answering(move |frame| {
        if frame["type"] == "user" {
            vec![
                json!({
                    "type": "transcript_mirror",
                    "filePath": file_path,
                    "entries": [{"type": "user", "uuid": "ambient"}],
                }),
                result("done"),
            ]
        } else {
            Vec::new()
        }
    });
    let collected: Vec<_> = query_with_transport("hello", options, transport)
        .collect()
        .await;
    assert!(collected.iter().all(Result::is_ok));
    assert_eq!(uuids(&store, "s12"), ["ambient"]);
}

#[test]
fn a_trailing_separator_on_the_projects_directory_gives_the_same_keys() {
    let projects = config_dir().join("projects");
    let with_separator = PathBuf::from(format!(
        "{}{}",
        projects.display(),
        std::path::MAIN_SEPARATOR
    ));
    assert_eq!(
        file_path_to_session_key(
            &projects.join("-home-user-repo").join("abc-123.jsonl"),
            &with_separator
        ),
        Some(SessionKey::new("-home-user-repo", "abc-123"))
    );
    assert_eq!(
        file_path_to_session_key(
            &projects
                .join("-home-user-repo")
                .join("abc-123")
                .join("subagents")
                .join("agent-xyz.jsonl"),
            &with_separator
        ),
        Some(SessionKey::new("-home-user-repo", "abc-123").with_subpath("subagents/agent-xyz"))
    );
}

#[cfg(windows)]
#[test]
fn a_transcript_on_another_drive_than_the_projects_directory_maps_to_no_key() {
    use std::path::Path;

    assert_eq!(
        file_path_to_session_key(Path::new(r"D:\cfg\p\s.jsonl"), Path::new(r"C:\home")),
        None
    );
    assert_eq!(
        file_path_to_session_key(
            Path::new(r"D:\cfg\projects\p\s.jsonl"),
            Path::new(r"C:\cfg\projects")
        ),
        None
    );
    assert_eq!(
        file_path_to_session_key(
            Path::new(r"C:\cfg\projects\p\s.jsonl"),
            Path::new(r"C:\cfg\projects")
        ),
        Some(SessionKey::new("p", "s"))
    );
}

/// A store whose appends wait until the test opens the gate.
#[derive(Clone)]
struct GatedStore {
    inner: InMemorySessionStore,
    gate: std::sync::Arc<tokio::sync::Semaphore>,
}

impl SessionStore for GatedStore {
    async fn append(
        &self,
        key: &SessionKey,
        entries: &[SessionStoreEntry],
    ) -> Result<(), SessionStoreError> {
        let _permit = self.gate.acquire().await.unwrap();
        self.inner.append(key, entries).await
    }

    async fn load(
        &self,
        key: &SessionKey,
    ) -> Result<Option<Vec<SessionStoreEntry>>, SessionStoreError> {
        self.inner.load(key).await
    }
}

/// Upstream awaits the flush in its read loop, before it decides that the
/// run has ended. The reader here never waits on the store: the run ends
/// (stdin closes) at the result while a slow append is still running, and
/// the result itself is delivered once the turn is in the store.
#[tokio::test]
async fn the_run_ends_at_the_result_while_the_flush_still_runs_and_the_result_waits_for_it() {
    let store = GatedStore {
        inner: InMemorySessionStore::new(),
        gate: std::sync::Arc::new(tokio::sync::Semaphore::new(0)),
    };
    let transport = cli_answering(|frame| {
        if frame["type"] == "user" {
            vec![mirror_frame("gated", &["u1"]), result("done")]
        } else {
            Vec::new()
        }
    });
    let options = options(store.clone())
        .into_builder()
        .hook(
            "PreToolUse",
            claude_agent_rust_sdk::HookMatcher::new().hook(common::mock::passive_hook()),
        )
        .build()
        .unwrap();
    let mut messages = query_with_transport("hello", options, transport.clone());
    let reader = tokio::spawn(async move {
        let mut results = 0;
        while let Some(message) = messages.next().await {
            if matches!(message.unwrap(), Message::Result(_)) {
                results += 1;
            }
        }
        results
    });
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while !transport.input_ended() {
        assert!(tokio::time::Instant::now() < deadline, "stdin never closed");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(
        uuids(&store.inner, "gated").is_empty(),
        "the append still waits"
    );
    assert!(!reader.is_finished(), "the result waits for the flush");

    store.gate.add_permits(1);
    assert_eq!(reader.await.unwrap(), 1);
    assert_eq!(uuids(&store.inner, "gated"), ["u1"]);
}

/// Upstream hands every entry to the store as it came; a store entry is a
/// JSON object here, so one that is not is logged and left out, and the
/// others of the frame are still mirrored.
#[tokio::test]
async fn a_mirrored_entry_that_is_not_an_object_is_left_out_and_the_others_are_stored() {
    let (warnings, _guard) = common::capture::Warnings::install();
    let store = InMemorySessionStore::new();
    let transport = cli_answering(|frame| {
        if frame["type"] == "user" {
            let mut mirror = mirror_frame("objects", &["u1"]);
            mirror["entries"].as_array_mut().unwrap().extend([
                json!(5),
                json!("text"),
                json!({"type": "user", "uuid": "u2"}),
            ]);
            vec![mirror, result("done")]
        } else {
            Vec::new()
        }
    });
    let messages: Vec<_> = query_with_transport("hello", options(store.clone()), transport)
        .collect()
        .await;
    assert!(messages.iter().all(Result::is_ok));
    assert_eq!(uuids(&store, "objects"), ["u1", "u2"]);
    let logged: Vec<String> = warnings
        .all()
        .into_iter()
        .filter(|line| line.contains("that is not a JSON object"))
        .collect();
    assert_eq!(logged.len(), 2, "{logged:?}");
}

/// The items of a query whose CLI answers the prompt with `frame`, then
/// an assistant message and a result.
async fn items_after_mirror_frame(
    options: ClaudeAgentOptions,
    frame: Value,
) -> Vec<Result<Message, claude_agent_rust_sdk::Error>> {
    let transport = cli_answering(move |sent| {
        if sent["type"] == "user" {
            vec![frame.clone(), assistant("hi"), result("hi")]
        } else {
            Vec::new()
        }
    });
    query_with_transport("hello", options, transport)
        .collect()
        .await
}

#[tokio::test]
async fn a_mirror_frame_without_file_path_or_entries_ends_the_stream_with_a_parse_error_when_a_store_is_set()
 {
    for missing in ["filePath", "entries"] {
        let mut frame = mirror_frame("s5", &["u1"]);
        frame
            .as_object_mut()
            .unwrap()
            .retain(|key, _| key != missing);
        let items =
            items_after_mirror_frame(options(InMemorySessionStore::new()), frame.clone()).await;
        assert_eq!(items.len(), 1, "{missing}: {items:?}");
        let error = items[0].as_ref().unwrap_err();
        assert_eq!(
            error.kind(),
            claude_agent_rust_sdk::ErrorKind::MessageParse,
            "{missing}"
        );
        assert_eq!(error.data(), Some(&frame), "{missing}");
        assert!(error.to_string().contains(missing), "{error}");
    }
}

#[tokio::test]
async fn a_mirror_frame_without_file_path_is_ignored_without_a_store() {
    let mut frame = mirror_frame("s6", &["u1"]);
    frame
        .as_object_mut()
        .unwrap()
        .retain(|key, _| key != "filePath");
    let items = items_after_mirror_frame(ClaudeAgentOptions::default(), frame).await;
    assert_eq!(items.len(), 2, "{items:?}");
    assert!(matches!(items[0], Ok(Message::Assistant(_))));
    assert!(matches!(items[1], Ok(Message::Result(_))));
}
