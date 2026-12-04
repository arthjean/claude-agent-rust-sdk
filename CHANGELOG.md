# Changelog

## Unreleased

### Changed

- Sessions now reach the CLI with `CLAUDE_CODE_ENTRYPOINT=sdk-cli`, the label the CLI gives itself when it runs under an SDK that sets none, instead of `sdk-rs`, which the CLI does not know and treats as no SDK. With `sdk-cli`, CLI 2.1.335 gives a Rust session the agents, client platform, per-model client settings and auto-compact default a Python (`sdk-py`) session gets (`docs/validation/entrypoint-labels-2.1.335.md`). To keep sending `sdk-rs`, set `.env_var("CLAUDE_CODE_ENTRYPOINT", "sdk-rs")`.
- Upstream moved to CLI 2.1.335, the CLI the TypeScript SDK 0.3.335 bundles.
- Option values are bound to their flag in one argument, `--model=m` instead of `--model m`, as the TypeScript SDK sends them, so a value that starts with dashes can never switch on a CLI flag: CLI 2.1.335 scans its raw arguments for flags such as `--ignore-persisted-trust`. Two arguments remain for the fixed `stream-json` values of `--output-format` and `--input-format`, for `--system-prompt` and `--append-system-prompt`, and for `--settings`, `--mcp-config`, `--system-prompt-file` and the extra args, whose value is bound only when it is longer than one character and starts with `-`. An extra arg whose value is a lone `-` is now sent as a separate argument, where 0.3.1 sent `--flag=-`. An empty `tools` list is sent as `--tools=`.
- An enabled sandbox now reaches the CLI with `failIfUnavailable: true` unless the `sandbox` option or the `sandbox` block of the inline settings sets `failIfUnavailable`, as the TypeScript SDK does: a CLI that cannot sandbox commands stops with an error instead of running them unsandboxed. Set `SandboxSettings::extra_field("failIfUnavailable", false)` to keep the old behavior. A JSON `null` in the `sandbox` option is now sent as `null`, where the 0.3.1 entry above said it was dropped, so it replaces the settings' value; a `null` item of a combined deny list is kept after the settings' items. A settings file path combined with the `sandbox` option (from `settings`, or from the `settings` entry of `extra_args` when `settings` is unset) now fails `connect` with an `ErrorKind::Config` error before the CLI starts, without reading the file, where 0.3.1 read the file and merged into its `sandbox` block: put the sandbox block in the settings file, or pass the settings as inline JSON.
- Values on the command line are written as the Python SDK writes them: `--max-budget-usd` as Python's `str(float)` (`1e-05`, `1e+16`, `5.0`, where 0.3.1 wrote `1e-5` and `1e16`), and the JSON of `--json-schema`, `--mcp-config` and a `--settings` merged with the sandbox as `json.dumps` writes it (`", "` and `": "` separators, every character outside printable ASCII escaped as `\uXXXX`). Inline `settings` without a sandbox and `McpServers::Json` text still pass as given. `max_thinking_tokens(0)` with no `thinking` option sends `--thinking=disabled` instead of `--max-thinking-tokens 0`, which an inherited `MAX_THINKING_TOKENS` overrode. A skill name ending in `__*` is refused as a wildcard suffix, as `:*` and ` *` already were.
- A `CLAUDE_AGENT_SDK_VERSION` set in the `env` option now reaches the CLI instead of being replaced by the crate version; an inherited one is still replaced. The CLI now receives `NoDefaultCurrentDirectoryInExePath=1` on every platform, which on Windows stops it and its children from running an executable found in their working directory; an inherited value is replaced, and the `env` option can set another. On Windows, a resume from a session store also sets `CLAUDE_SECURESTORAGE_CONFIG_DIR` to the caller's config directory (or `""`, meaning `~/.claude`), so the CLI keeps reading the caller's credential store from the temporary config directory.
- The CLI's stderr is always piped and read by the crate, so the CLI never holds the program's terminal (a background job under `stty tostop` no longer stops on its first error line). Without a `stderr` callback the text is copied to the program's own stderr as it is read, where 0.3.1 let the CLI inherit it; with one, the callback now receives each line as the CLI wrote it, newline, blank lines and trailing spaces included, as the TypeScript SDK hands its text on, where 0.3.1 trimmed each line and skipped blank ones: trim the text in the callback to keep the old lines. `Error::stderr()` of a process error now holds the last 8 KiB of stderr with or without a callback, where 0.3.1 kept it only with one.
- The message of a `Process` error now ends with `. stderr: ` and the last 2,048 characters of the CLI's stderr, with bearer and basic credentials, API keys, access tokens and JWTs replaced by placeholders as the TypeScript SDK 0.3.335 replaces them, where 0.3.1 left the output out of the text. When the redaction cannot finish within the backtrack limit of its engine, the message quotes nothing. `Error::stderr()` keeps the text as written, and the `stderr` callback still receives it unredacted.
- A CLI older than 2.1.261 that exits on `--await-initialize` now gets the opt-out hint (Claude Code 2.1.326, `McpServersDelivery::Argv`) in its `Process` error without a `stderr` callback; the hint comes before the quoted stderr, in the TypeScript SDK's words.
- The CLI's stdout is read as the TypeScript SDK reads it: a lone carriage return ends a line, as a line feed and a carriage return and line feed do; a line holding a JSON array, string, number or boolean reaches the program as `Message::Unknown` (a `null` line is still skipped, and `parse_message` still refuses a value that is not an object); a line that starts with `{` and does not parse is skipped with a `debug` event instead of ending the session with `JsonDecode`; and a message has no size limit unless `max_buffer_size` is set, where 0.3.1 failed past 1 MiB. A `max_buffer_size` the program sets now counts characters, as the Python SDK does, instead of bytes; a stderr line without a newline is still delivered once it reaches 1 MiB, or `max_buffer_size` when set.
- The warnings the Python SDK prints (a CLI too old to report its version, `verbatim_prompts` on a CLI that ignores it, and the shadowed `can_use_tool` callback) are now also written to the program's stderr when no global default `tracing` subscriber is set; a subscriber set only with `tracing::subscriber::with_default` does not count. The warning about a CLI older or newer than `CLI_VERSION` is removed, as neither the Python nor the TypeScript SDK gives it. The shadowed-callback warning is emitted once per process for each text, as Python's `warnings.warn` shows it, instead of at every connect.

