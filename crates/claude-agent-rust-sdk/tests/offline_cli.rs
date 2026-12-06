//! The real CLI, without the API.
//!
//! The CLI answers the control protocol and writes its init message before
//! it calls the API, so the handshake, the options that reach the command
//! line, and the init data can be checked against the pinned CLI with no
//! credentials: the CLI runs with a placeholder key, an API base URL on a
//! closed local port, and empty configuration and home directories. No
//! request reaches the API, so a run costs nothing.
//!
//! The tests are ignored because they need the CLI installed. The `Offline
//! CLI` job of `.github/workflows/ci.yml` installs the pinned version and
//! runs them:
//!
//! ```text
//! cargo test -p claude-agent-rust-sdk --all-features --test offline_cli -- --ignored
//! ```
//!
//! `CLAUDE_AGENT_RUST_SDK_TEST_CLI` names the executable when the one found
//! on `PATH` is a launcher that needs the full environment.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use claude_agent_rust_sdk::cli::find_cli;
use claude_agent_rust_sdk::{
    CLI_VERSION, ClaudeAgentOptions, ClaudeAgentOptionsBuilder, ClaudeSdkClient,
    McpRemoteServerConfig, McpServerConfig, McpServersDelivery, McpStdioServerConfig, Message,
    MessageStream, SdkMcpTool, StderrCallback, SubprocessTransport, SystemInitData,
    create_sdk_mcp_server,
};
use futures_util::StreamExt;
use serde_json::{Value, json};

/// How long the CLI may take to start and answer the handshake.
const LIMIT: Duration = Duration::from_secs(60);

/// The options of a session that cannot reach the API, with the
/// directories it writes to.
struct Offline {
    config: tempfile::TempDir,
    home: tempfile::TempDir,
    cwd: tempfile::TempDir,
}

impl Offline {
    fn new() -> Self {
        Self {
            config: tempfile::tempdir().unwrap(),
            home: tempfile::tempdir().unwrap(),
            cwd: tempfile::tempdir().unwrap(),
        }
    }

    fn options(&self) -> ClaudeAgentOptionsBuilder {
        let cli = std::env::var_os("CLAUDE_AGENT_RUST_SDK_TEST_CLI")
            .map_or_else(|| find_cli().unwrap(), PathBuf::from);
        let path = |dir: &tempfile::TempDir| dir.path().to_string_lossy().into_owned();
        ClaudeAgentOptions::builder()
            .cli_path(cli)
            .cwd(self.cwd.path())
            .env_var("HOME", path(&self.home))
            .env_var("USERPROFILE", path(&self.home))
            .env_var("CLAUDE_CONFIG_DIR", path(&self.config))
            .env_var("ANTHROPIC_API_KEY", "sk-ant-placeholder")
            .env_var("ANTHROPIC_BASE_URL", "http://127.0.0.1:9")
            .env_var("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1")
            .env_var("DISABLE_AUTOUPDATER", "1")
    }
}

/// Connects, sends one prompt, and returns the server info and the init
/// data; the session is closed before the CLI gives up on the API.
async fn handshake(options: ClaudeAgentOptions) -> (serde_json::Value, SystemInitData) {
    let client = ClaudeSdkClient::new(options);
    tokio::time::timeout(LIMIT, client.connect())
        .await
        .expect("the CLI answers initialize")
        .unwrap();
    let info = client.server_info().unwrap().expect("server info");
    client
        .query("Reply with the single word OK.")
        .await
        .unwrap();
    let init = tokio::time::timeout(LIMIT, async {
        let mut messages = client.receive_messages();
        while let Some(message) = messages.next().await {
            if let Message::System(system) = message.unwrap()
                && let Some(init) = system.init_data()
            {
                return init;
            }
        }
        panic!("the session ended before its init message");
    })
    .await
    .expect("the CLI writes its init message");
    client.disconnect().await.unwrap();
    (info, init)
}

#[tokio::test]
#[ignore = "runs the real CLI, without the API; pass --ignored"]
async fn the_pinned_cli_answers_the_handshake_and_reports_its_version() {
    let offline = Offline::new();
    let (info, init) = handshake(offline.options().build().unwrap()).await;
    assert!(info["commands"].is_array(), "{info}");
    assert_eq!(init.claude_code_version, CLI_VERSION);
    assert!(!init.tools.is_empty());
}

