#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use claude_agent_rust_sdk::ErrorKind;
use claude_agent_rust_sdk::{
    ClaudeAgentOptions, ClaudeAgentOptionsBuilder, ClaudeSdkClient, Error, InMemorySessionStore,
    Message, QueryStream, SessionKey, SessionListSubkeysKey, SessionStore,
    SessionStoreCapabilities, SessionStoreEntry, SessionStoreError, SessionStoreListEntry,
    project_key_for_directory, query,
};
use futures_util::{Stream, StreamExt};
use serde_json::{Value, json};
use tempfile::TempDir;

use common::Fake;

static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn entry(value: Value) -> SessionStoreEntry {
    value.as_object().cloned().unwrap()
}

fn transcript(session: &str) -> Vec<SessionStoreEntry> {
    vec![
        entry(
            json!({"parentUuid": null, "type": "user", "uuid": "u1", "sessionId": session, "message": {"content": "hello"}}),
        ),
        entry(
            json!({"type": "assistant", "uuid": "a1", "parentUuid": "u1", "sessionId": session, "message": {"content": []}}),
        ),
    ]
}

fn scenario() -> Fake {
    Fake::new(json!({
        "report_env": ["CLAUDE_CONFIG_DIR"],
        "auto_reply": true,
        "steps": [
            {"expect": {"type": "user"}},
            {"emit": {"type": "result", "subtype": "success", "duration_ms": 1, "duration_api_ms": 1,
                      "is_error": false, "num_turns": 1, "session_id": "s", "result": "ok"}},
        ],
    }))
}