## 0.3.1 - 2026-12-03

Upstream: Python SDK 0.2.188 to 0.2.189, CLI 2.1.332

### Added

- `ToolPermissionContext::extra` holds every key of a `can_use_tool` request the context does not type, with its JSON value, and the value of a typed key of another JSON type, so a permission callback can read `protected_file`, `hook_asked`, and the other keys CLI 2.1.333 and 2.1.334 added. The Python SDK drops them.
- `HookEvent::PreSkillShellCommand`, with `HookInput::PreSkillShellCommand` (`PreSkillShellCommandHookInput`, whose `invoked_by` is a `SkillInvoker`) and `HookSpecificOutput::PreSkillShellCommand` (`PreSkillShellCommandHookSpecificOutput`), for the hook CLI 2.1.332 and newer run before a shell command written in a skill or command. `HookInput::tool_name()` and `tool_input()` read its shell tool. A `deny`, `ask`, or `defer` decision blocks the command, and so does any `updated_input`. `HookSpecificOutput::EVENT_NAMES` lists it, and an input that read as `HookInput::Unknown` with `HookEvent::Unknown("PreSkillShellCommand")` now comes typed. The Python SDK has no such event.
- `docs/migration.md` explains what a Rust session misses because the CLI does not know its `sdk-rs` entrypoint, where a Python session sends `sdk-py`: the per-model client settings from CLI 2.1.331, which have no workaround, and the auto-compact window of about 400,000 tokens from CLI 2.1.334, which `.env_var("CLAUDE_CODE_AUTO_COMPACT_WINDOW", "400000")` or the `autoCompactWindow` setting restores.

### Changed

- MCP servers given as a map now reach the CLI in the initialize request by default, so the `env` of a stdio server and the `headers` of an SSE or HTTP server no longer appear in the CLI's command line, which other users of the machine can read. The new option `mcp_servers_delivery` (`McpServersDelivery::Initialize`, the default, or `McpServersDelivery::Argv`) chooses; `Argv` restores the previous command line, the one the Python SDK sends. Initialize delivery needs Claude Code 2.1.326 or newer: an older CLI fails `connect` with an `Unsupported` error whose message names `McpServersDelivery::Argv`; before 2.1.261 the CLI exits on `--await-initialize`, and the `Process` error names it too when a `stderr` callback captured the CLI's `unknown option '--await-initialize'`. A CLI that answers it did not apply the servers lets the session run, with a warning (`CLAUDE_SDK_MCP_SERVERS_NOT_APPLIED`). In-process servers, `McpServers::Json`, and `McpServers::Path` still use `--mcp-config`. A transport passed to `ClaudeSdkClient::with_transport` or `query_with_transport` gets the servers in the initialize request too: it must start the CLI with `--await-initialize` and answer with `mcp_servers_applied` (a test transport answers `"mcp_servers_applied": true`), or the caller sets `McpServersDelivery::Argv`. The TypeScript SDK made the same change in 0.3.333.
- Upstream moved to Python SDK 0.2.189 and CLI 2.1.332.
- The `keep_alive` lines CLI 2.1.333 and newer write every 30 seconds while they wait on background work with stdin closed no longer reach the application as `Message::Unknown`: the session drops them while routing, as the TypeScript SDK does. An error result followed by such a line and a failing exit still ends with `ResultError`, where the Python SDK raises the process error. `parse_message` still reads a `keep_alive` line as `Message::Unknown`.

### Fixed

- Session operations called with a project path whose sanitized name is over 200 characters no longer reach another project that shares its first 200: a directory named by that prefix under another hash is used only when its transcripts record the path. `list_sessions`, `get_session_info`, `get_session_messages`, the subagent reads, `rename_session`, `tag_session`, `delete_session`, `fork_session`, and `import_session_to_store` all resolve the project this way, and a listing reads every such directory, as the CLI does. The check is that of the upstream branch `fix/long-path-session-dirs`, which keeps only the first directory that passes it; the Python SDK takes the first prefix directory unchecked.
- `get_subagent_messages` and `get_subagent_messages_from_store` return every tool call and result of a subagent turn that ran tools in parallel, instead of one branch of it, as the TypeScript SDK does. `limit` and `offset` count the recovered messages, so a page can start on another message than before. The Python SDK keeps one branch. Ported from the upstream branch `fix/subagent-parallel-tool-reads`.
- The `sandbox` option is merged into the `sandbox` block of the settings instead of replacing it: keys the option leaves unset keep the settings' value, nested objects merge key by key (`ripgrep` and `network.tlsTerminate` are replaced whole), and the deny lists gain the option's items. A `filesystem.disabled: true` or a proxy port of the settings that would undo the option is dropped. With a `sandbox` option and no `settings` option, a `settings` entry of `extra_args` is the base of the merge and is no longer sent as a second `--settings`, which the CLI kept in place of the merged value; an entry that cannot be read as a JSON object now fails `connect` with a `Spawn` error before the CLI starts. With both a `settings` and a `sandbox` option, a `settings` entry of `extra_args` is no longer sent, where it came last and won: move its content into the `settings` option. A `null` in the option, at any depth, is no longer sent. To remove a key or lift a deny entry of the settings, edit the settings themselves. Ported from the upstream branch `fix/merge-sandbox-settings`; the sandbox keys that branch types (`failIfUnavailable`, `filesystem`, `credentials`, `ripgrep`, and others) stay reachable through `SandboxSettings::extra`.
- A permission callback that denies with an empty or blank message now sends the sentence the CLI writes for its own denials (`Permission to use Bash has been denied.` for `Bash`) instead of an empty message the CLI put in an error tool result the API refuses. Ported from the upstream branch `fix/empty-deny-message`.

