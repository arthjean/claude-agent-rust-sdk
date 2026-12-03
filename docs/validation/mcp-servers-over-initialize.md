# MCP servers over the initialize request, on CLI 2.1.332

Date: 2026-12-03. CLI: 2.1.332, the pinned version (`CLI_VERSION`), native
Linux x64 build installed with
`CLAUDE_CLI_INSTALL_DIR=<scratch dir> bash .github/scripts/install-cli.sh 2.1.332`
(sha256 `a2df1f41bb00250992926420d0063f89b127cb81abdd284dbefb80c50ff1d026`).

This record checks the assumption of US-088 (`tasks/prd-upstream-watch-2026-12.md`)
before the crate sends MCP servers in the initialize request by default:
the pinned CLI reads the servers that request carries, while in-process
(SDK) servers stay on `--mcp-config`.

## Commands

Four ignored tests of `crates/claude-agent-rust-sdk/tests/offline_cli.rs`
drive the CLI frame by frame through `SubprocessTransport`, with a
placeholder API key, `ANTHROPIC_BASE_URL=http://127.0.0.1:9` (a closed
port), and empty home and configuration directories, so nothing reaches the
API:

```text
CLAUDE_AGENT_RUST_SDK_TEST_CLI=<scratch dir>/claude \
  cargo test -p claude-agent-rust-sdk --all-features --test offline_cli -- --ignored
```

The CI job "Real CLI without the API" runs the same command.

## Observed outputs

1. **One stdio server, with `--await-initialize`**
   (`the_pinned_cli_reads_a_stdio_server_from_the_initialize_request`). The
   initialize request carries `"mcpServers":{"probe":{"command":"true"}}`.
   The response holds `"mcp_servers_applied":true`, and `mcp_status` then
   lists `probe` with `"scope":"dynamic"` and `"source":"dynamic"` (status
   `failed`, since `true` exits at once: the server was loaded).
2. **Mixed delivery, the crate's default**
   (`the_pinned_cli_loads_sdk_servers_from_argv_and_others_from_the_initialize_request`).
   A `ClaudeSdkClient` with an in-process server `bridge` and an `http`
   server `remote` with an `Authorization` header, default options.
   `--mcp-config` carries `{"mcpServers":{"bridge":{"type":"sdk","name":"bridge"}}}`;
   the initialize request carries `remote`. The response holds
   `"mcp_servers_applied":true`, and `mcp_status` lists `bridge` and
   `remote` once `bridge` has answered the CLI's MCP handshake. On Linux,
   `/proc/<pid>/cmdline` of the CLI holds `--await-initialize` and not the
   header value.
3. **`mcpServers` as a JSON array**
   (`the_pinned_cli_exits_on_mcp_servers_that_are_not_an_object`). The CLI
   exits without answering, and its stderr holds
   `Error: initialize.mcpServers must be a JSON object of MCP server configs keyed by server name.`
4. **Servers in the request, without `--await-initialize`**
   (`the_pinned_cli_reports_servers_it_did_not_apply_without_await_initialize`).
   The response holds `"mcp_servers_applied":false`, and `mcp_status` lists
   no server.

## Timing of in-process servers in `mcp_status`

`mcp_status` lists an in-process server only once the SDK has answered the
MCP handshake the CLI opens with it over the control channel (`initialize`,
then `notifications/initialized`). Right after `connect` returns, the
pinned CLI may list `remote` alone (observed as `pending` or `failed`);
less than a second later it lists `bridge` as `connected`, with either
delivery. A raw session that leaves the CLI's `mcp_message` requests
unanswered never sees `bridge` listed. The test therefore polls
`mcp_status` until both servers show.

## Verdict

The assumption holds on the pinned CLI: non-SDK servers are read from the
initialize request when `--await-initialize` is on the command line, SDK
entries on `--mcp-config` are still loaded and listed, and the header value
is not on the command line. US-089 makes initialize delivery the default.
