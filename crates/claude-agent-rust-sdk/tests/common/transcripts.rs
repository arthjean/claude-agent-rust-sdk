use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use claude_agent_rust_sdk::project_key_for_directory;
use serde_json::{Value, json};
use tempfile::TempDir;

/// Set on a child process of a test binary to keep the `CLAUDE_CONFIG_DIR`
/// the parent gave it, instead of the shared one.
pub const KEEP_CONFIG_DIR_VARIABLE: &str = "CLAUDE_AGENT_RUST_SDK_TEST_KEEP_CONFIG_DIR";

const SHARED_CONFIG_DIR_PREFIX: &str = "claude-agent-rust-sdk-test-config-";

/// Points `CLAUDE_CONFIG_DIR` at a new directory name of its own, unless
/// [`KEEP_CONFIG_DIR_VARIABLE`] is set.
///
/// [`shared_config_dir_before_main`] runs it before `main`, while the
/// process has a single thread: changing the environment once test threads
/// run could race with a thread reading it.
pub extern "C" fn point_config_dir_at_a_new_directory() {
    if std::env::var_os(KEEP_CONFIG_DIR_VARIABLE).is_some() {
        return;
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let directory = std::env::temp_dir().join(format!(
        "{SHARED_CONFIG_DIR_PREFIX}{}-{nanos}",
        std::process::id()
    ));
    unsafe { std::env::set_var("CLAUDE_CONFIG_DIR", directory) };
}

/// Registers [`point_config_dir_at_a_new_directory`] to run before `main`
/// in the test binary that invokes it, the way C++ static constructors run.
/// Invoke it at the top level of each test file that calls [`config_dir`].
#[allow(unused_macros)]
macro_rules! shared_config_dir_before_main {
    () => {
        #[used]
        #[cfg_attr(
            any(
                target_os = "linux",
                target_os = "android",
                target_os = "freebsd",
                target_os = "netbsd",
                target_os = "openbsd",
                target_os = "dragonfly",
                target_os = "illumos"
            ),
            unsafe(link_section = ".init_array")
        )]
        #[cfg_attr(
            target_vendor = "apple",
            unsafe(link_section = "__DATA,__mod_init_func")
        )]
        #[cfg_attr(windows, unsafe(link_section = ".CRT$XCU"))]
        static SHARED_CONFIG_DIR_BEFORE_MAIN: extern "C" fn() =
            common::transcripts::point_config_dir_at_a_new_directory;
    };
}
#[allow(unused_imports)]
pub(crate) use shared_config_dir_before_main;

/// The config directory shared by the tests of one binary: tests stay
/// independent by working in their own project directory. Created on first
/// use; the environment itself is never changed here.
static CONFIG_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    let directory = PathBuf::from(
        std::env::var_os("CLAUDE_CONFIG_DIR")
            .expect("CLAUDE_CONFIG_DIR is set before main by shared_config_dir_before_main"),
    );
    assert!(
        directory
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(SHARED_CONFIG_DIR_PREFIX)),
        "CLAUDE_CONFIG_DIR is {}, not a shared test directory: invoke \
         common::transcripts::shared_config_dir_before_main!() in this test file",
        directory.display()
    );
    std::fs::create_dir_all(&directory).unwrap();
    directory
});

pub fn config_dir() -> &'static Path {
    &CONFIG_DIR
}

pub fn projects_dir() -> PathBuf {
    config_dir().join("projects")
}

/// A working directory of its own and the project directory the CLI would
/// use for it.
pub struct Project {
    pub cwd: TempDir,
    pub dir: PathBuf,
}

impl Project {
    pub fn new() -> Self {
        let cwd = tempfile::tempdir().unwrap();
        Self::at(cwd)
    }

    pub fn at(cwd: TempDir) -> Self {
        let dir = projects_dir().join(project_key_for_directory(Some(cwd.path())));
        std::fs::create_dir_all(&dir).unwrap();
        Self { cwd, dir }
    }

    pub fn path(&self) -> &Path {
        self.cwd.path()
    }