## 0.3.0 - 2026-11-21

Upstream: Python SDK 0.2.187, CLI 2.1.330

### Added

- `Error::result_error_with_message`, the counterpart of `ResultError(message, data, exit_code)`, for an error result with a message of the caller's choosing.
- `ToolContent::with_mime_type`, which sets the MIME type of an embedded resource. It stays with the content; the CLI still receives the text alone, as upstream sends it.
- `ClaudeSdkClient::options`, the counterpart of `client.options`. `server_info` returns `Ok(None)` while `connect` waits for the initialize response, as upstream returns `None`, instead of a not-connected error.
- `ClaudeSdkClient::scoped`, the counterpart of `async with ClaudeSDKClient()`: it connects, runs an async closure with the client, and waits for the disconnect whether the closure succeeded or failed.
- Constructors for every public message, hook input, and session type that had none: `new()` on the task, mirror error, hook event, generic system, stream, rate limit, and conversation reset messages, `RateLimitInfo`, `DeferredToolUse`, `SessionMessage`, `HookInputBase`, and the ten hook inputs. Each takes the fields upstream requires; the optional ones start empty and are public.
- A CI job that installs the pinned CLI and runs it without credentials (a placeholder key and an API address on a closed local port): the handshake, the options the init message reports, the `sdk-rs` entrypoint agent list, and the project directory names are checked on every push at no API cost (`tests/offline_cli.rs`).
- Examples `tools_option`, `plugin_example`, and `filesystem_agents`, the counterparts of the upstream examples of the same names, and six more scenarios in `interactive_client` (concurrent reading, manual handling, options, tool calls, server info, timeouts), as in the upstream `streaming_mode` example.
- `SystemInitData`, `SystemInitMcpServer`, `SystemInitPlugin`, and `SystemInitPluginError` keep the keys they do not model in a new `extra` field, and write them back on serialization.
- `Message`, every message type, `ContentBlock`, and every block type implement `Serialize` and `Deserialize` in the form of the CLI frame (`MessageOrigin` and `ToolResultContent` too; `UserContent`, `RateLimitInfo`, and `DeferredToolUse` implement `Serialize`). A message read from the CLI serializes back to a value equal to its frame, and deserializing goes through `parse_message`.
- `HookInput::tool_name()` and `HookInput::tool_input()` read the tool of a `PreToolUse`, `PostToolUse`, `PostToolUseFailure`, or `PermissionRequest` input, typed or `Unknown`, so a hook that guards tool calls keeps checking an input whose shape changed. The `hooks` example uses them and denies a call it cannot check.

### Changed

- `continue_conversation` with a session store is checked at connect, as upstream does, by calling `list_sessions`: a store that implements it without declaring it in `capabilities` is accepted, and `build` no longer refuses a store that does not implement it (the connect does, with the same error).
- `ClaudeAgentOptionsBuilder::build` no longer writes `stdio` into `permission_prompt_tool_name` when `can_use_tool` is set: the options come back as written, and the command line adds `--permission-prompt-tool stdio` for the callback, also for a `SubprocessTransport` built by hand. As in upstream, a session now refuses `can_use_tool` next to any `permission_prompt_tool_name`, `stdio` included.
- The warning that `can_use_tool` is shadowed is logged under its own target, `claude_agent_rust_sdk::can_use_tool_shadowed`, with `code = "CLAUDE_SDK_CAN_USE_TOOL_SHADOWED"`, and only once the connect has checked the options, the session store, and the resume, in the order upstream does: a connect refused by any of them logs nothing.
- `create_sdk_mcp_server` refuses with `Error::Config` a typed tool whose argument type cannot be read from a JSON object (`String`, a `Vec`, an enum of unit variants), which failed every call before.
- The `Debug` output of `ClaudeAgentOptions`, `McpStdioServerConfig`, and `McpRemoteServerConfig` prints the keys of `env`, `extra_args`, and `headers` with a placeholder for each value, and inline JSON `settings` as a placeholder, so logging options with `{:?}` no longer leaks API keys or tokens.
- The warning that the CLI is older or newer than the tested version is logged once per process for each CLI path and version, instead of once per session.
- `serde_json/preserve_order` is turned on by the new `preserve-order` feature, on by default, instead of unconditionally: a program that needs sorted `serde_json` maps can turn it off with `default-features = false`. Without it the crate works the same, and the keys of the JSON it writes come out sorted. A build that already set `default-features = false` loses key order until it adds `preserve-order`.
- In-process MCP servers answer as the Python SDK does under `mcp` 2.x, the version `pip install` resolves: the `initialize` result declares no `experimental` capability, an integer `protocolVersion` and a request other than `initialize` or `ping` before the handshake are refused with `-32602`, an unknown method gets `-32601 Method not found` with the method as `data`, a cancelled call gets `-32800`, and results are written with the keys of the MCP schema first, in byte order, without the keys it does not define (annotation keys set with `ToolAnnotations::extra` stay). The differential harness now runs against `mcp` 2.3.0; `docs/parity.md` lists what differs under `mcp` 1.x.
- A hook input with a missing or `null` `session_id`, `transcript_path`, `cwd`, or `tool_use_id` stays typed, with an empty string, instead of becoming `HookInput::Unknown`; an input that still does not match its event is logged at warn level instead of debug.
- Upstream moved to Python SDK 0.2.187 and CLI 2.1.330.