/// 200,000 characters: more than one argument may hold on Linux and more
/// than a whole Windows command line, so it can only reach the CLI in the
/// initialize request.
#[tokio::test]
#[ignore = "runs the real CLI, without the API; pass --ignored"]
async fn the_pinned_cli_reads_a_system_prompt_too_long_for_the_command_line() {
    let offline = Offline::new();
    let prompt = "Answer briefly. ".repeat(12_500);
    assert_eq!(prompt.len(), 200_000);
    let (info, init) = handshake(offline.options().system_prompt(prompt).build().unwrap()).await;
    assert!(info["commands"].is_array(), "{info}");
    assert_eq!(init.claude_code_version, CLI_VERSION);
}

#[tokio::test]
#[ignore = "runs the real CLI, without the API; pass --ignored"]
async fn options_reach_the_pinned_cli_as_its_init_message_reports_them() {
    let offline = Offline::new();
    let options = offline
        .options()
        .model("claude-sonnet-4-5")
        .tools(claude_agent_rust_sdk::Tools::list(["Read", "Grep"]))
        .permission_mode(claude_agent_rust_sdk::PermissionMode::Plan)
        .build()
        .unwrap();
    let (_, init) = handshake(options).await;
    assert_eq!(init.model, "claude-sonnet-4-5");
    assert_eq!(init.permission_mode, "plan");
    let mut tools = init.tools.clone();
    tools.sort();
    assert_eq!(tools, ["Grep", "Read"]);
    assert_eq!(
        std::fs::canonicalize(&init.cwd).unwrap(),
        std::fs::canonicalize(offline.cwd.path()).unwrap()
    );
}

/// CLI 2.1.335 adds its built-in `claude-code-guide` agent for every
/// entrypoint that is not an SDK it knows (`sdk-ts`, `sdk-py`, `sdk-cli`).
/// With default options the crate sends `sdk-cli`, so a session lists the
/// agents a Python session lists (`docs/validation/entrypoint-labels-2.1.335.md`).
#[tokio::test]
#[ignore = "runs the real CLI, without the API; pass --ignored"]
async fn a_session_with_default_options_lists_no_claude_code_guide_agent() {
    let offline = Offline::new();
    let (_, init) = handshake(offline.options().build().unwrap()).await;
    let agents = init.agents.unwrap_or_default();
    assert!(
        !agents.iter().any(|agent| agent == "claude-code-guide"),
        "the CLI added claude-code-guide under the default label: {agents:?}"
    );
}

/// The `sdk-rs` label, sent through `env`, is unknown to CLI 2.1.335, which
/// treats the session as no SDK and adds `claude-code-guide`. The assertion
/// flips once the CLI knows `sdk-rs` (see `[wire.entrypoint-label]` in
/// `parity/differences.toml`).
#[tokio::test]
#[ignore = "runs the real CLI, without the API; pass --ignored"]
async fn a_session_with_the_sdk_rs_entrypoint_in_env_lists_the_claude_code_guide_agent() {
    let offline = Offline::new();
    let options = offline
        .options()
        .env_var("CLAUDE_CODE_ENTRYPOINT", "sdk-rs")
        .build()
        .unwrap();
    let (_, init) = handshake(options).await;
    let agents = init.agents.unwrap_or_default();
    assert!(
        agents.iter().any(|agent| agent == "claude-code-guide"),
        "the CLI no longer adds claude-code-guide for sdk-rs: {agents:?}"
    );
}

/// A CLI driven frame by frame, below the session layer, so the initialize
/// request can carry what the crate does not send yet.
struct RawSession {
    transport: SubprocessTransport,
    messages: MessageStream,
    stderr: Arc<Mutex<Vec<String>>>,
}

impl RawSession {
    async fn start(options: ClaudeAgentOptionsBuilder) -> Self {
        let stderr = Arc::new(Mutex::new(Vec::new()));
        let lines = Arc::clone(&stderr);
        let options = options
            .stderr(StderrCallback::from_sync(move |line| {
                lines.lock().unwrap().push(line.to_owned());
            }))
            .build()
            .unwrap();
        let transport = SubprocessTransport::new(options);
        transport.connect().await.unwrap();
        let messages = transport.read_messages();
        Self {
            transport,
            messages,
            stderr,
        }
    }