    pub fn transcript(&self, session_id: &str) -> PathBuf {
        self.dir.join(format!("{session_id}.jsonl"))
    }

    /// Writes a transcript, one JSON value per line.
    pub fn write(&self, session_id: &str, lines: &[Value]) -> PathBuf {
        let path = self.transcript(session_id);
        write_lines(&path, lines);
        path
    }

    /// Writes a transcript the way Python's `json.dumps` writes each line
    /// by default (the upstream fixtures): `", "` and `": "` separators and
    /// every character outside ASCII escaped.
    pub fn write_spaced(&self, session_id: &str, lines: &[Value]) -> PathBuf {
        let path = self.transcript(session_id);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let text: String = lines
            .iter()
            .map(|line| format!("{}\n", python_dumps(line)))
            .collect();
        std::fs::write(&path, text).unwrap();
        path
    }
}

/// `json.dumps(value)` with Python's default arguments.
pub fn python_dumps(value: &Value) -> String {
    match value {
        Value::Object(fields) => {
            let parts: Vec<String> = fields
                .iter()
                .map(|(key, field)| {
                    format!(
                        "{}: {}",
                        python_dumps(&Value::from(key.as_str())),
                        python_dumps(field)
                    )
                })
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(python_dumps).collect();
            format!("[{}]", parts.join(", "))
        }
        Value::String(_) => {
            let mut escaped = String::new();
            for character in value.to_string().chars() {
                if character.is_ascii() {
                    escaped.push(character);
                } else {
                    let mut units = [0_u16; 2];
                    for unit in character.encode_utf16(&mut units) {
                        escaped.push_str(&format!("\\u{unit:04x}"));
                    }
                }
            }
            escaped
        }
        other => other.to_string(),
    }
}

pub fn write_lines(path: &Path, lines: &[Value]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut text = String::new();
    for line in lines {
        text.push_str(&type_first(line));
        text.push('\n');
    }
    std::fs::write(path, text).unwrap();
}

/// Serializes a value on one line with its `type` first, as the CLI writes
/// it.
pub fn type_first(value: &Value) -> String {
    let Value::Object(fields) = value else {
        return value.to_string();
    };
    let mut parts = Vec::new();
    if let Some(kind) = fields.get("type") {
        parts.push(format!("\"type\":{kind}"));
    }
    for (key, field) in fields.iter().filter(|(key, _)| *key != "type") {
        parts.push(format!("{}:{field}", Value::from(key.as_str())));
    }
    format!("{{{}}}", parts.join(","))
}