### Fixed

- With a global W3C propagator installed, a span with no trace state no longer sends an empty `TRACESTATE` to the CLI, which the Python SDK never sends.
- Closing a session stops every handler of a control request, including one whose request id a later request reused.
- A hook output that cannot be serialized is answered with an error, never with an empty output that would let the call through.
- A permission request is read in upstream's order: a missing `input` is reported before a missing callback.
- A transcript entry whose `agentId` is `null` is read as written by the same agent as one without the key, as upstream reads both.
- A mirrored transcript entry that is not a JSON object is logged when it is left out, instead of dropped silently; a control response without a request id is logged too.
- The error a CLI process ended with stays typed, so a later write error names it as its source, as upstream raises `from` it.
- The summary contract of the session store conformance suite reads the last listing of a session, as upstream's dictionary does, instead of the first.
- An in-process tool that panics is answered with the message of the panic, as upstream answers an exception with `str(e)`, instead of a fixed text; a control callback that panics is answered the same way.
- A `connect` cancelled during the initialize handshake no longer leaves the client reading as connecting, and a `scoped` call cancelled while its body runs disconnects the client, as leaving `async with` does.
- Closing a session no longer waits out the shutdown grace for a tool the CLI started that is stopped (for example by reading the terminal): the `SIGTERM` to the process group is followed by `SIGCONT`.
- On Linux, a `connect` cancelled while the CLI is being spawned no longer leaves the child running unsupervised: its process group gets `SIGTERM`.
- CLI discovery on Unix asks the system whether the process may execute a candidate (`access(X_OK)`, as `shutil.which` does) instead of reading the execute bits, and an empty `PATH` searches nothing instead of the current directory.
- A store summary whose `created_at` is a float gives that time, cut to the millisecond, instead of none.
- `list_sessions_from_store` fills every slot of a session the store lists twice, as upstream does, instead of the first one only.
- The title of a fork and the cut of a long first prompt strip what Python's `str.strip()` and `str.rstrip()` strip, the separators U+001C to U+001F included.
- A stream from `receive_messages` or `receive_response` checks the connection when first polled, as upstream checks it at the first iteration, so a stream created before `connect` reads the session connected since. The documented errors of `ClaudeSdkClient::query` now name `PromptStream` for a failing input stream.
- A control request whose `request_id` is a number (or any JSON value other than a string) is answered with that same id, as upstream answers it, instead of being ignored.
- `ClaudeSdkClient::disconnect` called during the `initialize` handshake of a `connect` closes the session being opened, so the connect fails at once instead of after the 60-second timeout. Called earlier, while a resume still reads the session store, it waits for the connect and then closes its session.
- On Unix, a program that leaves through `exit` (returning from `main`, `std::process::exit`) with a session still open gives the process group of each CLI `SIGTERM` from an exit hook, as the Python SDK does from `atexit`, instead of leaving it running (on macOS, which has no parent-death signal) or leaving its background processes behind (on Linux).
- A CLI started with the `user` option holds the supplementary groups of that user, from the group database, instead of none when the parent is privileged; the list is cut to the `NGROUPS_MAX` the system allows (16 on macOS).
- A `task_progress` message whose `usage` is not an object fails to parse with `Invalid field in system message: 'usage'`, as any required field of the wrong type does, instead of reading as zero counts.
- An optional message or block field whose value the typed field cannot hold (`api_error_status: "529"`, `errors: ["boom", {"code": 529}]`) keeps the value as sent in `extra` (or `message_extra`), where it was dropped.
- On Unix, the processes left in the group of the CLI when it exits get `SIGTERM`, and `SIGKILL` only 5 s later if they are still running, instead of `SIGKILL` at once, so a server the agent started in the background can clean up.
- In-process MCP tools run in the `tracing` span and the OpenTelemetry context of the caller that connected, as the other callbacks do.
- A prompt stream that panics closes stdin, so the query ends, as upstream closes it when the iterable raises.
- `Error::is_retryable()` is true for an API error result with no HTTP status (`terminal_reason` is `api_error`, such as a stream idle timeout), the case upstream's `ResultError` docs give for a retry.
- A store subpath whose second character is `:` (`1:foo`, not only a letter drive) is refused, as `ntpath.splitdrive` reads a drive, so it cannot name an alternate data stream on Windows.
- The transcript mirror matches frames under the real path of a linked config directory even when its `projects` directory does not exist yet at connect, as `[behavior.mirror-canonical-projects-dir]` states.
- A `CLAUDE_CONFIG_DIR` that is not UTF-8 is used byte for byte, as Python reads it, instead of falling back to `~/.claude`. Without the variable and a home directory, no path relative to the working directory is read: the session functions find nothing, and a connect with a session store or a resume from a store fails with `ErrorKind::Spawn` (`[behavior.no-home-directory]`).
- A resume from a store reads the macOS Keychain only when `CLAUDE_CONFIG_DIR` is unset, as upstream: an empty value set in the process keeps the Keychain out.
- `get_subagent_messages_from_store` checks the agent id only on the direct path, when the store does not list its subkeys, and only for a separator or NUL, as `[behavior.store-agent-id-segment]` states: `.` and `..` name one segment once prefixed with `agent-`.
- A control request whose write never completes (a CLI that stopped reading its stdin) fails with `ErrorKind::ControlTimeout` after its limit instead of waiting forever: the timeout covers the write and the wait (`[behavior.control-timeout-covers-write]`).
- `SubprocessTransport::close` closes stdin even when a write is still blocked on a full pipe after the 5 s it waits for the write lock, as upstream does, so a CLI that reads again within its grace period gets its end of input instead of `SIGTERM`.