/// A caller config directory with credentials, user settings, and the
/// `.claude.json` file.
fn caller_config() -> TempDir {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(
        directory.path().join(".credentials.json"),
        json!({"claudeAiOauth": {"accessToken": "access", "refreshToken": "refresh"}}).to_string(),
    )
    .unwrap();
    std::fs::write(
        directory.path().join("settings.json"),
        json!({"enabledPlugins": {"p": true}, "extraKnownMarketplaces": {"m": {}}, "apiKeyHelper": "helper", "env": {"CLAUDE_CONFIG_DIR": "/elsewhere", "KEEP": "1"}}).to_string(),
    )
    .unwrap();
    std::fs::write(
        directory.path().join("cowork_settings.json"),
        "[not an object]",
    )
    .unwrap();
    std::fs::write(directory.path().join(".claude.json"), r#"{"userID":"u"}"#).unwrap();
    directory
}

struct Setup {
    fake: Fake,
    cwd: TempDir,
    caller: TempDir,
    project_key: String,
}

impl Setup {
    fn new() -> Self {
        Self::with(scenario(), caller_config())
    }

    fn with(fake: Fake, caller: TempDir) -> Self {
        let cwd = tempfile::tempdir().unwrap();
        let project_key = project_key_for_directory(Some(cwd.path()));
        Self {
            fake,
            cwd,
            caller,
            project_key,
        }
    }

    fn with_caller_files(files: &[(&str, &[u8])]) -> Self {
        let caller = tempfile::tempdir().unwrap();
        for (name, content) in files {
            std::fs::write(caller.path().join(name), content).unwrap();
        }
        Self::with(scenario(), caller)
    }

    fn without_store(&self) -> ClaudeAgentOptionsBuilder {
        self.fake
            .options()
            .cwd(self.cwd.path())
            .env_var("CLAUDE_CONFIG_DIR", self.caller.path().to_string_lossy())
    }

    fn options(&self, store: impl SessionStore) -> ClaudeAgentOptionsBuilder {
        self.without_store().session_store(store)
    }

    fn resume_dirs(&self) -> Vec<PathBuf> {
        resume_dirs(&self.project_key)
    }

    async fn resumed(&self) -> (QueryStream, PathBuf, String) {
        let store = InMemorySessionStore::new();
        let id = uuid::Uuid::new_v4().to_string();
        store
            .append(&self.key(&id), &transcript(&id))
            .await
            .unwrap();
        let options = self.options(store).resume(id.as_str()).build().unwrap();
        let mut messages = query("continue", options);
        let config = child_config_dir(&until_init(&mut messages).await);
        assert_ne!(config, self.caller.path());
        (messages, config, id)
    }

    fn key(&self, session: &str) -> SessionKey {
        SessionKey::new(self.project_key.as_str(), session)
    }
}

fn init_frame(message: &Message) -> Option<Value> {
    match message {
        Message::System(system) if system.subtype() == "init" => Some(system.data().clone()),
        _ => None,
    }
}

/// Reads the stream up to the init frame of the fake CLI and returns it.
async fn until_init<S>(messages: &mut S) -> Value
where
    S: Stream<Item = Result<Message, Error>> + Unpin,
{
    loop {
        let message = tokio::time::timeout(Duration::from_secs(30), messages.next())
            .await
            .expect("the fake CLI answers")
            .expect("an init frame")
            .unwrap();
        if let Some(init) = init_frame(&message) {
            return init;
        }
    }
}

fn arguments(init: &Value) -> Vec<String> {
    serde_json::from_value(init["fake_args"].clone()).unwrap()
}

fn resume_argument(init: &Value) -> Option<String> {
    arguments(init)
        .iter()
        .find_map(|argument| argument.strip_prefix("--resume=").map(str::to_owned))
}

fn child_config_dir(init: &Value) -> PathBuf {
    PathBuf::from(init["fake_env"]["CLAUDE_CONFIG_DIR"].as_str().unwrap())
}

async fn wait_until_removed(path: &Path) {
    for _ in 0..400 {
        if !path.exists() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("{} was not removed", path.display());
}

/// The materialized config directories of the project `project_key`.
///
/// Every test works in a fresh temporary working directory, so its project
/// key is unique: filtering on it keeps out the directories other tests and
/// other processes create in the same temporary directory at the same time.
fn resume_dirs(project_key: &str) -> Vec<PathBuf> {
    std::fs::read_dir(std::env::temp_dir())
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("claude-resume-"))
                && path.join("projects").join(project_key).is_dir()
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn resume_runs_the_child_on_a_materialized_config_dir_and_removes_it() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let store = InMemorySessionStore::new();
    let id = uuid::Uuid::new_v4().to_string();
    store
        .append(&setup.key(&id), &transcript(&id))
        .await
        .unwrap();
    let sub = setup.key(&id).with_subpath("subagents/agent-a1");
    store
        .append(&sub, &[entry(json!({"type": "user", "uuid": "s1", "message": {"content": "task"}})), entry(json!({"type": "agent_metadata", "agentType": "general", "toolUseId": "toolu_1"}))])
        .await
        .unwrap();
    store
        .append(
            &setup.key(&id).with_subpath("../escape"),
            &[entry(json!({"type": "user", "uuid": "x"}))],
        )
        .await
        .unwrap();

    let options = setup
        .options(store.clone())
        .resume(id.as_str())
        .build()
        .unwrap();
    let mut messages = query("continue", options);
    let init = until_init(&mut messages).await;

    let config = child_config_dir(&init);
    assert!(
        config
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("claude-resume-")
    );
    assert_ne!(config, setup.caller.path());
    assert_eq!(resume_argument(&init).as_deref(), Some(id.as_str()));
    assert!(!arguments(&init).contains(&"--continue".to_owned()));

    let project = config.join("projects").join(&setup.project_key);
    let written = project.join(format!("{id}.jsonl"));
    let lines: Vec<Value> = std::fs::read_to_string(&written)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let expected: Vec<Value> = transcript(&id).into_iter().map(Value::Object).collect();
    assert_eq!(lines, expected);
    let expected_text: String = expected.iter().map(|line| format!("{line}\n")).collect();
    assert_eq!(
        std::fs::read_to_string(&written).unwrap(),
        expected_text,
        "each entry is written with its keys in store order, as upstream json.dumps does"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&written).unwrap().permissions().mode() & 0o777,
            0o600
        );
        let credentials = std::fs::metadata(config.join(".credentials.json")).unwrap();
        assert_eq!(credentials.permissions().mode() & 0o777, 0o600);
    }

    let credentials: Value =
        serde_json::from_str(&std::fs::read_to_string(config.join(".credentials.json")).unwrap())
            .unwrap();
    assert_eq!(
        credentials,
        json!({"claudeAiOauth": {"accessToken": "access"}})
    );
    let settings: Value =
        serde_json::from_str(&std::fs::read_to_string(config.join("settings.json")).unwrap())
            .unwrap();
    assert_eq!(
        settings,
        json!({"apiKeyHelper": "helper", "env": {"KEEP": "1"}})
    );
    assert_eq!(
        std::fs::read_to_string(config.join("cowork_settings.json")).unwrap(),
        "[not an object]"
    );
    assert_eq!(
        std::fs::read_to_string(config.join(".claude.json")).unwrap(),
        r#"{"userID":"u"}"#
    );

    let subagent = project.join(&id).join("subagents").join("agent-a1.jsonl");
    assert_eq!(
        std::fs::read_to_string(&subagent).unwrap().lines().count(),
        1
    );
    let sidecar: Value = serde_json::from_str(
        &std::fs::read_to_string(
            project
                .join(&id)
                .join("subagents")
                .join("agent-a1.meta.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        sidecar,
        json!({"agentType": "general", "toolUseId": "toolu_1"})
    );
    assert!(!project.join("escape.jsonl").exists());

    let rest: Vec<_> = messages.collect().await;
    assert!(rest.iter().all(Result::is_ok), "{rest:?}");
    assert!(
        !config.exists(),
        "the temporary directory is removed after the child exits"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn continue_picks_the_newest_session_that_is_not_a_sidechain() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let store = InMemorySessionStore::new();
    let main = uuid::Uuid::new_v4().to_string();
    let sidechain = uuid::Uuid::new_v4().to_string();
    store
        .append(&setup.key(&main), &transcript(&main))
        .await
        .unwrap();
    store
        .append(&setup.key("not-a-uuid"), &transcript("not-a-uuid"))
        .await
        .unwrap();
    let mut side = transcript(&sidechain);
    side[0].insert("isSidechain".to_owned(), Value::Bool(true));
    store.append(&setup.key(&sidechain), &side).await.unwrap();

    let options = setup
        .options(store)
        .continue_conversation(true)
        .build()
        .unwrap();
    let mut messages = query("again", options);
    let init = until_init(&mut messages).await;
    assert_eq!(resume_argument(&init).as_deref(), Some(main.as_str()));
    assert!(!arguments(&init).contains(&"--continue".to_owned()));
    let config = child_config_dir(&init);
    drop(messages);
    wait_until_removed(&config).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn continue_with_an_empty_store_starts_a_fresh_session() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let options = setup
        .options(InMemorySessionStore::new())
        .continue_conversation(true)
        .build()
        .unwrap();
    let mut messages = query("fresh", options);
    let init = until_init(&mut messages).await;
    assert_eq!(child_config_dir(&init), setup.caller.path());
    assert!(arguments(&init).contains(&"--continue".to_owned()));
    let _: Vec<_> = messages.collect().await;
    assert!(setup.resume_dirs().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cancelled_query_removes_the_directory() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let store = InMemorySessionStore::new();
    let id = uuid::Uuid::new_v4().to_string();
    store
        .append(&setup.key(&id), &transcript(&id))
        .await
        .unwrap();
    let options = setup.options(store).resume(id.as_str()).build().unwrap();
    let mut messages = query("cancel me", options);
    let config = child_config_dir(&until_init(&mut messages).await);
    assert!(config.exists());
    drop(messages);
    wait_until_removed(&config).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_client_removes_the_directory_on_disconnect() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let store = InMemorySessionStore::new();
    let id = uuid::Uuid::new_v4().to_string();
    store
        .append(&setup.key(&id), &transcript(&id))
        .await
        .unwrap();
    let client = ClaudeSdkClient::new(setup.options(store).resume(id.as_str()).build().unwrap());
    client.connect().await.unwrap();
    let created = setup.resume_dirs();
    assert_eq!(created.len(), 1);
    assert!(
        created[0]
            .join("projects")
            .join(&setup.project_key)
            .join(format!("{id}.jsonl"))
            .exists()
    );
    client.disconnect().await.unwrap();
    assert!(!created[0].exists());
}

/// Set on the child process that runs
/// [`host_process_for_the_home_directory_test`].
#[cfg(target_os = "linux")]
const HOME_HOST_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_HOME_HOST";

/// Resumes a session with no `CLAUDE_CONFIG_DIR` anywhere, so the
/// credentials come from `~/.claude` and `.claude.json` from `~`. It only
/// runs in the child process [`credentials_come_from_the_home_directory`]
/// starts with `HOME` pointed at a temporary directory, and reports the
/// materialized files on stdout.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread")]
async fn host_process_for_the_home_directory_test() {
    if std::env::var_os(HOME_HOST_VARIABLE).is_none() {
        return;
    }
    let setup = Setup::new();
    let store = InMemorySessionStore::new();
    let id = uuid::Uuid::new_v4().to_string();
    store
        .append(&setup.key(&id), &transcript(&id))
        .await
        .unwrap();
    let options = setup
        .fake
        .options()
        .cwd(setup.cwd.path())
        .session_store(store)
        .resume(id.as_str())
        .build()
        .unwrap();
    let mut messages = query("continue", options);
    let config = child_config_dir(&until_init(&mut messages).await);
    let report = json!({
        "credentials": std::fs::read_to_string(config.join(".credentials.json")).unwrap(),
        "claude_json": std::fs::read_to_string(config.join(".claude.json")).unwrap(),
    });
    println!("home-report={report}");
    let _: Vec<_> = messages.collect().await;
}

#[cfg(target_os = "linux")]
#[test]
fn credentials_come_from_the_home_directory() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir(home.path().join(".claude")).unwrap();
    std::fs::write(
        home.path().join(".claude").join(".credentials.json"),
        json!({"claudeAiOauth": {"accessToken": "at", "refreshToken": "SECRET"}}).to_string(),
    )
    .unwrap();
    std::fs::write(home.path().join(".claude.json"), r#"{"theme":"dark"}"#).unwrap();
    let mut host = std::process::Command::new(std::env::current_exe().unwrap());
    host.args([
        "host_process_for_the_home_directory_test",
        "--exact",
        "--nocapture",
    ])
    .env("HOME", home.path())
    .env(HOME_HOST_VARIABLE, "1");
    for variable in [
        "CLAUDE_CONFIG_DIR",
        "ANTHROPIC_API_KEY",
        "CLAUDE_CODE_OAUTH_TOKEN",
    ] {
        host.env_remove(variable);
    }
    let output = host.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{output:?}");
    let report: Value = stdout
        .lines()
        .find_map(|line| line.strip_prefix("home-report="))
        .map(|report| serde_json::from_str(report).unwrap())
        .unwrap_or_else(|| panic!("the host did not report: {stdout}"));
    let credentials: Value = serde_json::from_str(report["credentials"].as_str().unwrap()).unwrap();
    assert_eq!(credentials, json!({"claudeAiOauth": {"accessToken": "at"}}));
    assert_eq!(
        report["claude_json"], r#"{"theme":"dark"}"#,
        ".claude.json is copied from the home directory, not from ~/.claude"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn settings_with_nothing_to_strip_are_copied_byte_for_byte_and_kept_private() {
    let _serial = SERIAL.lock().await;
    let settings = br#"{"apiKeyHelper": "/bin/print-key", "env": {"FOO": "bar"}}"#;
    let setup = Setup::with_caller_files(&[
        ("settings.json", settings),
        ("cowork_settings.json", settings),
        (".claude.json", br#"{"theme":"dark"}"#),
    ]);
    let (messages, config, _) = setup.resumed().await;
    assert_eq!(
        std::fs::read(config.join("settings.json")).unwrap(),
        settings
    );
    assert_eq!(
        std::fs::read(config.join("cowork_settings.json")).unwrap(),
        settings
    );
    assert_eq!(
        std::fs::read_to_string(config.join(".claude.json")).unwrap(),
        r#"{"theme":"dark"}"#
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&config), 0o700);
        for name in ["settings.json", "cowork_settings.json", ".claude.json"] {
            assert_eq!(mode(&config.join(name)), 0o600, "{name}");
        }
    }
    let _: Vec<_> = messages.collect().await;
    wait_until_removed(&config).await;
}

/// Lists the subkeys upstream's traversal test lists, and records every
/// subpath it is asked to load.
struct TraversalStore {
    main: Vec<SessionStoreEntry>,
    loaded: Arc<Mutex<Vec<Option<String>>>>,
}

const TRAVERSAL_SUBKEYS: [&str; 12] = [
    "",
    ".",
    "./",
    "a/.",
    "subagents/.",
    "/etc/passwd",
    "../escape",
    "a/../b",
    "C:escape",
    "C:\\abs",
    "subagents/agent\0x",
    "subagents/agent-ok",
];

impl SessionStore for TraversalStore {
    async fn append(
        &self,
        _key: &SessionKey,
        _entries: &[SessionStoreEntry],
    ) -> Result<(), SessionStoreError> {
        Ok(())
    }

    async fn load(
        &self,
        key: &SessionKey,
    ) -> Result<Option<Vec<SessionStoreEntry>>, SessionStoreError> {
        self.loaded.lock().unwrap().push(key.subpath.clone());
        Ok(match key.subpath.as_deref() {
            None => Some(self.main.clone()),
            Some("subagents/agent-ok") => Some(vec![entry(json!({"type": "user", "uuid": "ok"}))]),
            Some(_) => None,
        })
    }

    fn capabilities(&self) -> SessionStoreCapabilities {
        SessionStoreCapabilities::none().with_list_subkeys()
    }

    async fn list_subkeys(
        &self,
        _key: &SessionListSubkeysKey,
    ) -> Result<Vec<String>, SessionStoreError> {
        Ok(TRAVERSAL_SUBKEYS
            .iter()
            .map(|subkey| (*subkey).to_owned())
            .collect())
    }
}

fn files_under(directory: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for item in std::fs::read_dir(directory).unwrap().flatten() {
        let path = item.path();
        if path.is_dir() {
            files.extend(files_under(&path));
        } else {
            files.push(path);
        }
    }
    files
}

#[tokio::test(flavor = "multi_thread")]
async fn unsafe_subkeys_are_never_loaded_nor_written() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    let main = vec![entry(json!({"type": "user", "uuid": "main"}))];
    let loaded = Arc::new(Mutex::new(Vec::new()));
    let store = TraversalStore {
        main: main.clone(),
        loaded: Arc::clone(&loaded),
    };
    let options = setup.options(store).resume(id.as_str()).build().unwrap();
    let mut messages = query("continue", options);
    let config = child_config_dir(&until_init(&mut messages).await);

    assert_eq!(
        loaded.lock().unwrap().clone(),
        [None, Some("subagents/agent-ok".to_owned())],
        "only the main transcript and the safe subpath are loaded"
    );
    let project = config.join("projects").join(&setup.project_key);
    let main_text = std::fs::read_to_string(project.join(format!("{id}.jsonl"))).unwrap();
    let main_lines: Vec<Value> = main_text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(main_lines, [json!({"type": "user", "uuid": "main"})]);
    let session_dir = project.join(&id);
    assert!(
        session_dir
            .join("subagents")
            .join("agent-ok.jsonl")
            .is_file()
    );
    let written: Vec<PathBuf> = files_under(&session_dir);
    assert_eq!(
        written,
        [session_dir.join("subagents").join("agent-ok.jsonl")],
        "nothing else is written under the session"
    );
    assert!(
        files_under(&config)
            .iter()
            .all(|file| file.starts_with(&config))
    );
    let _: Vec<_> = messages.collect().await;
    wait_until_removed(&config).await;
}

struct SlowStore {
    inner: InMemorySessionStore,
    slow_load: bool,
    slow_subkeys: bool,
    /// The materialized directories that existed when `list_subkeys` ran.
    seen: Arc<Mutex<Vec<PathBuf>>>,
}

impl SessionStore for SlowStore {
    async fn append(
        &self,
        key: &SessionKey,
        entries: &[SessionStoreEntry],
    ) -> Result<(), SessionStoreError> {
        self.inner.append(key, entries).await
    }

    async fn load(
        &self,
        key: &SessionKey,
    ) -> Result<Option<Vec<SessionStoreEntry>>, SessionStoreError> {
        if self.slow_load {
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
        self.inner.load(key).await
    }

    fn capabilities(&self) -> SessionStoreCapabilities {
        SessionStoreCapabilities::none().with_list_subkeys()
    }

    async fn list_subkeys(
        &self,
        key: &SessionListSubkeysKey,
    ) -> Result<Vec<String>, SessionStoreError> {
        self.seen
            .lock()
            .unwrap()
            .extend(resume_dirs(&key.project_key));
        if self.slow_subkeys {
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
        self.inner.list_subkeys(key).await
    }
}

async fn first_error(options: ClaudeAgentOptions) -> Error {
    let mut messages = query("x", options);
    match messages.next().await {
        Some(Err(error)) => error,
        other => panic!("expected an error, got {other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_slow_store_fails_the_resume_and_leaves_no_directory() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    for (slow_load, slow_subkeys) in [(true, false), (false, true)] {
        let inner = InMemorySessionStore::new();
        inner
            .append(&setup.key(&id), &transcript(&id))
            .await
            .unwrap();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let store = SlowStore {
            inner,
            slow_load,
            slow_subkeys,
            seen: Arc::clone(&seen),
        };
        let options = setup
            .options(store)
            .resume(id.as_str())
            .load_timeout_ms(100)
            .build()
            .unwrap();
        let error = first_error(options).await;
        assert_eq!(error.kind(), ErrorKind::SessionStore, "{error:?}");
        assert!(
            error.to_string().contains("timed out after 100 ms"),
            "{error}"
        );
        let hung = if slow_load { "load" } else { "list_subkeys" };
        assert!(error.to_string().contains(hung), "{error}");
        let seen = seen.lock().unwrap().clone();
        if slow_subkeys {
            assert_eq!(
                seen.len(),
                1,
                "the load succeeded, so the directory was created"
            );
            assert!(!seen[0].exists(), "{} was left behind", seen[0].display());
        }
        assert!(
            setup.resume_dirs().is_empty(),
            "slow load {slow_load}, slow subkeys {slow_subkeys}"
        );
    }
}

struct MinimalStore(InMemorySessionStore);

impl SessionStore for MinimalStore {
    async fn append(
        &self,
        key: &SessionKey,
        entries: &[SessionStoreEntry],
    ) -> Result<(), SessionStoreError> {
        self.0.append(key, entries).await
    }

    async fn load(
        &self,
        key: &SessionKey,
    ) -> Result<Option<Vec<SessionStoreEntry>>, SessionStoreError> {
        self.0.load(key).await
    }
}

/// Implements `list_subkeys` but keeps the default `capabilities`, which
/// declares nothing.
struct UndeclaredSubkeysStore(InMemorySessionStore);

impl SessionStore for UndeclaredSubkeysStore {
    async fn append(
        &self,
        key: &SessionKey,
        entries: &[SessionStoreEntry],
    ) -> Result<(), SessionStoreError> {
        self.0.append(key, entries).await
    }

    async fn load(
        &self,
        key: &SessionKey,
    ) -> Result<Option<Vec<SessionStoreEntry>>, SessionStoreError> {
        self.0.load(key).await
    }

    async fn list_subkeys(
        &self,
        key: &SessionListSubkeysKey,
    ) -> Result<Vec<String>, SessionStoreError> {
        self.0.list_subkeys(key).await
    }
}

#[tokio::test]
async fn continue_needs_a_store_that_lists_sessions() {
    let setup = Setup::new();
    let mut options = setup
        .options(MinimalStore(InMemorySessionStore::new()))
        .build()
        .unwrap();
    options.continue_conversation = true;
    assert_eq!(first_error(options).await.kind(), ErrorKind::Config);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_resume_that_is_not_a_uuid_reaches_the_cli_unchanged() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let options = setup
        .options(InMemorySessionStore::new())
        .resume("not-a-uuid")
        .build()
        .unwrap();
    let mut messages = query("x", options);
    let init = until_init(&mut messages).await;
    assert_eq!(resume_argument(&init).as_deref(), Some("not-a-uuid"));
    assert_eq!(child_config_dir(&init), setup.caller.path());
    let _: Vec<_> = messages.collect().await;
    assert!(setup.resume_dirs().is_empty());
}

#[derive(Clone, Copy)]
enum Fault {
    Hang,
    Fail(&'static str),
}

async fn apply(fault: Option<Fault>) -> Result<(), SessionStoreError> {
    match fault {
        None => Ok(()),
        Some(Fault::Hang) => std::future::pending().await,
        Some(Fault::Fail(message)) => Err(message.into()),
    }
}

#[derive(Clone)]
struct ProbeStore {
    inner: InMemorySessionStore,
    project_key: String,
    load: Option<Fault>,
    list_sessions: Option<Fault>,
    list_subkeys: Option<Fault>,
    listed: Option<Vec<SessionStoreListEntry>>,
    reads: Arc<AtomicUsize>,
    loaded: Arc<Mutex<Vec<String>>>,
    directories: Arc<Mutex<Vec<PathBuf>>>,
    entered: Arc<tokio::sync::Notify>,
}

impl ProbeStore {
    fn new(setup: &Setup) -> Self {
        Self {
            inner: InMemorySessionStore::new(),
            project_key: setup.project_key.clone(),
            load: None,
            list_sessions: None,
            list_subkeys: None,
            listed: None,
            reads: Arc::default(),
            loaded: Arc::default(),
            directories: Arc::default(),
            entered: Arc::default(),
        }
    }

    async fn holding(setup: &Setup, id: &str) -> Self {
        let store = Self::new(setup);
        store
            .inner
            .append(&setup.key(id), &transcript(id))
            .await
            .unwrap();
        store
    }

    fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }

    /// The session ids `load` was called for, in order.
    fn loaded(&self) -> Vec<String> {
        self.loaded.lock().unwrap().clone()
    }

    fn directories(&self) -> Vec<PathBuf> {
        self.directories.lock().unwrap().clone()
    }

    fn enter(&self, fault: Option<Fault>) {
        self.reads.fetch_add(1, Ordering::SeqCst);
        if fault.is_some() {
            self.entered.notify_one();
        }
    }
}

impl SessionStore for ProbeStore {
    async fn append(
        &self,
        key: &SessionKey,
        entries: &[SessionStoreEntry],
    ) -> Result<(), SessionStoreError> {
        self.inner.append(key, entries).await
    }

    async fn load(
        &self,
        key: &SessionKey,
    ) -> Result<Option<Vec<SessionStoreEntry>>, SessionStoreError> {
        self.loaded.lock().unwrap().push(key.session_id.clone());
        self.enter(self.load);
        apply(self.load).await?;
        self.inner.load(key).await
    }

    fn capabilities(&self) -> SessionStoreCapabilities {
        SessionStoreCapabilities::none()
            .with_list_sessions()
            .with_list_subkeys()
    }

    async fn list_sessions(
        &self,
        project_key: &str,
    ) -> Result<Vec<SessionStoreListEntry>, SessionStoreError> {
        self.enter(self.list_sessions);
        apply(self.list_sessions).await?;
        match &self.listed {
            Some(listed) => Ok(listed.clone()),
            None => self.inner.list_sessions(project_key).await,
        }
    }

    async fn list_subkeys(
        &self,
        key: &SessionListSubkeysKey,
    ) -> Result<Vec<String>, SessionStoreError> {
        let existing = resume_dirs(&self.project_key);
        self.directories.lock().unwrap().extend(existing);
        self.enter(self.list_subkeys);
        apply(self.list_subkeys).await?;
        self.inner.list_subkeys(key).await
    }
}

struct RenamedFake {
    _directory: TempDir,
    path: PathBuf,
    name: String,
}

fn renamed_fake() -> RenamedFake {
    let directory = tempfile::tempdir().unwrap();
    let name = format!("fc-{}", &uuid::Uuid::new_v4().simple().to_string()[..12]);
    let path = directory
        .path()
        .join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(common::fake_claude(), &path).unwrap();
    RenamedFake {
        _directory: directory,
        path,
        name,
    }
}

fn missing_cli(setup: &Setup) -> PathBuf {
    setup.cwd.path().join("no-such-claude")
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn transcript_file(setup: &Setup, config: &Path, id: &str) -> PathBuf {
    config
        .join("projects")
        .join(&setup.project_key)
        .join(format!("{id}.jsonl"))
}

#[tokio::test(flavor = "multi_thread")]
async fn resume_without_a_store_leaves_the_config_dir_and_the_resume_value_alone() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    let options = setup.without_store().resume(id.as_str()).build().unwrap();
    let mut messages = query("x", options);
    let init = until_init(&mut messages).await;
    assert_eq!(child_config_dir(&init), setup.caller.path());
    assert_eq!(resume_argument(&init).as_deref(), Some(id.as_str()));
    assert!(setup.resume_dirs().is_empty());
    let rest: Vec<_> = messages.collect().await;
    assert!(rest.iter().all(Result::is_ok), "{rest:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_store_is_not_read_without_resume_or_continue() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    let store = ProbeStore::holding(&setup, &id).await;
    let options = setup.options(store.clone()).build().unwrap();
    let mut messages = query("x", options);
    let init = until_init(&mut messages).await;
    assert_eq!(child_config_dir(&init), setup.caller.path());
    assert_eq!(resume_argument(&init), None);
    assert!(setup.resume_dirs().is_empty());
    let rest: Vec<_> = messages.collect().await;
    assert!(rest.iter().all(Result::is_ok), "{rest:?}");
    assert_eq!(store.reads(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn resuming_a_session_the_store_holds_nothing_for_materializes_nothing() {
    let _serial = SERIAL.lock().await;
    for stored_empty in [false, true] {
        let setup = Setup::new();
        let store = InMemorySessionStore::new();
        let id = uuid::Uuid::new_v4().to_string();
        if stored_empty {
            store.append(&setup.key(&id), &[]).await.unwrap();
            assert_eq!(store.load(&setup.key(&id)).await.unwrap(), Some(Vec::new()));
        } else {
            assert_eq!(store.load(&setup.key(&id)).await.unwrap(), None);
        }
        let options = setup.options(store).resume(id.as_str()).build().unwrap();
        let mut messages = query("x", options);
        let init = until_init(&mut messages).await;
        assert_eq!(
            child_config_dir(&init),
            setup.caller.path(),
            "stored empty {stored_empty}"
        );
        assert_eq!(resume_argument(&init).as_deref(), Some(id.as_str()));
        assert!(
            setup.resume_dirs().is_empty(),
            "stored empty {stored_empty}"
        );
        let rest: Vec<_> = messages.collect().await;
        assert!(rest.iter().all(Result::is_ok), "{rest:?}");
    }
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn a_fifo_in_place_of_the_settings_file_is_skipped_without_blocking() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::with_caller_files(&[]);
    let created = std::process::Command::new("mkfifo")
        .arg(setup.caller.path().join("settings.json"))
        .status()
        .unwrap();
    assert!(created.success());
    let (messages, config, id) = tokio::time::timeout(Duration::from_secs(30), setup.resumed())
        .await
        .expect("the FIFO is not opened");
    assert!(!config.join("settings.json").exists());
    assert!(transcript_file(&setup, &config, &id).is_file());
    let rest: Vec<_> = messages.collect().await;
    assert!(rest.iter().all(Result::is_ok), "{rest:?}");
}

struct ProcessVariable {
    name: &'static str,
    previous: Option<std::ffi::OsString>,
}

impl ProcessVariable {
    fn set(name: &'static str, value: &Path) -> Self {
        let previous = std::env::var_os(name);
        unsafe { std::env::set_var(name, value) }
        Self { name, previous }
    }

    #[cfg(windows)]
    fn unset(name: &'static str) -> Self {
        let previous = std::env::var_os(name);
        unsafe { std::env::remove_var(name) }
        Self { name, previous }
    }
}

const SECURE_STORAGE_VARIABLE: &str = "CLAUDE_SECURESTORAGE_CONFIG_DIR";

/// Resumes a session from a store under the fake CLI and returns the
/// environment the CLI received.
async fn resumed_environment(options: ClaudeAgentOptionsBuilder, setup: &Setup) -> Value {
    let store = InMemorySessionStore::new();
    let id = uuid::Uuid::new_v4().to_string();
    store
        .append(&setup.key(&id), &transcript(&id))
        .await
        .unwrap();
    let options = options
        .session_store(store)
        .resume(id.as_str())
        .build()
        .unwrap();
    let mut messages = query("continue", options);
    let environment = until_init(&mut messages).await["fake_env"].clone();
    let rest: Vec<_> = messages.collect().await;
    assert!(rest.iter().all(Result::is_ok), "{rest:?}");
    environment
}

fn credential_scenario() -> Fake {
    Fake::new(json!({
        "report_env": ["CLAUDE_CONFIG_DIR", SECURE_STORAGE_VARIABLE],
        "auto_reply": true,
        "steps": [
            {"expect": {"type": "user"}},
            {"emit": {"type": "result", "subtype": "success", "duration_ms": 1, "duration_api_ms": 1,
                      "is_error": false, "num_turns": 1, "session_id": "s", "result": "ok"}},
        ],
    }))
}

#[cfg(windows)]
#[tokio::test(flavor = "multi_thread")]
async fn a_windows_store_resume_points_the_credential_store_at_the_home_directory() {
    let _serial = SERIAL.lock().await;
    let _config = ProcessVariable::unset("CLAUDE_CONFIG_DIR");
    let _store = ProcessVariable::unset(SECURE_STORAGE_VARIABLE);
    let setup = Setup::with(credential_scenario(), tempfile::tempdir().unwrap());
    let options = setup.fake.options().cwd(setup.cwd.path());
    let environment = resumed_environment(options, &setup).await;
    assert_eq!(environment[SECURE_STORAGE_VARIABLE], "");
    assert!(environment["CLAUDE_CONFIG_DIR"].is_string());
}

#[cfg(windows)]
#[tokio::test(flavor = "multi_thread")]
async fn a_windows_store_resume_keeps_the_credentials_of_the_config_dir_option() {
    let _serial = SERIAL.lock().await;
    let _store = ProcessVariable::unset(SECURE_STORAGE_VARIABLE);
    let setup = Setup::with(credential_scenario(), caller_config());
    let environment = resumed_environment(setup.without_store(), &setup).await;
    let caller = setup.caller.path().to_string_lossy();
    assert_eq!(environment[SECURE_STORAGE_VARIABLE], caller.as_ref());
    let config = PathBuf::from(environment["CLAUDE_CONFIG_DIR"].as_str().unwrap());
    assert_ne!(config, setup.caller.path());
    assert!(
        config
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("claude-resume-")
    );
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn a_unix_store_resume_adds_no_credential_store_variable() {
    let setup = Setup::with(credential_scenario(), caller_config());
    let environment = resumed_environment(setup.without_store(), &setup).await;
    assert_eq!(environment[SECURE_STORAGE_VARIABLE], Value::Null);
    assert!(environment["CLAUDE_CONFIG_DIR"].is_string());
}

impl Drop for ProcessVariable {
    fn drop(&mut self) {
        match &self.previous {
            Some(previous) => unsafe { std::env::set_var(self.name, previous) },
            None => unsafe { std::env::remove_var(self.name) },
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn settings_are_seeded_from_the_config_dir_of_the_process_environment() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::with_caller_files(&[("settings.json", br#"{"apiKeyHelper":"/from/env"}"#)]);
    let store = InMemorySessionStore::new();
    let id = uuid::Uuid::new_v4().to_string();
    store
        .append(&setup.key(&id), &transcript(&id))
        .await
        .unwrap();
    let options = setup
        .fake
        .options()
        .cwd(setup.cwd.path())
        .session_store(store)
        .resume(id.as_str())
        .build()
        .unwrap();
    assert!(!options.env.contains_key("CLAUDE_CONFIG_DIR"));
    let variable = ProcessVariable::set("CLAUDE_CONFIG_DIR", setup.caller.path());
    let mut messages = query("continue", options);
    let config = child_config_dir(&until_init(&mut messages).await);
    drop(variable);
    assert_ne!(config, setup.caller.path());
    assert!(
        config
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("claude-resume-")
    );
    assert_eq!(
        read_json(&config.join("settings.json")),
        json!({"apiKeyHelper": "/from/env"})
    );
    let rest: Vec<_> = messages.collect().await;
    assert!(rest.iter().all(Result::is_ok), "{rest:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn settings_files_the_caller_does_not_have_are_not_written() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::with_caller_files(&[]);
    let (messages, config, id) = setup.resumed().await;
    for name in ["settings.json", "cowork_settings.json", ".claude.json"] {
        assert!(!config.join(name).exists(), "{name}");
    }
    assert!(transcript_file(&setup, &config, &id).is_file());
    let rest: Vec<_> = messages.collect().await;
    assert!(rest.iter().all(Result::is_ok), "{rest:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn settings_with_a_number_that_overflows_a_float_are_copied_byte_for_byte() {
    let _serial = SERIAL.lock().await;
    let raw: &[u8] = br#"{"enabledPlugins": {"p@m": true}, "threshold": 1e999}"#;
    let setup = Setup::with_caller_files(&[("settings.json", raw)]);
    let (messages, config, _id) = setup.resumed().await;
    assert_eq!(std::fs::read(config.join("settings.json")).unwrap(), raw);
    let rest: Vec<_> = messages.collect().await;
    assert!(rest.iter().all(Result::is_ok), "{rest:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn directories_in_place_of_the_seed_files_are_skipped_and_the_transcript_is_written() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::with_caller_files(&[]);
    let seeds = ["settings.json", ".credentials.json", ".claude.json"];
    for name in seeds {
        std::fs::create_dir(setup.caller.path().join(name)).unwrap();
    }
    let (warnings, _guard) = common::capture::Warnings::install();
    let (messages, config, id) = setup.resumed().await;
    for name in seeds {
        assert!(!config.join(name).exists(), "{name}");
    }
    let skipped = warnings.all();
    for name in ["settings.json", ".claude.json"] {
        assert!(
            skipped.iter().any(|warning| warning.contains("skipping")
                && warning.contains(name)
                && warning.contains("not a regular file")),
            "{name}: {skipped:?}"
        );
    }
    assert!(transcript_file(&setup, &config, &id).is_file());
    let rest: Vec<_> = messages.collect().await;
    assert!(rest.iter().all(Result::is_ok), "{rest:?}");
}

async fn continued_session(setup: &Setup, store: ProbeStore) -> Option<String> {
    let options = setup
        .options(store)
        .continue_conversation(true)
        .build()
        .unwrap();
    let mut messages = query("again", options);
    let init = until_init(&mut messages).await;
    let resumed = resume_argument(&init);
    let config = child_config_dir(&init);
    drop(messages);
    if resumed.is_some() {
        assert_ne!(config, setup.caller.path());
        wait_until_removed(&config).await;
    }
    resumed
}

#[tokio::test(flavor = "multi_thread")]
async fn continue_resumes_the_session_with_the_highest_mtime() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let older = uuid::Uuid::new_v4().to_string();
    let newer = uuid::Uuid::new_v4().to_string();
    let listings = [
        vec![
            SessionStoreListEntry::new(older.as_str(), 1000),
            SessionStoreListEntry::new(newer.as_str(), 2000),
        ],
        vec![
            SessionStoreListEntry::new(newer.as_str(), 2000),
            SessionStoreListEntry::new(older.as_str(), 1000),
        ],
    ];
    for listed in listings {
        let mut store = ProbeStore::holding(&setup, &older).await;
        store
            .inner
            .append(&setup.key(&newer), &transcript(&newer))
            .await
            .unwrap();
        store.listed = Some(listed.clone());
        assert_eq!(
            continued_session(&setup, store).await.as_deref(),
            Some(newer.as_str()),
            "{listed:?}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn continue_with_only_sidechain_sessions_starts_a_fresh_session() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let store = InMemorySessionStore::new();
    let sidechain = uuid::Uuid::new_v4().to_string();
    let mut side = transcript(&sidechain);
    side[0].insert("isSidechain".to_owned(), Value::Bool(true));
    store.append(&setup.key(&sidechain), &side).await.unwrap();
    let options = setup
        .options(store)
        .continue_conversation(true)
        .build()
        .unwrap();
    let mut messages = query("fresh", options);
    let init = until_init(&mut messages).await;
    assert_eq!(child_config_dir(&init), setup.caller.path());
    assert_eq!(resume_argument(&init), None);
    assert!(arguments(&init).contains(&"--continue".to_owned()));
    assert!(setup.resume_dirs().is_empty());
    let rest: Vec<_> = messages.collect().await;
    assert!(rest.iter().all(Result::is_ok), "{rest:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn continue_picks_the_first_listed_of_two_sessions_with_equal_mtimes_every_time() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let first = uuid::Uuid::new_v4().to_string();
    let second = uuid::Uuid::new_v4().to_string();
    let mut store = ProbeStore::holding(&setup, &first).await;
    store
        .inner
        .append(&setup.key(&second), &transcript(&second))
        .await
        .unwrap();
    store.listed = Some(vec![
        SessionStoreListEntry::new(first.as_str(), 5000),
        SessionStoreListEntry::new(second.as_str(), 5000),
    ]);
    let once = continued_session(&setup, store.clone()).await;
    let again = continued_session(&setup, store).await;
    assert_eq!(once.as_deref(), Some(first.as_str()));
    assert_eq!(again, once);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_store_without_list_subkeys_gets_the_main_transcript_only() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let inner = InMemorySessionStore::new();
    let id = uuid::Uuid::new_v4().to_string();
    inner
        .append(&setup.key(&id), &transcript(&id))
        .await
        .unwrap();
    inner
        .append(
            &setup.key(&id).with_subpath("subagents/agent-a1"),
            &[entry(json!({"type": "user", "uuid": "s1"}))],
        )
        .await
        .unwrap();
    let options = setup
        .options(MinimalStore(inner))
        .resume(id.as_str())
        .build()
        .unwrap();
    let mut messages = query("continue", options);
    let config = child_config_dir(&until_init(&mut messages).await);
    assert!(transcript_file(&setup, &config, &id).is_file());
    assert!(
        !config
            .join("projects")
            .join(&setup.project_key)
            .join(&id)
            .exists()
    );
    let rest: Vec<_> = messages.collect().await;
    assert!(rest.iter().all(Result::is_ok), "{rest:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_store_that_implements_list_subkeys_without_declaring_it_gets_its_subagents() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let inner = InMemorySessionStore::new();
    let id = uuid::Uuid::new_v4().to_string();
    inner
        .append(&setup.key(&id), &transcript(&id))
        .await
        .unwrap();
    inner
        .append(
            &setup.key(&id).with_subpath("subagents/agent-a1"),
            &[entry(json!({"type": "user", "uuid": "s1"}))],
        )
        .await
        .unwrap();
    let options = setup
        .options(UndeclaredSubkeysStore(inner))
        .resume(id.as_str())
        .build()
        .unwrap();
    let mut messages = query("continue", options);
    let config = child_config_dir(&until_init(&mut messages).await);
    let subagent = config
        .join("projects")
        .join(&setup.project_key)
        .join(&id)
        .join("subagents")
        .join("agent-a1.jsonl");
    assert!(subagent.is_file(), "{} is missing", subagent.display());
    let rest: Vec<_> = messages.collect().await;
    assert!(rest.iter().all(Result::is_ok), "{rest:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_subpath_with_a_trailing_separator_is_materialized_as_the_subpath_without_it() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let store = InMemorySessionStore::new();
    let id = uuid::Uuid::new_v4().to_string();
    store
        .append(&setup.key(&id), &transcript(&id))
        .await
        .unwrap();
    store
        .append(
            &setup.key(&id).with_subpath("subagents/agent-t/"),
            &[entry(json!({"type": "user", "uuid": "t1"}))],
        )
        .await
        .unwrap();
    let options = setup.options(store).resume(id.as_str()).build().unwrap();
    let mut messages = query("continue", options);
    let config = child_config_dir(&until_init(&mut messages).await);
    let subagents = config
        .join("projects")
        .join(&setup.project_key)
        .join(&id)
        .join("subagents");
    assert!(subagents.join("agent-t.jsonl").is_file());
    assert!(!subagents.join("agent-t").exists());
    let rest: Vec<_> = messages.collect().await;
    assert!(rest.iter().all(Result::is_ok), "{rest:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_slow_list_sessions_fails_continue_with_a_timeout_that_names_it() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    let mut store = ProbeStore::holding(&setup, &id).await;
    store.list_sessions = Some(Fault::Hang);
    let options = setup
        .options(store)
        .continue_conversation(true)
        .load_timeout_ms(100)
        .build()
        .unwrap();
    let error = first_error(options).await;
    assert_eq!(error.kind(), ErrorKind::SessionStore, "{error:?}");
    let message = error.to_string();
    assert!(message.contains("list_sessions"), "{message}");
    assert!(message.contains("timed out after 100 ms"), "{message}");
    assert!(setup.resume_dirs().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn dropping_a_query_or_a_connect_while_subkeys_are_listed_removes_the_directory() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    let mut store = ProbeStore::holding(&setup, &id).await;
    store.list_subkeys = Some(Fault::Hang);
    let options = setup
        .options(store.clone())
        .resume(id.as_str())
        .build()
        .unwrap();

    let mut messages = query("x", options.clone());
    tokio::select! {
        item = messages.next() => panic!("the query went past list_subkeys: {item:?}"),
        () = store.entered.notified() => {}
    }
    let created = store.directories();
    assert_eq!(created.len(), 1);
    assert!(created[0].join(".credentials.json").is_file());
    drop(messages);
    assert!(!created[0].exists());

    let client = ClaudeSdkClient::new(options);
    tokio::select! {
        outcome = client.connect() => panic!("connect went past list_subkeys: {outcome:?}"),
        () = store.entered.notified() => {}
    }
    let created = store.directories();
    assert_eq!(created.len(), 2);
    assert_ne!(created[0], created[1]);
    assert!(!created[1].exists());
    assert!(setup.resume_dirs().is_empty());
    client.disconnect().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_store_load_error_fails_the_resume_with_the_message_of_the_store() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    let mut store = ProbeStore::holding(&setup, &id).await;
    store.load = Some(Fault::Fail("network down"));
    let options = setup.options(store).resume(id.as_str()).build().unwrap();
    let error = first_error(options).await;
    assert_eq!(error.kind(), ErrorKind::SessionStore, "{error:?}");
    let source = std::error::Error::source(&error).map(ToString::to_string);
    assert_eq!(source.as_deref(), Some("network down"), "{error}");
    assert!(setup.resume_dirs().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_list_subkeys_error_fails_the_resume_and_removes_the_directory() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    let mut store = ProbeStore::holding(&setup, &id).await;
    store.list_subkeys = Some(Fault::Fail("boom"));
    let options = setup
        .options(store.clone())
        .resume(id.as_str())
        .build()
        .unwrap();
    let error = first_error(options).await;
    assert_eq!(error.kind(), ErrorKind::SessionStore, "{error:?}");
    let source = std::error::Error::source(&error).map(ToString::to_string);
    assert_eq!(source.as_deref(), Some("boom"), "{error}");
    let created = store.directories();
    assert_eq!(created.len(), 1);
    assert!(!created[0].exists());
    assert!(setup.resume_dirs().is_empty());
}

#[cfg(feature = "testing")]
#[tokio::test]
async fn a_client_over_a_custom_transport_never_reads_the_store_to_resume() {
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    let store = ProbeStore::holding(&setup, &id).await;
    let options = setup
        .options(store.clone())
        .resume(id.as_str())
        .build()
        .unwrap();
    let transport = common::mock::cli();
    let client = ClaudeSdkClient::with_transport(options, transport.clone());
    client.connect().await.unwrap();
    assert_eq!(transport.connect_count(), 1);
    assert_eq!(store.reads(), 0);
    assert!(setup.resume_dirs().is_empty());
    client.disconnect().await.unwrap();
    assert_eq!(store.reads(), 0);
    assert!(store.directories().is_empty());
}

#[cfg(feature = "testing")]
#[tokio::test]
async fn a_query_over_a_custom_transport_never_reads_the_store_to_resume() {
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    let store = ProbeStore::holding(&setup, &id).await;
    let options = setup
        .options(store.clone())
        .resume(id.as_str())
        .build()
        .unwrap();
    let transport = claude_agent_rust_sdk::testing::MockTransport::new();
    transport.fail_connect("spawn failed");
    let mut messages =
        claude_agent_rust_sdk::query_with_transport("hi", options, transport.clone());
    let error = match messages.next().await {
        Some(Err(error)) => error,
        other => panic!("expected an error, got {other:?}"),
    };
    assert!(error.to_string().contains("spawn failed"), "{error}");
    assert!(messages.next().await.is_none());
    assert_eq!(transport.connect_count(), 1);
    assert_eq!(store.reads(), 0);
    assert!(store.directories().is_empty());
    assert!(setup.resume_dirs().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_client_without_a_store_passes_resume_through_to_the_child() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    let client = ClaudeSdkClient::new(setup.without_store().resume(id.as_str()).build().unwrap());
    client.connect().await.unwrap();
    let init = until_init(&mut client.receive_messages()).await;
    assert_eq!(child_config_dir(&init), setup.caller.path());
    assert_eq!(resume_argument(&init).as_deref(), Some(id.as_str()));
    assert!(setup.resume_dirs().is_empty());
    client.disconnect().await.unwrap();
}

#[cfg(windows)]
#[tokio::test(flavor = "multi_thread")]
async fn removing_the_directory_is_retried_while_a_handle_holds_a_file_open() {
    use std::os::windows::fs::OpenOptionsExt;

    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let (messages, config, _id) = setup.resumed().await;
    let held = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .open(config.join("zz-held"))
        .unwrap();
    let draining = tokio::spawn(messages.collect::<Vec<_>>());
    let mut attempted = false;
    for _ in 0..4000 {
        if !config.join("projects").exists() {
            attempted = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(attempted, "no removal was attempted");
    tokio::time::sleep(Duration::from_millis(60)).await;
    assert!(
        config.join("zz-held").exists(),
        "the first removal fails on the file held open"
    );
    drop(held);
    let rest = tokio::time::timeout(Duration::from_secs(30), draining)
        .await
        .expect("the stream ends")
        .unwrap();
    assert!(rest.iter().all(Result::is_ok), "{rest:?}");
    assert!(!config.exists(), "a later attempt removes the directory");
}

#[cfg(windows)]
struct HoldingStore {
    inner: ProbeStore,
    held_for: Duration,
}

#[cfg(windows)]
impl SessionStore for HoldingStore {
    async fn append(
        &self,
        key: &SessionKey,
        entries: &[SessionStoreEntry],
    ) -> Result<(), SessionStoreError> {
        self.inner.append(key, entries).await
    }

    async fn load(
        &self,
        key: &SessionKey,
    ) -> Result<Option<Vec<SessionStoreEntry>>, SessionStoreError> {
        self.inner.load(key).await
    }

    fn capabilities(&self) -> SessionStoreCapabilities {
        self.inner.capabilities()
    }

    async fn list_subkeys(
        &self,
        key: &SessionListSubkeysKey,
    ) -> Result<Vec<String>, SessionStoreError> {
        use std::os::windows::fs::OpenOptionsExt;

        let outcome = self.inner.list_subkeys(key).await;
        for directory in self.inner.directories() {
            let held = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .share_mode(0)
                .open(directory.join("zz-held"))
                .unwrap();
            let held_for = self.held_for;
            std::thread::spawn(move || {
                std::thread::sleep(held_for);
                drop(held);
            });
        }
        outcome
    }
}

#[cfg(windows)]
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_materialization_retries_the_removal_while_a_handle_holds_a_file_open() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    let mut probe = ProbeStore::holding(&setup, &id).await;
    probe.list_subkeys = Some(Fault::Fail("boom"));
    let store = HoldingStore {
        inner: probe.clone(),
        held_for: Duration::from_millis(150),
    };
    let options = setup.options(store).resume(id.as_str()).build().unwrap();
    let error = first_error(options).await;
    let source = std::error::Error::source(&error).map(ToString::to_string);
    assert_eq!(source.as_deref(), Some("boom"), "{error}");
    let created = probe.directories();
    assert_eq!(created.len(), 1);
    tokio::time::sleep(Duration::from_secs(2)).await;
    let left: Vec<_> = std::fs::read_dir(&created[0])
        .map(|entries| entries.flatten().map(|entry| entry.file_name()).collect())
        .unwrap_or_default();
    assert!(
        !created[0].exists(),
        "{} is left behind with {left:?}",
        created[0].display()
    );
    let _ = std::fs::remove_dir_all(&created[0]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_client_whose_cli_fails_to_spawn_removes_the_directory() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    let store = ProbeStore::holding(&setup, &id).await;
    let options = setup
        .options(store.clone())
        .cli_path(missing_cli(&setup))
        .resume(id.as_str())
        .build()
        .unwrap();
    let client = ClaudeSdkClient::new(options);
    let error = client.connect().await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::CliNotFound, "{error:?}");
    let created = store.directories();
    assert_eq!(created.len(), 1, "the session was materialized first");
    assert!(!created[0].exists());
    assert!(setup.resume_dirs().is_empty());
    assert!(
        client
            .query("x")
            .await
            .as_ref()
            .err()
            .is_some_and(Error::is_cli_connection)
    );
    client.disconnect().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_client_whose_initialize_fails_stops_the_child_and_removes_the_directory() {
    let _serial = SERIAL.lock().await;
    let fake = Fake::new(json!({
        "steps": [
            {"expect": {"type": "control_request", "request": {"subtype": "initialize"}}},
            {"control_error": "control timeout"},
        ],
    }));
    let setup = Setup::with(fake, caller_config());
    let cli = renamed_fake();
    let id = uuid::Uuid::new_v4().to_string();
    let store = ProbeStore::holding(&setup, &id).await;
    let options = setup
        .options(store.clone())
        .cli_path(cli.path.as_path())
        .resume(id.as_str())
        .build()
        .unwrap();
    let client = ClaudeSdkClient::new(options);
    let error = client.connect().await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Control, "{error:?}");
    assert!(error.to_string().contains("control timeout"), "{error}");
    assert_eq!(
        common::processes_matching(&cli.name),
        Vec::<String>::new(),
        "the child is stopped"
    );
    let created = store.directories();
    assert_eq!(created.len(), 1, "the session was materialized first");
    assert!(!created[0].exists());
    assert!(setup.resume_dirs().is_empty());
    assert!(
        client
            .query("x")
            .await
            .as_ref()
            .err()
            .is_some_and(Error::is_cli_connection)
    );
    client.disconnect().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn dropping_connect_while_the_store_loads_spawns_nothing_and_leaves_no_directory() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let cli = renamed_fake();
    let id = uuid::Uuid::new_v4().to_string();
    let mut store = ProbeStore::holding(&setup, &id).await;
    store.load = Some(Fault::Hang);
    let options = setup
        .options(store.clone())
        .cli_path(cli.path.as_path())
        .resume(id.as_str())
        .load_timeout_ms(120_000)
        .build()
        .unwrap();
    let client = Arc::new(ClaudeSdkClient::new(options));
    let connecting = tokio::spawn({
        let client = Arc::clone(&client);
        async move { client.connect().await }
    });
    tokio::time::timeout(Duration::from_secs(2), store.entered.notified())
        .await
        .expect("connect reaches the store load");
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(!connecting.is_finished());
    assert_eq!(common::processes_matching(&cli.name), Vec::<String>::new());
    connecting.abort();
    assert!(connecting.await.unwrap_err().is_cancelled());
    assert_eq!(store.reads(), 1);
    assert_eq!(common::processes_matching(&cli.name), Vec::<String>::new());
    assert!(store.directories().is_empty());
    assert!(setup.resume_dirs().is_empty());
    tokio::time::timeout(Duration::from_secs(2), client.disconnect())
        .await
        .expect("disconnect does not hang")
        .unwrap();

    let loading = ProbeStore::holding(&setup, &id).await;
    let spawning = ClaudeSdkClient::new(
        setup
            .options(loading)
            .cli_path(cli.path.as_path())
            .resume(id.as_str())
            .build()
            .unwrap(),
    );
    spawning.connect().await.unwrap();
    assert_eq!(
        common::processes_matching(&cli.name).len(),
        1,
        "a spawned child is visible under this name"
    );
    spawning.disconnect().await.unwrap();
    assert_eq!(common::processes_matching(&cli.name), Vec::<String>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_query_whose_cli_fails_to_spawn_yields_the_error_and_removes_the_directory() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    let store = ProbeStore::holding(&setup, &id).await;
    let options = setup
        .options(store.clone())
        .cli_path(missing_cli(&setup))
        .resume(id.as_str())
        .build()
        .unwrap();
    let mut messages = query("hi", options);
    let error = match messages.next().await {
        Some(Err(error)) => error,
        other => panic!("expected an error, got {other:?}"),
    };
    assert_eq!(error.kind(), ErrorKind::CliNotFound, "{error:?}");
    assert!(messages.next().await.is_none());
    let created = store.directories();
    assert_eq!(created.len(), 1, "the session was materialized first");
    assert!(!created[0].exists());
    assert!(setup.resume_dirs().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_dropped_query_stops_the_child_before_the_directory_is_removed() {
    let _serial = SERIAL.lock().await;
    let fake = Fake::new(json!({
        "report_env": ["CLAUDE_CONFIG_DIR"],
        "auto_reply": true,
        "steps": [{"sleep_ms": 1500}],
    }));
    let setup = Setup::with(fake, caller_config());
    let store = InMemorySessionStore::new();
    let id = uuid::Uuid::new_v4().to_string();
    store
        .append(&setup.key(&id), &transcript(&id))
        .await
        .unwrap();
    let options = setup.options(store).resume(id.as_str()).build().unwrap();
    let mut messages = query("hi", options);
    let init = until_init(&mut messages).await;
    let config = child_config_dir(&init);
    let pid = u32::try_from(init["fake_pid"].as_u64().unwrap()).unwrap();
    assert!(config.is_dir());
    drop(messages);

    let mut existed_while_the_child_ran = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
    loop {
        let removed = !config.exists();
        let running = common::process_exists(pid);
        assert!(
            !(removed && running),
            "the directory was removed while the child was still running"
        );
        if removed {
            break;
        }
        existed_while_the_child_ran |= running;
        assert!(
            tokio::time::Instant::now() < deadline,
            "{} was not removed",
            config.display()
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(
        existed_while_the_child_ran,
        "the directory was still there while the transport closed"
    );
    assert!(!common::process_exists(pid));
}

/// Reads the credentials from the real macOS Keychain through `security`.
///
/// It needs a `Claude Code-credentials` item for `$USER` holding
/// `{"claudeAiOauth":{"accessToken":"ci-access","refreshToken":"ci-refresh"}}`,
/// which the macOS job of `.github/workflows/ci.yml` creates in a
/// throwaway keychain, and none of `CLAUDE_CONFIG_DIR`, `ANTHROPIC_API_KEY`,
/// or `CLAUDE_CODE_OAUTH_TOKEN` in the environment. It is ignored by
/// default so it never reads the Keychain of a developer machine.
#[cfg(target_os = "macos")]
#[tokio::test(flavor = "multi_thread")]
#[ignore = "reads the macOS Keychain; set CLAUDE_AGENT_RUST_SDK_KEYCHAIN=1 and pass --ignored"]
async fn keychain_credentials_are_copied_without_the_refresh_token() {
    assert_eq!(
        std::env::var("CLAUDE_AGENT_RUST_SDK_KEYCHAIN").as_deref(),
        Ok("1"),
        "this test reads the macOS Keychain: create the item described above, set \
         CLAUDE_AGENT_RUST_SDK_KEYCHAIN=1 to confirm it, and pass --ignored"
    );
    let _serial = SERIAL.lock().await;
    for variable in [
        "CLAUDE_CONFIG_DIR",
        "ANTHROPIC_API_KEY",
        "CLAUDE_CODE_OAUTH_TOKEN",
    ] {
        assert!(
            std::env::var(variable).is_err(),
            "{variable} must be unset, or the Keychain is not consulted"
        );
    }
    let setup = Setup::new();
    let store = InMemorySessionStore::new();
    let id = uuid::Uuid::new_v4().to_string();
    store
        .append(&setup.key(&id), &transcript(&id))
        .await
        .unwrap();
    let options = setup
        .fake
        .options()
        .cwd(setup.cwd.path())
        .session_store(store)
        .resume(id.as_str())
        .build()
        .unwrap();
    let mut messages = query("continue", options);
    let init = until_init(&mut messages).await;
    let config = child_config_dir(&init);
    let credentials: Value =
        serde_json::from_str(&std::fs::read_to_string(config.join(".credentials.json")).unwrap())
            .unwrap();
    assert_eq!(
        credentials,
        json!({"claudeAiOauth": {"accessToken": "ci-access"}})
    );
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(config.join(".credentials.json"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    let _: Vec<_> = messages.collect().await;
    wait_until_removed(&config).await;
}

/// Upstream checks that the mirror of a resumed client points at the
/// projects directory of the materialized configuration directory: a
/// transcript frame for a file under it reaches the store under its key.
#[tokio::test(flavor = "multi_thread")]
async fn after_a_resume_the_mirror_maps_files_of_the_materialized_config_dir_to_store_keys() {
    let _serial = SERIAL.lock().await;
    let id = uuid::Uuid::new_v4().to_string();
    let fake = Fake::new(json!({
        "auto_reply": true,
        "steps": [
            {"expect": {"type": "user"}},
            {"emit": {
                "type": "transcript_mirror",
                "filePath": format!("$config_dir/projects/proj/{id}.jsonl"),
                "entries": [{"type": "user", "uuid": "u2", "sessionId": id, "message": {"content": "again"}}],
            }},
            {"emit": {"type": "result", "subtype": "success", "duration_ms": 1, "duration_api_ms": 1,
                      "is_error": false, "num_turns": 1, "session_id": id, "result": "ok"}},
        ],
    }));
    let setup = Setup::with(fake, caller_config());
    let store = InMemorySessionStore::new();
    store
        .append(&setup.key(&id), &transcript(&id))
        .await
        .unwrap();
    let options = setup
        .options(store.clone())
        .resume(id.as_str())
        .build()
        .unwrap();
    let items: Vec<_> = query("continue", options).collect().await;
    assert!(items.iter().all(Result::is_ok), "{items:?}");

    let mirrored = store.get_entries(&SessionKey::new("proj", id.as_str()));
    assert_eq!(mirrored.len(), 1, "{mirrored:?}");
    assert_eq!(mirrored[0]["uuid"], "u2");
    assert!(setup.resume_dirs().is_empty());
}

fn allow_everything() -> claude_agent_rust_sdk::CanUseTool {
    claude_agent_rust_sdk::CanUseTool::new(async |_tool_name, _input, _context| {
        Ok(claude_agent_rust_sdk::PermissionResult::allow())
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn a_permission_callback_next_to_a_prompt_tool_fails_the_connect_after_the_store_is_loaded() {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let id = uuid::Uuid::new_v4().to_string();
    let store = ProbeStore::holding(&setup, &id).await;
    let options = setup
        .options(store.clone())
        .cli_path(missing_cli(&setup))
        .can_use_tool(allow_everything())
        .permission_prompt_tool_name("mcp__approver__ask")
        .resume(id.as_str())
        .build()
        .unwrap();
    let client = ClaudeSdkClient::new(options);
    let error = client.connect().await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Config, "{error:?}");
    let text = error.to_string();
    assert!(
        text.contains("can_use_tool") && text.contains("permission_prompt_tool_name"),
        "{text}"
    );
    assert_eq!(store.loaded(), vec![id.clone()]);

    let created = store.directories();
    assert_eq!(created.len(), 1, "the session was materialized first");
    assert!(!created[0].exists());
    assert!(setup.resume_dirs().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_permission_callback_next_to_a_prompt_tool_fails_the_connect_without_a_store_before_any_cli_starts()
 {
    let _serial = SERIAL.lock().await;
    let setup = Setup::new();
    let options = setup
        .without_store()
        .cli_path(missing_cli(&setup))
        .can_use_tool(allow_everything())
        .permission_prompt_tool_name("mcp__approver__ask")
        .build()
        .unwrap();
    let client = ClaudeSdkClient::new(options);
    let error = client.connect().await.unwrap_err();
    assert_eq!(
        error.kind(),
        ErrorKind::Config,
        "a CLI start would fail with CliNotFound: {error:?}"
    );
    assert!(
        error.to_string().contains("permission_prompt_tool_name"),
        "{error}"
    );
}