pub fn read_lines(path: &Path) -> Vec<Value> {
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

pub fn set_mtime(path: &Path, seconds_ago: u64) {
    let file = std::fs::File::options().append(true).open(path).unwrap();
    file.set_modified(SystemTime::now() - Duration::from_secs(seconds_ago))
        .unwrap();
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

pub fn user(uuid: &str, parent: Option<&str>, session_id: &str, content: Value) -> Value {
    json!({
        "type": "user",
        "uuid": uuid,
        "parentUuid": parent,
        "sessionId": session_id,
        "timestamp": "2026-01-15T10:30:00.000Z",
        "message": {"role": "user", "content": content},
    })
}

pub fn assistant(uuid: &str, parent: Option<&str>, session_id: &str, text: &str) -> Value {
    json!({
        "type": "assistant",
        "uuid": uuid,
        "parentUuid": parent,
        "sessionId": session_id,
        "timestamp": "2026-01-15T10:30:01.000Z",
        "message": {"role": "assistant", "id": format!("msg-{uuid}"), "content": [{"type": "text", "text": text}]},
    })
}

/// A short conversation: a prompt, an answer, and optional tail fields.
pub fn conversation(session_id: &str, prompt: &str, tail: Value) -> Vec<Value> {
    let mut lines = vec![
        user("u1", None, session_id, Value::from(prompt)),
        assistant("a1", Some("u1"), session_id, "Hi there!"),
    ];
    if tail.as_object().is_some_and(|fields| !fields.is_empty()) {
        lines.push(tail);
    }
    lines
}

/// A working directory as the SDK resolves it: the real path, without the
/// Windows verbatim prefix.
pub fn canonical(path: &Path) -> String {
    let real = std::fs::canonicalize(path).unwrap();
    let real = real.to_string_lossy();
    real.strip_prefix(r"\\?\").unwrap_or(&real).to_owned()
}

/// Two working directories, `<base>/<210 x>/alpha` and `.../beta`, whose
/// project directory names share the 200-unit prefix and differ only in
/// their hash suffix.
pub struct LongPair {
    pub base: TempDir,
    pub alpha: PathBuf,
    pub beta: PathBuf,
}

impl LongPair {
    pub fn new() -> Self {
        let base = tempfile::tempdir().unwrap();
        let parent = base.path().join("x".repeat(210));
        let (alpha, beta) = (parent.join("alpha"), parent.join("beta"));
        std::fs::create_dir_all(&alpha).unwrap();
        std::fs::create_dir_all(&beta).unwrap();
        let (alpha_key, beta_key) = (
            project_key_for_directory(Some(&alpha)),
            project_key_for_directory(Some(&beta)),
        );
        assert_eq!(alpha_key[..200], beta_key[..200]);
        Self { base, alpha, beta }
    }
}

/// The project directory an older CLI build gives `directory`: the 200-unit
/// prefix of its name and a hash suffix this crate does not compute.
pub fn foreign_project_dir(directory: &Path, suffix: &str) -> PathBuf {
    let key = project_key_for_directory(Some(directory));
    assert!(key.len() > 200);
    let project_dir = projects_dir().join(format!("{}-{suffix}", &key[..200]));
    std::fs::create_dir_all(&project_dir).unwrap();
    project_dir
}

/// Writes a conversation whose first entry records `cwd`, as the CLI
/// writes it, and returns the session id.
pub fn session_recording(project_dir: &Path, cwd: &Path, prompt: &str) -> String {
    let id = new_id();
    let mut lines = conversation(&id, prompt, json!({}));
    lines[0]["cwd"] = Value::from(canonical(cwd));
    write_lines(&project_dir.join(format!("{id}.jsonl")), &lines);
    id
}

/// A subagent transcript of agent `abc`: a prompt, one response that runs
/// `tools` tools in parallel (one assistant entry per call, sharing
/// `message.id`), their results in `result_order`, each naming its own call
/// as parent, and, when `answer_parent` is set, an answer continuing from
/// that entry. The transcript forks at the parallel turn.
pub fn parallel_subagent_transcript(
    session_id: &str,
    tools: usize,
    result_order: &[usize],
    answer_parent: Option<&str>,
) -> Vec<Value> {
    let mut lines = vec![user("prompt", None, session_id, Value::from("read them"))];
    for index in 0..tools {
        let previous = if index == 0 {
            "prompt".to_owned()
        } else {
            format!("call-{}", index - 1)
        };
        lines.push(json!({
            "type": "assistant", "uuid": format!("call-{index}"), "parentUuid": previous,
            "sessionId": session_id, "timestamp": format!("2026-01-01T00:00:01.{index:03}Z"),
            "message": {"id": "msg_parallel", "role": "assistant", "content": [
                {"type": "tool_use", "id": format!("toolu_{index}"), "name": "Read", "input": {}}
            ]},
        }));
    }
    for (position, index) in result_order.iter().enumerate() {
        lines.push(json!({
            "type": "user", "uuid": format!("result-{index}"), "parentUuid": format!("call-{index}"),
            "sessionId": session_id, "timestamp": format!("2026-01-01T00:00:02.{position:03}Z"),
            "message": {"role": "user", "content": [
                {"type": "tool_result", "tool_use_id": format!("toolu_{index}"), "content": "ok"}
            ]},
        }));
    }
    if let Some(parent) = answer_parent {
        lines.push(assistant("answer", Some(parent), session_id, "done"));
    }
    for line in &mut lines {
        line["isSidechain"] = Value::Bool(true);
        line["agentId"] = Value::from("abc");
    }
    lines
}