## 0.2.0 - 2026-11-20

Upstream: Python SDK 0.2.183 to 0.2.186, CLI 2.1.329

0.2.0 brings the crate to the behavior of the Python Claude Agent SDK 0.2.186 and Claude Code 2.1.329, the versions it is tested against, and reshapes the public API into the one meant to carry on to 1.0. Most programs need a few mechanical edits: read "Breaking changes" first, each entry gives the old code, the new code, and the Python it corresponds to.

### Breaking changes

- **`Error` is an opaque type with a kind.** In 0.1, `Error` was an enum matched by variant. It is now a cheaply cloned struct: `error.kind()` returns an `ErrorKind` (`#[non_exhaustive]`), and the data of a cause is read through accessors: `exit_code()`, `stderr()`, `result()`, `line()`, `data()`, `control_subtype()`, `unsupported_operation()`, `io_kind()`. The former `CliConnection` variant is split by cause into `ErrorKind::Spawn`, `NotConnected`, `ConnectionClosed`, and `Unsupported`, and a failing prompt stream is `ErrorKind::PromptStream`. `is_process()` and `is_cli_connection()` keep the meaning of the Python `except ProcessError` and `except CLIConnectionError` clauses, and the new `is_retryable()` says whether trying again can succeed. Migrate a match on variants to a match on the kind:

  ```rust
  // 0.1
  match error {
      Error::Process { exit_code, .. } => eprintln!("exit {exit_code:?}"),
      Error::CliConnection { .. } => reconnect(),
      other => return Err(other),
  }
  // 0.2
  match error.kind() {
      ErrorKind::Process => eprintln!("exit {:?}", error.exit_code()),
      _ if error.is_cli_connection() => reconnect(),
      _ => return Err(error),
  }
  ```

- **The constructors `Error::cli_connection`, `Error::config`, `Error::control`, and `Error::session_not_found` are gone.** Build the same error with `Error::new(ErrorKind::Config, "..")` and attach a cause with `with_source`; a custom transport or store keeps `Error::io`, `Error::process`, and `Error::session_store`.
- **The text of an `Io` or `SessionStore` error no longer repeats its source.** Read the cause with `std::error::Error::source`, which returns it with its type (an `io::Error` stays an `io::Error`). Code that searched the message for the text of the underlying error should walk the source chain instead.
- **Client methods lost their `get_` prefix.** `ClaudeSdkClient::get_server_info`, `get_mcp_status`, and `get_context_usage` are `server_info`, `mcp_status`, and `context_usage` (Python: `get_server_info()`, `get_mcp_status()`, `get_context_usage()`). `ToolResult::is_error(bool)` is `with_error_flag(bool)`.
- **The session functions take an options struct.** `list_sessions`, `list_sessions_from_store`, `get_session_messages`, `get_subagent_messages`, `get_session_messages_from_store`, `get_subagent_messages_from_store`, `fork_session`, `fork_session_via_store`, and `import_session_to_store` take `ListSessionsOptions`, `SessionMessagesOptions`, `ForkSessionOptions`, or `ImportSessionOptions` in place of their positional optional parameters. The defaults are the Python keyword defaults, so pass only what a Python call passes by keyword:

  ```rust
  // Python: list_sessions(directory=project, limit=10)
  // 0.1
  let sessions = list_sessions(Some(project), Some(10), 0, false);
  // 0.2
  let sessions = list_sessions(ListSessionsOptions::new().directory(project).limit(10));
  ```