    /// Sends a control request and returns the response, or `None` when the
    /// CLI ends its output first.
    async fn request(&mut self, id: &str, request: Value) -> Option<Value> {
        let frame = json!({"type": "control_request", "request_id": id, "request": request});
        self.transport.write(&format!("{frame}\n")).await.unwrap();
        tokio::time::timeout(LIMIT, async {
            while let Some(message) = self.messages.next().await {
                let Ok(message) = message else {
                    return None;
                };
                if message["type"] == "control_response" && message["response"]["request_id"] == id
                {
                    return Some(message["response"].clone());
                }
            }
            None
        })
        .await
        .expect("the CLI answers or exits")
    }

    /// The names `mcp_status` lists.
    async fn mcp_server_names(&mut self) -> Vec<String> {
        let status = self
            .request("status", json!({"subtype": "mcp_status"}))
            .await
            .expect("the CLI answers mcp_status");
        assert_eq!(status["subtype"], "success", "{status}");
        status["response"]["mcpServers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|server| server["name"].as_str().unwrap().to_owned())
            .collect()
    }

    async fn close(self) {
        self.transport.close().await.unwrap();
    }
}

/// An initialize request that carries MCP server configurations.
fn initialize_with(servers: Value) -> Value {
    json!({"subtype": "initialize", "hooks": null, "mcpServers": servers})
}

/// With `--await-initialize`, the CLI waits for the initialize request
/// before it loads its MCP servers, reads the configurations that request
/// carries, and says so with `mcp_servers_applied`. The server then shows in
/// `mcp_status` with the scope `dynamic`. Recorded in
/// `docs/validation/mcp-servers-over-initialize.md`.
#[tokio::test]
#[ignore = "runs the real CLI, without the API; pass --ignored"]
async fn the_pinned_cli_reads_a_stdio_server_from_the_initialize_request() {
    let offline = Offline::new();
    let mut session =
        RawSession::start(offline.options().extra_arg("await-initialize", None)).await;
    let servers = json!({"probe": {"command": "true"}});
    let response = session
        .request("init", initialize_with(servers))
        .await
        .expect("the CLI answers initialize");
    assert_eq!(response["subtype"], "success", "{response}");
    assert_eq!(
        response["response"]["mcp_servers_applied"], true,
        "{response}"
    );
    assert_eq!(session.mcp_server_names().await, ["probe"]);
    session.close().await;
}

/// The mixed delivery the crate uses by default: an in-process server on
/// `--mcp-config`, an HTTP server with a header in the initialize request.
/// The CLI loads both, and `mcp_status` lists both once the in-process one
/// has answered the CLI's MCP handshake, which takes a moment after the
/// connect returns, hence the polling. Recorded in
/// `docs/validation/mcp-servers-over-initialize.md`.
#[tokio::test]
#[ignore = "runs the real CLI, without the API; pass --ignored"]
async fn the_pinned_cli_loads_sdk_servers_from_argv_and_others_from_the_initialize_request() {
    let offline = Offline::new();
    let secret = format!("Bearer {}", uuid::Uuid::new_v4());
    let options = offline
        .options()
        .mcp_server(
            "remote",
            McpServerConfig::Http(
                McpRemoteServerConfig::new("http://127.0.0.1:9/mcp")
                    .headers([("Authorization", secret.as_str())]),
            ),
        )
        .mcp_server(
            "bridge",
            create_sdk_mcp_server("bridge", None, Vec::<SdkMcpTool>::new()).unwrap(),
        )
        .build()
        .unwrap();
    let client = ClaudeSdkClient::new(options);
    tokio::time::timeout(LIMIT, client.connect())
        .await
        .expect("the CLI answers initialize")
        .unwrap();
    let info = client.server_info().unwrap().expect("server info");
    assert_eq!(info["mcp_servers_applied"], true, "{info}");
    #[cfg(target_os = "linux")]
    {
        let command_line = command_line_of(info["pid"].as_u64().expect("the CLI reports its pid"));
        assert!(
            command_line.contains("--await-initialize"),
            "{command_line}"
        );
        assert!(
            command_line
                .contains(r#"{"mcpServers": {"bridge": {"type": "sdk", "name": "bridge"}}}"#),
            "{command_line}"
        );
        assert!(!command_line.contains(&secret), "{command_line}");
    }
    let names = tokio::time::timeout(LIMIT, async {
        loop {
            let status = client.mcp_status().await.unwrap();
            let mut names: Vec<_> = status
                .mcp_servers
                .into_iter()
                .map(|server| server.name)
                .collect();
            names.sort();
            if names.len() == 2 {
                return names;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .expect("mcp_status lists both servers");
    assert_eq!(names, ["bridge", "remote"]);
    client.disconnect().await.unwrap();
}

#[tokio::test]
#[ignore = "runs the real CLI, without the API; pass --ignored"]
async fn the_pinned_cli_exits_on_mcp_servers_that_are_not_an_object() {
    let offline = Offline::new();
    let mut session =
        RawSession::start(offline.options().extra_arg("await-initialize", None)).await;
    let response = session
        .request("init", initialize_with(json!([{"command": "true"}])))
        .await;
    assert_eq!(response, None, "the CLI answered instead of exiting");
    let stderr = Arc::clone(&session.stderr);
    session.close().await;
    let stderr = stderr.lock().unwrap().join("\n");
    assert!(
        stderr.contains("initialize.mcpServers must be a JSON object"),
        "{stderr}"
    );
}

/// Without `--await-initialize` the CLI has loaded its servers before the
/// request arrives, so it ignores those the request carries and says so.
#[tokio::test]
#[ignore = "runs the real CLI, without the API; pass --ignored"]
async fn the_pinned_cli_reports_servers_it_did_not_apply_without_await_initialize() {
    let offline = Offline::new();
    let mut session = RawSession::start(offline.options()).await;
    let response = session
        .request(
            "init",
            initialize_with(json!({"probe": {"command": "true"}})),
        )
        .await
        .expect("the CLI answers initialize");
    assert_eq!(
        response["response"]["mcp_servers_applied"], false,
        "{response}"
    );
    assert_eq!(session.mcp_server_names().await, Vec::<String>::new());
    session.close().await;
}

/// The arguments of the process `pid`, joined with spaces.
#[cfg(target_os = "linux")]
fn command_line_of(pid: u64) -> String {
    let raw = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap();
    String::from_utf8_lossy(&raw).replace('\0', " ")
}

/// Connects a client with one stdio server whose `env` holds `token`, and
/// returns the names `mcp_status` lists with the command line of the CLI
/// (empty off Linux).
async fn connect_with_a_stdio_server(
    offline: &Offline,
    delivery: Option<McpServersDelivery>,
    token: &str,
) -> (Vec<String>, String) {
    let mut options = offline.options().mcp_server(
        "local",
        McpStdioServerConfig::new("true").env([("API_TOKEN", token)]),
    );
    if let Some(delivery) = delivery {
        options = options.mcp_servers_delivery(delivery);
    }
    let client = ClaudeSdkClient::new(options.build().unwrap());
    tokio::time::timeout(LIMIT, client.connect())
        .await
        .expect("the CLI answers initialize")
        .unwrap();
    let info = client.server_info().unwrap().expect("server info");
    #[cfg(target_os = "linux")]
    let command_line = command_line_of(info["pid"].as_u64().expect("the CLI reports its pid"));
    #[cfg(not(target_os = "linux"))]
    let command_line = {
        let _ = info;
        String::new()
    };
    let status = tokio::time::timeout(LIMIT, client.mcp_status())
        .await
        .expect("the CLI answers mcp_status")
        .unwrap();
    client.disconnect().await.unwrap();
    let names = status
        .mcp_servers
        .into_iter()
        .map(|server| server.name)
        .collect();
    (names, command_line)
}

/// With default options the configuration of a stdio server reaches the
/// pinned CLI in the initialize request: the CLI loads the server, and its
/// `env` value is in no argument of the process. The same server sent with
/// `McpServersDelivery::Argv` shows the value there, so the check would
/// catch it.
#[tokio::test]
#[ignore = "runs the real CLI, without the API; pass --ignored"]
async fn a_stdio_server_reaches_the_pinned_cli_off_the_command_line_by_default() {
    let offline = Offline::new();
    let token = format!("token-{}", uuid::Uuid::new_v4());
    let (names, command_line) = connect_with_a_stdio_server(&offline, None, &token).await;
    assert_eq!(names, ["local"]);
    if cfg!(target_os = "linux") {
        assert!(
            command_line.contains("--await-initialize"),
            "{command_line}"
        );
        assert!(!command_line.contains(&token), "{command_line}");
    }
    let (names, command_line) =
        connect_with_a_stdio_server(&offline, Some(McpServersDelivery::Argv), &token).await;
    assert_eq!(names, ["local"]);
    if cfg!(target_os = "linux") {
        assert!(command_line.contains(&token), "{command_line}");
    }
}