- **Variants with fields are `#[non_exhaustive]`.** `PermissionResult::Allow` and `Deny`, `ThinkingConfig::Adaptive` and `Enabled`, and every `ToolContent` variant can no longer be written as struct literals. Build them with their constructors, `PermissionResult::allow()`, `allow_with_input(..)`, `deny(..)`, `deny_and_interrupt(..)`, `.updated_permissions(..)`, `ThinkingConfig::adaptive()`, `ThinkingConfig::enabled(n).display(..)`, `ToolContent::resource_link_parts(..)`, and add `..` to the patterns that match them. A later field is then not a breaking change.
- **`PermissionUpdate::to_wire` returns a `Result`.** It now sends the shape the CLI accepts (upstream #1502): a rule with no `rule_content` leaves `ruleContent` out instead of sending `null`, an unset `destination` is sent as `"session"`, and a missing required field or an `Unknown` kind is an `ErrorKind::Config` error. In 0.1 the CLI rejected the whole `updatedPermissions` list, so the tool call was allowed but no rule was remembered. Callers of `to_wire` add `?`; a permission callback needs no change.
- **The `Unknown` variant of string enums holds an `UnknownValue`.** For `HookEvent`, `PermissionMode`, and the other string enums, `Unknown` now holds a value only the crate builds, from a spelling no known variant has, so two values are equal exactly when their wire spellings are: `HookEvent::from("PreToolUse")` is `HookEvent::PreToolUse`. Build a value from text with `From`, and read the text of an unknown one with `as_str()` instead of matching its `String`.
- **`McpSdkServerInstance` is built only by the crate.** It can no longer wrap an arbitrary value, and `downcast_ref` is gone: make one with `create_sdk_mcp_server` or `McpServerConfig::sdk_rmcp` (Python: `create_sdk_mcp_server`). An in-process server a session cannot serve now fails to build instead of failing at connection.
- **Names returned as `&'static str` are `&str`.** `HookSpecificOutput::hook_event_name` and `McpServerConfig::type_name` borrow from the value, since `HookSpecificOutput::Unknown` and `McpServerConfig::Raw` carry their own name. Copy the text with `.to_owned()` where it must outlive the value.
- **`receive_messages` and `receive_response` end after an error.** As the Python iterator does, the stream of `ClaudeSdkClient` ends after yielding an error, such as a message that cannot be parsed. To read the messages after it, call `receive_messages` again.
- **`usage` is a `Usage`.** `AssistantMessage::usage` and `ResultMessage::usage` keep the JSON the CLI sent and read `input_tokens()`, `output_tokens()`, the two cache counts, and `service_tier()`; `get(key)` reads any other key and `into_value()` gives the JSON back (Python: the `usage` dict).
- **`ResultErrorData` no longer dereferences to the JSON object.** Read a key with `get` and the whole object with `as_map`, as the Rust API guidelines keep `Deref` for smart pointers.
- **`cli::managed_install_dir` is private.** The crate installs no CLI. The directory is still searched, before `PATH`.

### Added

- `Error::is_retryable()` says whether trying again can succeed: a control timeout, a closed connection, an API error result with status 429, 529, or 5xx, a process killed by a signal, an interrupted or timed-out I/O call, or a store that took too long.
- `Error::stderr()` holds the last 8 KiB of the CLI's error output when a `stderr` callback captured it, where it used to hold a placeholder. Neither the text nor the `Debug` form of the error shows it, so logging an error with `{}`, `{:?}`, `unwrap`, or a `main` that returns a `Result` never logs what the CLI wrote to stderr.
- A warning is logged when the CLI reports a version other than `CLI_VERSION`, the one release the crate is tested against: an older CLI exits with an error on an option it does not know.
- `SdkMcpTool::call` runs a tool as the in-process server does and returns the result the model would see, so a tool can be tested without a session. `#[tool]` functions take an optional state before their arguments: a `&S` shared through an `Arc`, or a `Clone` value.
- `McpServerConfig::Raw` passes a server configuration of a kind the crate does not model to the CLI as written, next to in-process servers in the same map, and `ToolAnnotations::extra_field` adds an annotation key the crate does not model.
- The types an application sends keep keys the crate does not model, as upstream passes its dictionaries through: every hook-specific output, `AsyncHookOutput`, `SandboxSettings`, `SandboxNetworkConfig`, and the stdio and remote MCP server configurations have a flattened `extra` map and an `extra_field(key, value)` builder, so a key a newer CLI reads, such as `classifierContext` or `timeout`, can be sent today.
- The types the crate reads keep the keys they do not model in `extra`: `UserMessage`, `AssistantMessage` (and their nested `message` object, in `message_extra`), `ResultMessage`, `StreamEvent`, `RateLimitEvent`, `ConversationResetMessage`, `PermissionUpdate`, the content blocks (`TextBlock`, `ThinkingBlock`, `ToolUseBlock`, `ToolResultBlock`, `ServerToolUseBlock`, `ServerToolResultBlock`), `HookEffort`, `BackgroundTaskSummary`, and `SessionCronSummary`. A permission suggestion sent back to the CLI keeps them.
- `HookSpecificOutput::Unknown` holds the output of a hook event the crate does not model, such as `Setup`, and sends it as written; reading one no longer fails.
- `SessionStore` is implemented for an `Arc` of a store, so a program can keep a handle on the store it passes to the options.
- The crate re-exports `futures_core`, `indexmap`, `schemars`, and, with the `rmcp` feature, `rmcp`. The crate docs list the six crates whose types appear in its public API (with `serde` and `serde_json`) and state that a major release of one of them is a major release of this crate.
- `MockTransport::end_input_count` returns how many times the input was ended.

### Changed

- The pinned upstream moved to Python SDK 0.2.186 and Claude Code 2.1.329.
- JSON keeps its key order end to end, as the Python SDK and the CLI do: the properties of an output schema, the order of MCP servers and subagents, the keys of settings, and every line a fork or a resume from a store writes. The crate enables the `preserve_order` feature of `serde_json`, and since Cargo features add up, every `serde_json::Map` in a program that uses this crate now keeps insertion order too.
- Messages and docs name the product "Claude Code", as upstream does ("Claude Code not found", "Failed to start Claude Code"), and the errors about hooks set to block on failure use upstream's words (`remove on_failure="block" from your hooks`).
- A `ResultError` that replaces the process error after a failed run carries that process error as its `source`, as upstream sets `__cause__`.
- An MCP server status whose configuration carries a key the crate does not model is read as its typed configuration, with the key in `extra`, instead of as `McpServerStatusConfig::Unknown`.
- `import_session_to_store` reads the transcript in blocks of 1 MiB instead of loading it whole.
- An in-process MCP server answers as the Python `mcp` package does: a cancelled call gets the error code `0` instead of `-32800`, invalid parameters get exactly `Invalid request parameters` with an empty `data`, an integer `protocolVersion` is accepted, and a message whose `jsonrpc` is not `"2.0"` or whose `params` is not an object gets a `-32603` error.
- The README, the migration guide, and the parity page state what is measured: a port of 0.2.186, the reviewed differences with upstream, and the upstream unit tests the parity ledger maps. The README says what a resume from a session store does with credentials: it copies the access token of the installed CLI, without its refresh token, into a temporary configuration directory that is removed when the session ends.

### Fixed

- **Permission updates are remembered.** A rule returned by a `can_use_tool` callback is now applied by the CLI (see `PermissionUpdate::to_wire` above). An allow decision whose updates cannot all be sent sends none of them and logs a warning; the tool call is still allowed.
- **Sessions survive output the CLI really writes.** A line that escapes a lone UTF-16 surrogate, which JavaScript writes for a string cut inside an emoji, no longer ends the session: the surrogate becomes U+FFFD. A line nested deeper than 128 levels is read too: up to 512 levels whole, and deeper with each array or object at depth 512 kept as its JSON text. A deep line whose brackets do not pair or close is refused without overflowing the stack.
- **Session history keeps every message.** The session readers, fork, and import read a transcript line with a lone surrogate or deep nesting as the live session does, instead of dropping it and every message before it. A subagent `.meta.json` sidecar with a lone surrogate is read as `json.loads` reads it.
- **Cancelling a call no longer corrupts the session.** Dropping the future of `ClaudeSdkClient::query`, `interrupt`, `set_model`, or any other call, for example under `tokio::time::timeout`, no longer cuts a frame on the standard input of the CLI: every frame goes through one writer task per session, also with a custom transport. A `close` or `flush` dropped while the transcript mirror appends to the store no longer loses the batch being sent.
- **Control requests keep flowing.** Control responses, hooks, and permission requests are served while up to 16 MiB of messages wait unread, so `interrupt()` called from the loop that reads the messages no longer times out after 60 s; past that budget the session stops reading the CLI output until the application catches up. Two control requests that share an id are both answered, as upstream.
- **Failures are reported, not hung.** A control request sent after the CLI died fails with `ErrorKind::ConnectionClosed` (retryable, the process error as its source), as upstream raises `CLIConnectionError`. A panic in the task that reads the CLI output fails the pending control requests at once and ends the stream with `ErrorKind::ConnectionClosed`. A read error on the CLI output ends the session with `ErrorKind::Io`, as upstream raises it. `Error::is_retryable()` is true for a CLI killed by a signal (exit code `-9` for `SIGKILL` on Unix).
- **Session stores.** A store whose `append` panics no longer stops the session: the panic counts as a failed append, is retried, and is reported as a `mirror_error` message. The store functions, resume, and the conformance suite call an optional store method a store implements even when `capabilities()` does not declare it (before, `delete_session_via_store` returned without deleting and a resume skipped subagent transcripts). The conformance suite counts a summary a store lists twice once. `import_session_to_store` fails with `ErrorKind::Io` when a subagent's `.meta.json` exists but cannot be read.
- **Resume from a store.** The temporary configuration directory is created readable by its owner only (0700) on Unix, as upstream, since it holds the access token. On macOS the Keychain credentials are found for a process started without `USER` or `LOGNAME`, such as a launchd daemon. A subagent subkey that ends with a separator writes to the same transcript as the subkey without it.
- **Paths and process.** `project_key_for_directory`, `file_path_to_session_key`, and the store readers resolve `.` and `..` as upstream, give an empty directory the key of the current directory, and compare the projects directory without regard to case on Windows. With `PATH` unset, the CLI is searched in the system search path (`confstr(_CS_PATH)`, else `/bin:/usr/bin`) on Unix, as `shutil.which` does. An empty `cwd` is treated as unset. A `SubprocessTransport` connects again after `close`. When a program returns from `main` with a session open, the CLI process group gets `SIGTERM` on Unix, as upstream sends at interpreter exit, so the CLI writes the end of its transcript. The 5-second limits on `git worktree list` and the macOS Keychain read hold when the command leaves a process that keeps its output open.
- **The async runtime is never blocked.** `connect`, a resume from a store, and `import_session_to_store` run file access, the Keychain read, and the user lookup on the blocking pool, so a `current_thread` runtime keeps its other tasks and timers going.
- **In-process MCP tools.**
  - `SdkMcpTool::raw` lists every schema with `"type": "object"`: a schema with no `type`, such as `{}`, gets it, and one with another `type` is an `ErrorKind::Config` error. Claude Code 2.1.329 drops every tool of a server when one tool lists a schema without it, and reports the server connected with no error.
  - A typed tool whose arguments are an enum lists every field of every variant in one object schema, with the tag first and the doc comment of each variant in the tag's description, instead of an object with no property.
  - A typed tool reads its arguments as sent first and turns integral floats into integers only when that fails, and only through the alternatives of an `anyOf` or `oneOf` that state every key, so an untagged enum keeps the variant the arguments describe.
  - A typed tool of no arguments can take `()` or a unit struct and receives the call whatever keys the model sends, as upstream hands a tool of schema `{}` any keys.
  - When the CLI cancels the control request of a tool call, the tool runs to its end and its JSON-RPC id stays reserved until it answers, as upstream; `notifications/cancelled` and closing the session still stop it. A request with a float id (`2.0`) sent to an `rmcp` server is acknowledged as a notification.
  - Tools are listed with their description even when empty and with `annotations: {}` when no hint is set. `tools/call` arguments that are not an object and an incomplete `initialize` are `-32602` errors. Tool arguments are not checked against `format` for JSON Schema drafts 4, 6, and 7, as upstream validates without a format checker.
  - `#[tool]` compiles when the state argument has the name of the function, names a tool `type` for `fn r#type`, keeps the relative indentation of its doc comment, takes `crate = "..."`, and says when a doc attribute it cannot read (such as one built with `include_str!`) is why a description is missing.
- **Messages and hooks.**
  - A user message with a `thinking`, `server_tool_use`, or `advisor_tool_result` block no longer fails to parse; any block other than text, tool use, and tool result is kept as `ContentBlock::Unknown`.
  - A hook input without `tool_response`, with a fractional `duration_ms`, or with `effort` as a bare string stays typed instead of becoming `HookInput::Unknown`. `hook_on_failure_supported` in the answer to `initialize` is read as Python's `if` reads it.
  - A `task_notification` whose `usage` is not an object reads `usage` as absent. The `mcp_status` and `context_usage` responses read a fractional, negative, or `null` count and a `null` string instead of failing the call. An MCP server status written back with `serde` keeps the `"type": "stdio"` key the CLI sent.
  - An unknown hook callback id that is not a string is named in the error answer (`No hook callback found for ID: 7`).
- **Sessions on disk.** `fork_session` ends on a transcript whose `progress` entries name each other as parents, where it looped forever (upstream has the same defect). `rename_session`, `tag_session`, the reading of a first prompt, and the framing of CLI output strip what Python's `str.strip()` strips, the separators U+001C to U+001F included.
- **Configuration and tracing.** `CLAUDE_CODE_STREAM_CLOSE_TIMEOUT` is read like Python's `int()`, so `120_000` gives two minutes; a value `int()` rejects keeps the 60 s default with a warning. Permission callbacks, hooks, in-process MCP tools, session stores, and the stderr callback run in the `tracing` span and, with `otel`, the OpenTelemetry context current when the session connected; without a global propagator, `otel` hands the CLI the W3C trace context and baggage, following `OTEL_PROPAGATORS`, as the Python SDK does.

## 0.1.0 - 2026-11-18

Upstream: Python SDK 0.2.182, CLI 2.1.325

### Added

- The first release of `claude-agent-rust-sdk`, a Rust port of the Python Claude Agent SDK that runs the Claude Code CLI as a child process and speaks its JSON control protocol over stdio.
- One-shot queries with `query`, and multi-turn sessions with `ClaudeSdkClient`: interrupts, prompt streams, model and permission changes, and typed messages that keep unknown wire data instead of dropping it.
- Hooks, tool-permission callbacks, subagent definitions, system prompt variants, budget limits, partial message streaming, and the CLI's error output through a callback.
- Tools served from your process, written by hand, with the `#[tool]` attribute (feature `macros`), or with an `rmcp` server (feature `rmcp`), with tool arguments validated against their JSON Schema (feature `jsonschema`, on by default).
- Session listing, reading, renaming, tagging, forking, and deletion on the CLI's own disk format, and session stores that resume a conversation from your own storage.
- OpenTelemetry trace propagation into the CLI (feature `otel`), and a scriptable transport for your own tests (feature `testing`, outside the compatibility promise).
- Linux, macOS, and Windows support, with the child process placed in its own process group or Job Object.
- Requirements: Rust 1.88 or newer with tokio, and the Claude Code CLI 2.0.0 or newer installed on the machine (the crate does not bundle it). This release is tested against CLI 2.1.325.
- Dual license `MIT OR Apache-2.0`. The `#[tool]` attribute ships in `claude-agent-rust-sdk-macros` at the same version; enable it through the `macros` feature rather than depending on that crate directly.
- Published by the release workflow through crates.io trusted publishing, with no stored registry token. The `.crate` archives attached to the GitHub Release carry a build attestation that `gh attestation verify` checks, as `RELEASING.md` shows.

## 0.1.0-rc.2 - 2026-11-18

Upstream: Python SDK 0.2.182, CLI 2.1.325

### Changed

- Published by the release workflow through crates.io trusted publishing, with no stored registry token. The `.crate` archives attached to the GitHub Release carry a build attestation that `gh attestation verify` checks, as `RELEASING.md` shows.

## 0.1.0-rc.1 - 2026-11-18

Upstream: Python SDK 0.2.182, CLI 2.1.325

### Added

- The first release of `claude-agent-rust-sdk`, a Rust port of the Python Claude Agent SDK that runs the Claude Code CLI as a child process and speaks its JSON control protocol over stdio.
- One-shot queries with `query`, and multi-turn sessions with `ClaudeSdkClient`: interrupts, prompt streams, model and permission changes, and typed messages that keep unknown wire data instead of dropping it.
- Hooks, tool-permission callbacks, subagent definitions, system prompt variants, budget limits, partial message streaming, and the CLI's error output through a callback.
- Tools served from your process, written by hand, with the `#[tool]` attribute (feature `macros`), or with an `rmcp` server (feature `rmcp`), with tool arguments validated against their JSON Schema (feature `jsonschema`, on by default).
- Session listing, reading, renaming, tagging, forking, and deletion on the CLI's own disk format, and session stores that resume a conversation from your own storage.
- OpenTelemetry trace propagation into the CLI (feature `otel`), and a scriptable transport for your own tests (feature `testing`, outside the compatibility promise).
- Linux, macOS, and Windows support, with the child process placed in its own process group or Job Object.
- Requirements: Rust 1.88 or newer with tokio, and the Claude Code CLI 2.0.0 or newer installed on the machine (the crate does not bundle it). This release is tested against CLI 2.1.325.
- Dual license `MIT OR Apache-2.0`. The `#[tool]` attribute ships in `claude-agent-rust-sdk-macros` at the same version; enable it through the `macros` feature rather than depending on that crate directly.
- This is a release candidate. Add it with an explicit version: `cargo add claude-agent-rust-sdk@0.1.0-rc.1`.
