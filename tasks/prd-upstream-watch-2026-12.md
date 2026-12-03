[PRD]
# PRD: Port the upstream evolutions of the 2026-12-02 watch (`claude-agent-rust-sdk`)

## Changelog

| Version | Date | Author | Summary |
|---------|------|--------|---------|
| 1.0 | 2026-12-02 | Arthur Jean | Initial draft, from the upstream watch of 2026-12-02 |
| 1.1 | 2026-12-03 | Arthur Jean | US-088 validated on CLI 2.1.332: the mixed delivery works, and `mcp_status` lists the in-process server once it has answered the CLI's MCP handshake (docs/validation/mcp-servers-over-initialize.md). `Initialize` stays the default |

## Problem Statement

The upstream watch of 2026-12-02 compared this crate (0.3.0, commit `085c16a`, pinned to Python SDK v0.2.187 and CLI 2.1.330) with Python SDK `main` (`c34ea6b`, tag v0.2.189 plus two commits), CLI 2.1.331 to 2.1.334, the TypeScript SDK 0.3.330 to 0.3.334, and the unmerged upstream branches. Python `main` changed no code: `cargo xtask upstream-diff` reports `verdict: cli-only` toward both `v0.2.189` and `c34ea6b`. The work comes from elsewhere, and it hurts three groups.

1. **A Rust application developer hits four defects that Python shares and that unmerged upstream branches fix.**
   - A project path longer than 200 characters can resolve to another project's session directory. `list_sessions` then lists that project's sessions, and `delete_session` can delete its transcript (`src/sessions/paths.rs:188`).
   - The `sandbox` option replaces the whole `sandbox` block of `settings`. A restriction the caller wrote, such as `allowUnsandboxedCommands: false`, never reaches the CLI (`src/transport/command.rs:373`). A `settings` value passed through `extra_args` goes out as a second `--settings` and wins, because the CLI keeps only the last one.
   - `get_subagent_messages` follows one branch of a transcript whose turn ran tools in parallel, and loses the other calls and results (`src/sessions/chain.rs:465`).
   - A deny with an empty or blank message is sent as is (`src/control/handlers.rs:207`). The CLI turns it into an error tool result with empty content, which upstream reports the API refuses.
2. **A Rust application developer loses data or gets noise from the CLI that ships today.**
   - Since 2.1.333 the CLI writes `{"type":"keep_alive"}` every 30 seconds once stdin is closed and background work remains. Each line reaches the application as `Message::Unknown`.
   - Fields the CLI added to permission requests in 2.1.333 and 2.1.334 (`hook_asked`, `protected_file`, and others) are dropped, as are four older ones. `ToolPermissionContext` has no `extra` field, against the invariant that unknown wire data is kept.
   - The hook event `PreSkillShellCommand` (2.1.332) is usable only through `Unknown` variants.
   - MCP server configurations, whose `env` and `headers` often hold secrets, travel on the CLI's command line, which other users of the machine can read. The TypeScript SDK moved them to the initialize request by default in 0.3.333.
3. **The maintainer has a live suite and a ledger that fell out of date.**
   - Three end-to-end tests use `claude-sonnet-4-5`, which the CLI's retirement table marks retired on 2026-11-30 (`tests/e2e/include_partial_messages.rs:8`).
   - The pin is two upstream releases behind.
   - `[wire.entrypoint-label]` describes CLI 2.1.329, while two new CLI switches (2.1.331 and 2.1.334) now leave the `sdk-rs` entrypoint out.

**Why now:** the retired model is expected to make the next paid end-to-end run fail (see Assumptions). `keep_alive` lines already reach every Rust user who runs CLI 2.1.333 or newer, whenever stdin is closed while background work remains. The four upstream fixes are written and reviewed but unmerged, so their rules can be ported exactly now, and the recorded differences can be removed when upstream merges them.

## Overview

This PRD turns the watch into five epics, delivered in this order:

- **EP-016** keeps the pin, the live suite and the entrypoint record current.
- **EP-017** makes session reads agree with the CLI.
- **EP-018** fixes the settings and permission answers the CLI receives.
- **EP-019** keeps what the new CLI sends.
- **EP-020** moves MCP server secrets off the command line.

Identifiers continue the numbering of `tasks/prd-distribution-release.md`, which ends at EP-015 and US-075.

**Python reference.** Every epic and story carries a Python reference block, as `tasks/prd-parity-hardening.md` does. The root is `/home/arthur/dev/claude-agent-sdk-python`.
- `main:<path>:<lines>` is commit `c34ea6b`, whose code is identical to tag `v0.2.187`, the pin. `v0.2.189:<path>:<lines>` is that tag (`6c1b03f`).
- `origin/<branch>@<sha>:<path>:<lines>` is the tip of an unmerged branch. Branches were cut from older tags, so their line numbers differ from `main`.
- Where Python has no counterpart, the block says so. It then cites the TypeScript SDK or the CLI bundle instead:
  - **TypeScript SDK:** npm `@anthropic-ai/claude-agent-sdk`, whose version 0.3.N ships with CLI 2.1.N. `npm/0.3.334/package/sdk.mjs` means `package/sdk.mjs` in the tarball of `npm pack @anthropic-ai/claude-agent-sdk@0.3.334 --ignore-scripts`.
  - **CLI bundle:** `~/.local/share/claude/versions/<version>`. A version missing there is installed with `CLAUDE_CLI_INSTALL_DIR=<scratch dir> bash .github/scripts/install-cli.sh <version>`. Bundles are Bun builds, so their function names (`oLe`, `ce`) change between versions; search them with `LC_ALL=C grep -a`.

**Key decisions** (detailed under Technical Decisions):

- **Port the four unmerged upstream fixes now**, with their rules copied exactly. Each port is a recorded deliberate difference that disappears when upstream merges the same rule.
- **Verify a long-path project directory as the CLI does,** by the working directory its transcripts record. Read the transcripts with the branch's rules, and return every verified directory as the CLI does.
- **Drop `keep_alive` before the error-result bookkeeping,** as the TypeScript SDK does.
- **Deliver MCP servers in the initialize request by default.** An `Argv` opt-out keeps the old behavior. A CLI too old for the new delivery is refused with a message that names the opt-out. A validation story runs first against the pinned CLI.
- **Keep `sdk-rs`** (the owner's decision of 2026-11-21) and record the new switches it misses.

Changes land under `## Unreleased` in `CHANGELOG.md`. EP-020 changes a default, so the next release is a minor version. The release itself is the owner's.

## Goals

| Goal | Baseline (2026-12-02) | Target | How measured |
|------|----------------------|--------|--------------|
| Defects shared with Python that the watch found, still open | 4 | 0 | The alpha/beta tests of US-080, the three-call test of US-081, the merge tests of US-082 and US-083, and the blank-deny tests of US-084 pass |
| Untyped keys of a `can_use_tool` request that the callback cannot read | every one, 13 observed (US-086) | 0 | US-086's test with the 2.1.333 and 2.1.334 keys |
| MCP server `env` and `headers` on the CLI command line with default options and `McpServers::Map` | yes | no | US-091's offline test reads the CLI process arguments |
| End-to-end tests that name a retired model | 3 | 0 | `grep -r claude-sonnet-4-5 crates/claude-agent-rust-sdk/tests/e2e` finds nothing |

## Target Users

### Rust application developer
- **Role:** builds an agent service on the crate, including code ported from the Python SDK with `docs/migration.md`.
- **Pain points:**
  - Sessions of a deep project directory are listed or deleted under the wrong project.
  - Sandbox restrictions written in a settings file are silently dropped.
  - Subagent reads lose tool calls.
  - Unknown frames appear every 30 seconds.
  - Permission context is lost.
  - MCP server tokens are visible in `ps`.
- **Workarounds today:** keep project paths under 200 sanitized characters; repeat settings restrictions in the `sandbox` option; read subagent transcripts by hand; ignore `Message::Unknown`; always write a deny message; pass MCP servers as `McpServers::Path` to a file only the user can read.
- **Success looks like:** the crate reads what the CLI writes, sends what the caller wrote, and keeps secrets off the command line by default.

### SDK maintainer
- **Role:** keeps the crate aligned with upstream (today: the owner).
- **Pain points:** a paid end-to-end run that fails on a retired model, a pin two releases behind, and a ledger entry that describes an old CLI.
- **Workarounds today:** editing the e2e model by hand before a run; reading the CLI bundles to learn what changed.
- **Success looks like:** the pin and the ledger describe the current CLI, and every new difference from Python names its upstream source.

## Research Findings

- **Upstream Python changed no code since the pin.** `cargo xtask upstream-diff --upstream <clone at v0.2.187> v0.2.189` and the same toward `origin/main` (`c34ea6b`) both report `verdict: cli-only`, with every count at zero. The only changes are `pyproject.toml`, `_version.py` and `_cli_version.py`.
- **Four of eleven recent upstream branches fix defects that Rust shares:** `fix/long-path-session-dirs` (`ef7e096`), `fix/merge-sandbox-settings` (`2d18c32`), `fix/subagent-parallel-tool-reads` (`ace61b6`) and `fix/empty-deny-message` (`5446296`). Three branches thought open are already merged and ported: #1502, #1331, and the e2e change of #1380. `fix/version-probe-user` patches code that #1483 removed.
- **CLI protocol additions,** read in the binaries and recounted for 2.1.330 to 2.1.334:
  - `PreSkillShellCommand` arrives in 2.1.332.
  - The host-probe `keep_alive` and the `can_use_tool` fields `hook_asked`, `hook_ask_reason`, `held_by_session_service`, `managed_rules_only`, `plan_floor_ask_only` and `ask_only_false_cause` arrive in 2.1.333.
  - `ask_rule_source`, `command_reason` and `protected_file` arrive in 2.1.334.
- **The official changelog** (https://github.com/anthropics/claude-code/blob/main/CHANGELOG.md) confirms two changes:
  - 2.1.333: "Changed SDK sessions to end background commands, monitors and wakeups once the host is gone ...; `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0` opts out; stream-json adds `keep_alive` lines".
  - 2.1.334: "Changed auto-compact's per-model auto setting to near 400K ..., `-p` and SDK runs too".
- **The TypeScript SDK drops `keep_alive` before its error-result bookkeeping.** In `0.3.334/package/sdk.mjs` the line `else if(e.type==="keep_alive"){...continue}` comes before the block that sets `lastErrorResultText`.
- **Initialize delivery of MCP servers** (TS 0.3.334 `sdk.mjs`):
  - Servers with `type==="sdk"` and an `instance` stay in-process. Every other server goes into `mcpServers` of the initialize request.
  - `--await-initialize` is added and `--mcp-config` is dropped only when at least one non-SDK server exists.
  - A response without `mcp_servers_applied` ends the session ("too old to read MCP servers over stdin ... 2.1.326 or newer").
  - `false` only warns (`CLAUDE_SDK_MCP_SERVERS_NOT_APPLIED`).
  - The default flipped from `argv` to `initialize` in 0.3.333, after a deprecation warning in 0.3.330 to 0.3.332.
  - `sdk.d.ts` gives the version boundaries. In 0.3.330 to 0.3.332, the `mcpServersDelivery` documentation says an older CLI "exits at startup with an unknown-option error (before 2.1.261), or has its session ended by this SDK with an error naming this option". In 0.3.334 it says "Requires Claude Code 2.1.326 or newer", and the plugin-delivery documentation keeps "Requires Claude Code 2.1.261 or newer ...; an older binary exits at startup with an unknown-option error" for the same `--await-initialize` flag.
- **Offline probe on CLI 2.1.334** (placeholder key, closed API port, empty configuration):
  - An initialize carrying `{"probe":{"type":"stdio","command":"true"}}` with `--await-initialize` answered `mcp_servers_applied: true`.
  - `mcp_status` then listed `probe` with scope `dynamic`.
  - No API request was made.
- **The CLI's long-path lookup in 2.1.334** (`oLe`, `cun`, `ce`):
  - Returns the exact directory plus every directory with the 200-character prefix whose `.jsonl` files record the path.
  - Reads the last `relocatedCwd` of a `relocated` line in the 64 KiB tail, otherwise the first top-level string `cwd` of a line in the 64 KiB head.
  - Compares the sanitized forms, ignoring case only on Windows (the Linux binary hard-codes case-sensitive; the TS SDK uses `process.platform==="win32"`).
- **The CLI accepts any string as a deny message** (`behavior:x("deny"),message:o()` in 2.1.334). For its own refusals it writes `Permission to use ${name} has been denied.`
- **Retired model:** the CLI 2.1.334 retirement table has `"claude-sonnet-4-5":{... firstParty:"November 30, 2026" ...}` with no `remappedTo`. The CLI warns and does not refuse. The API refusal is inferred.
- **The entrypoint is still unknown to the CLI,** and two new allow-lists leave it out:
  - `sdk-rs` occurs 0 times in all five binaries.
  - From 2.1.331, per-model client settings apply only to `cli`, `sdk-cli`, `sdk-py`, `sdk-ts`, `claude-vscode`, `claude-desktop` and `claude-desktop-3p`.
  - From 2.1.334, the 400,000-token auto-compact default applies only to `cli`, `claude-code-github-action`, the desktop labels, `claude-vscode`, `sdk-cli`, `sdk-py` and `sdk-ts`.
  - The effect could not be triggered offline: an offline probe on 2.1.334 (closed API port, telemetry off) gave `get_context_usage` an `autoCompactThreshold` of 967000 for both `sdk-py` and `sdk-rs`, because the 400K default depends on a server rollout.

*Report for the owner: https://claude.ai/artifact/B1r9yYxhktGrr8WGYso68P (French). No web research beyond the CLI changelog was needed. The macOS and Windows CLI binaries were not inspected.*

## Assumptions & Constraints

### Assumptions (to validate)
- **The pinned CLI reads non-SDK MCP servers from the initialize request** while SDK entries stay on `--mcp-config`, and lists both in `mcp_status`.
  - Seen on 2.1.334 for a stdio server alone.
  - The mixed case and `http` with `headers` are unverified.
  - Validated by US-088 before US-089 starts.
- **The API refuses an error tool result with empty content.** Source: the commit message of `origin/fix/empty-deny-message@5446296`; not tested, because it needs a paid call. The fix is harmless if this is wrong.
- **The CLI normalizes a recorded `cwd` to NFC before sanitizing it.** The function `cn` in `ce` could not be identified. The Python branch normalizes to NFC, and the crate already has `nfc()` (`src/sessions/paths.rs:21`). Low risk: it matters only for decomposed non-ASCII paths.
- **The CLI's `false` for `mcp_servers_applied` means the servers were not loaded at boot.** Source: TS 0.3.334 warning text and the CLI function `jHi`, which compares the request with the set read at boot.
- **The API refuses `claude-sonnet-4-5` after 2026-11-30.** Source: the CLI retirement table and the upstream branch that moves off it; the CLI itself only warns. Validated by the paid run of US-076.
- **`claude-sonnet-5` is served and streams summarized thinking for the chosen prompt.** Source: `origin/qing/swap-retiring-sonnet-4-5@6457998`, whose author changed the prompt so the model thinks (commit `7bb13de`). Validated by the paid run of US-076.
- **The CLI compares project paths without case on Windows only.** Source: the TS SDK (`process.platform==="win32"`), the Python branch (`os.path.normcase`), and the Linux binary, which hard-codes a case-sensitive compare. The Windows and macOS binaries were not inspected. Low risk: the crate already folds case on Windows only (`src/sessions/disk.rs:63-69`).

### Constraints
- **`AGENTS.md` invariants hold:**
  - Unknown wire data is kept.
  - Public types are `#[non_exhaustive]`.
  - All failures go through `Error`.
  - A deliberate difference is written in the module docs and in `parity/differences.toml`.
- **No paid run without the owner's go.** Real-API runs (`cargo xtask e2e`, the `#[ignore]`d real-CLI tests of `tests/e2e`, the examples) wait for it. `tests/offline_cli.rs` runs the real CLI with no credentials and costs nothing.
- **Build and coverage floors.** Minimum Rust 1.88. CI line coverage stays at or above 91.5%.
- **Comment and policy rules.** Only `///` and `//!` comments are allowed in `crates/claude-agent-rust-sdk/src` and `crates/fake-claude/src`. `unsafe` stays in `src/process/sys.rs`.

## Technical Decisions

1. **Port unmerged upstream fixes now, as recorded differences.**
   - **Options:** wait for upstream to merge; port now.
   - **Evidence:** the defects are confirmed against the CLI (probe and bundle reads in the watch). The branches are complete, with tests.
   - **Choice:** port now, with rules copied exactly, so that the `[wire]` or `[behavior]` entry can be deleted when `upstream-sync` brings the same rule. Each entry names the branch and commit.
2. **Long-path lookup: the branch's reading rule, the CLI's result set.**
   - **Options:**
     - The CLI exactly: head-only `cwd`.
     - The Python branch exactly: whole-file `cwd`, first verified directory only.
     - A mix.
   - **Evidence:**
     - The branch's reading rule finds every directory the CLI finds, plus one with a first prompt longer than 64 KiB (`test_long_first_prompt_still_resolves`).
     - The CLI returns every verified directory, so sessions written under two hash variants of one path are all listed.
     - `AGENTS.md`: the CLI outranks Python on disk formats.
   - **Choice:** read with the branch's rule, and return the exact directory plus every verified prefix match, as the CLI does. Recorded against Python `main` and noted against the branch.
3. **`keep_alive` handling.**
   - **Options:**
     - Python: reset the last error result, then skip the line as an unknown type.
     - TypeScript: skip the line before any bookkeeping.
     - Today's Rust: reset it and yield `Message::Unknown`.
   - **Evidence:** TS 0.3.334 `readMessages`. A liveness line is not a conversation event, and resetting the error result turns a `ResultError` into a `ProcessError` when the CLI exits after a keep-alive.
   - **Choice:** the TypeScript behavior. The drop happens in routing; `parse_message` is unchanged.
4. **MCP delivery default.**
   - **Options:** keep `--mcp-config` (Python); initialize by default with an `Argv` opt-out (TypeScript since 0.3.333).
   - **Evidence:**
     - Secrets are on the command line today.
     - The CLI supports initialize delivery from 2.1.326, and the pin is 2.1.330 or newer.
     - TypeScript made it the default after a deprecation period.
   - **Choice:** initialize by default, for `McpServers::Map` with at least one non-SDK server. SDK entries stay on `--mcp-config`: they carry only a type and a name, and moving them would change the in-process bridge. `McpServers::Json` and `McpServers::Path` keep `--mcp-config`, because the caller chose a text or file form.
   - **Safeguard:** US-088 validates the mixed case before US-089 changes the default. If it fails, `Argv` stays the default and the decision is recorded in this changelog.
5. **Blank deny.**
   - **Options:** Rust's `char::is_whitespace`; Python's `str.isspace`.
   - **Evidence:** the branch uses `isspace`, which also counts U+001C to U+001F.
   - **Choice:** a message is blank when every character is `char::is_whitespace` or in U+001C to U+001F, so Rust and the branch send the same text.
6. **Unmodeled permission request keys.**
   - **Options:** copy only the typed keys, as Python does (`main:src/claude_agent_sdk/_internal/query.py:647-662`); keep every other key in a flattened `extra` map.
   - **Evidence:** `AGENTS.md` makes "unknown wire data is kept" an invariant, and the crate already keeps extra keys this way (`src/types/macros.rs:126-144`). CLI 2.1.333 and 2.1.334 added nine keys in two releases.
   - **Choice:** `extra` holds every request key the context does not type, and the raw value of a typed key whose JSON type is wrong, so nothing is lost. A Rust-only addition: Python has no such field.
7. **Sandbox typed configuration:** the eight new types and new fields of `origin/fix/merge-sandbox-settings` (`SandboxFilesystemConfig` and the rest) are not ported. The merge works on JSON values, and `extra` already carries those keys. Upstream's final names decide the Rust API when the branch merges.
8. **Pin:** move to `v0.2.189` now, which brings CLI 2.1.332, the first version with `PreSkillShellCommand`. CLI 2.1.333 and 2.1.334 are on no upstream tag; the next tag is handled by the regular watch.

## Quality Gates

These commands must pass for every user story:
- `cargo fmt --all --check` - formatting
- `cargo clippy --workspace --all-targets --all-features --no-deps -- -D warnings` - lint policy
- `cargo check -p claude-agent-rust-sdk --examples` - the examples build
- `cargo test --workspace --all-features` - unit, integration, fake-CLI, and repository policy tests
- `cargo test -p claude-agent-rust-sdk --no-default-features --features testing` - the build without default features
- `cargo doc --workspace --all-features --no-deps` - documentation builds with `RUSTDOCFLAGS="-D warnings"`
- `cargo xtask parity-check --deny-pending` - ledgers complete, every Rust path exists, generated pages fresh

For stories that change what reaches the CLI, `parity/`, `crates/parity-driver` or `crates/fake-claude` (US-077, US-082, US-083, US-084, US-085, US-087, US-089, US-091):
- `cargo xtask parity-diff` - every differential case matches, and no ledger entry is stale
- `cargo xtask parity-diff --coverage` - the option coverage does not shrink

For stories that add or change a public item (US-086, US-087, US-089):
- `cargo xtask semver-check` - the change is classified as intended, with no unintended break

For stories that touch the real-CLI offline test or the pinned CLI (US-077, US-088, US-091):
- `CLAUDE_CLI_INSTALL_DIR=<scratch dir> bash .github/scripts/install-cli.sh <CLI_VERSION>`, then `CLAUDE_AGENT_RUST_SDK_TEST_CLI=<scratch dir>/claude cargo test -p claude-agent-rust-sdk --all-features --test offline_cli -- --ignored` - the pinned CLI in a scratch directory, never over the owner's `~/.local/bin/claude` (the script's default target); no API cost. CI runs the same tests in the `offline-cli` job ("Real CLI without the API")

For US-077, which moves pinned copies in workflows and in `xtask`:
- `cargo test -p xtask` - the xtask tests, which the commit script skips
- `gh actions-lock --verify` - every action stays locked

## Epics & User Stories

### EP-016: Pin, live suite and entrypoint record

Bring the pin, the paid end-to-end suite and the entrypoint ledger entry up to date with the CLI that ships today.

**Definition of Done:**
- The submodule is at `v0.2.189` (`6c1b03f`) with `CLI_VERSION = "2.1.332"` in every pinned copy.
- No file under `crates/claude-agent-rust-sdk/tests/e2e/` names `claude-sonnet-4-5`.
- `[wire.entrypoint-label]` cites CLI 2.1.334 and a dated validation record of the two new switches.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`):
- **Folders:** `e2e-tests/`, `examples/`, `.github/workflows/`, `src/claude_agent_sdk/`.
- **Version files:**
  - `main:pyproject.toml:7`, `main:src/claude_agent_sdk/_version.py:3` and `main:src/claude_agent_sdk/_cli_version.py:3`: the only lines that changed between `v0.2.187` and `c34ea6b` (`main` bundles CLI 2.1.334, which no tag carries).
  - Tags: `v0.2.188` (`6fc539e`, CLI 2.1.331) and `v0.2.189` (`6c1b03f`, CLI 2.1.332).
- **Model branch:** `origin/qing/swap-retiring-sonnet-4-5@6457998` (four commits from its merge base with `main`, `7bb13de` and `e82eb1b` among them) changes `e2e-tests/conftest.py`, `e2e-tests/test_include_partial_messages.py`, `e2e-tests/test_sdk_mcp_tools.py`, `examples/hooks.py`, `examples/include_partial_messages.py`, `examples/streaming_mode.py`, `examples/streaming_mode_trio.py` and `.github/workflows/test.yml`.
- **Entrypoint:** `main:src/claude_agent_sdk/_internal/transport/subprocess_cli.py:759-770` (`CLAUDE_CODE_ENTRYPOINT="sdk-py"`, set before `options.env`, so a caller can override it).

#### US-076: Move the end-to-end thinking tests off the retired model
**Description:** As the SDK maintainer, I want the three tests of `tests/e2e/include_partial_messages.rs` to run on a model the API serves so that the next paid end-to-end run does not fail on a retired model.

**Priority:** P0
**Size:** S
**Dependencies:** None

**Python reference:**
- **Branch, `e2e-tests/test_include_partial_messages.py`** (`origin/qing/swap-retiring-sonnet-4-5@6457998`):
  - `:28-31`: the stream-events test drops its `model`, the `MAX_THINKING_TOKENS` environment variable, and the `ThinkingBlock` assertion.
  - `:92-106`: the thinking-deltas test uses `model="claude-sonnet-5"` and `thinking={"type":"adaptive","display":"summarized"}`, with the prompt "Without using any tools, work out step by step what 4827 * 3916 equals".
  - `:129-132`: the off-by-default test drops its `model`.
- **Branch, other files:** `e2e-tests/test_sdk_mcp_tools.py:76-80` drops `model="claude-opus-4-5"`; `e2e-tests/conftest.py:16` sets the default model to `claude-sonnet-5-5`.
- **main, `e2e-tests/test_include_partial_messages.py`:** `:31-35` and `:74-79` (old model and thinking assertion), `:129` (old `"2" in` assertion).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/tests/e2e/include_partial_messages.rs`: `:8` (`THINKING_MODEL`); the three tests at `:22`, `:89` (with `ThinkingConfig::enabled(8000)` at `:94`) and `:117`.
- `tests/e2e/suite.rs:27` (`PINNED_MODEL`); `src/types/config.rs:1022` (`ThinkingConfig::adaptive()`).

**Acceptance Criteria:**
- [ ] No file under `crates/claude-agent-rust-sdk/tests/e2e/` contains the string `claude-sonnet-4-5`
- [ ] `thinking_is_streamed_through_deltas` uses the model `claude-sonnet-5`
- [ ] `thinking_is_streamed_through_deltas` uses `ThinkingConfig::adaptive()` with summarized display
- [ ] `thinking_is_streamed_through_deltas` sends the prompt "Without using any tools, work out step by step what 4827 * 3916 equals"
- [ ] `partial_messages_arrive_as_stream_events` and `partial_messages_are_off_by_default` set no model of their own and run on the suite's pinned model
- [ ] `partial_messages_arrive_as_stream_events` no longer requires a thinking block, as upstream's branch dropped that assertion
- [ ] The three test function names are unchanged, so their `parity/tests.toml` entries stay valid
- [ ] Given `thinking_is_streamed_through_deltas` receives no thinking delta, it fails with a message that names the model and the thinking configuration (checked in review by reading the assertion; no paid run is spent to provoke it)
- [ ] Given the owner's go for a paid run, the three tests pass against the pinned CLI, and the date and cost of that run are recorded in the story's review notes (manual, paid)

**Review notes:**
- 2026-12-02, 14:59 UTC, with the owner's go: `CLAUDE_AGENT_RUST_SDK_E2E_AUTH=cli cargo xtask e2e include_partial_messages::` against CLI 2.1.332, installed in a scratch directory by `install-cli.sh` and first on `PATH`. The three tests pass in 7.5 s.
- The init frames report `claude_code_version` 2.1.332; `thinking_is_streamed_through_deltas` ran on `claude-sonnet-5`, the two others on the suite's `claude-haiku-5-5`.
- Cost: 0.2024 USD, the sum of the `total_cost_usd` of the three result frames (0.0081, 0.1858 for the thinking test, 0.0086), read from a copy of the CLI's stdout. The run used a claude.ai login, so the CLI computed the figure and no API key was billed.

#### US-077: Move the upstream pin to v0.2.189
**Description:** As the SDK maintainer, I want the submodule and every pinned copy at `v0.2.189` and CLI 2.1.332 so that the crate is tested against the newest tagged upstream and the first CLI with `PreSkillShellCommand`.

**Priority:** P0
**Size:** S
**Dependencies:** None

**Python reference:**
- `v0.2.189:pyproject.toml:7`, `v0.2.189:src/claude_agent_sdk/_version.py:3` and `v0.2.189:src/claude_agent_sdk/_cli_version.py:3` (tag commit `6c1b03f`): version `0.2.189`, CLI `2.1.332`.

**Rust starting point:**
- `xtask/src/release/sync.rs`: `:6-9` (the pin is staged, nothing is committed), `:21` (`UPSTREAM_COPIES`), `:161` (unknown-tag error).
- `crates/fake-claude/src/scenario.rs:56` (`DEFAULT_VERSION`); `crates/claude-agent-rust-sdk/src/lib.rs:338` (`CLI_VERSION`).

**Acceptance Criteria:**
- [ ] `cargo xtask upstream-sync v0.2.189` prints `verdict: cli-only`
- [ ] The submodule `upstream/claude-agent-sdk-python` points at `6c1b03f`
- [ ] `CLI_VERSION` is `2.1.332` and `UPSTREAM_SDK_VERSION` is `0.2.189`
- [ ] Every copy listed in `UPSTREAM_COPIES` carries its own pinned value: the SDK version `0.2.189`, the CLI version `2.1.332`, or the commit `6c1b03f`
- [ ] `DEFAULT_VERSION` of `crates/fake-claude/src/scenario.rs` is `2.1.332`
- [ ] `docs/parity.md`, regenerated by `cargo xtask parity-page`, names upstream `0.2.189`
- [ ] Given CLI 2.1.332 installed in a scratch directory and named by `CLAUDE_AGENT_RUST_SDK_TEST_CLI`, the ignored tests of `tests/offline_cli.rs` pass
- [ ] Given a tag that the submodule's origin does not know, `upstream-sync` fails with "the upstream tag <tag> is unknown, even after fetching tags" and leaves the working tree unchanged

#### US-078: Record the CLI switches that leave out the `sdk-rs` entrypoint
**Description:** As the SDK maintainer, I want the ledger and a dated record to state what `sdk-rs` misses in CLI 2.1.331 to 2.1.334 so that users and the owner judge the label on current facts.

**Priority:** P1
**Size:** S
**Dependencies:** None

**Python reference:**
- `main:src/claude_agent_sdk/_internal/transport/subprocess_cli.py:759-770`: Python sends `sdk-py`, which both new allow-lists include.

**Other upstream evidence:**
- CLI 2.1.331 to 2.1.334: the allow-lists `"cli","sdk-cli","sdk-py","sdk-ts","claude-vscode","claude-desktop","claude-desktop-3p"` (2.1.331) and `"cli","claude-code-github-action","claude-desktop","claude-desktop-3p","claude-vscode","sdk-cli","sdk-py","sdk-ts"` next to `400000` (2.1.334).

**Rust starting point:**
- `parity/differences.toml:25-31` (`[wire.entrypoint-label]`).
- `src/transport/environment.rs:9` and `:242`.
- `docs/validation/entrypoint-label.md`, a dated record that is not edited.
- `tasks/parity-audit-2-decisions.md`, for the owner's decision of 2026-11-21.

**Acceptance Criteria:**
- [ ] A new file `docs/validation/entrypoint-switches-2.1.334.md` gives the date and the count of `sdk-rs` in CLI 2.1.330 to 2.1.334 (zero each)
- [ ] The same file quotes both allow-lists with the CLI version that introduced each
- [ ] The same file gives the commands that reproduce the counts and the allow-lists
- [ ] The same file records the `autoCompactThreshold` that an offline probe reports for `sdk-py` and for `sdk-rs`, and states whether the 400K default could be triggered offline
- [ ] The `reason` of `[wire.entrypoint-label]` names CLI 2.1.334 instead of 2.1.329
- [ ] The same `reason` lists the per-model client settings and the 400K auto-compact default among the effects, and points to the new file
- [ ] `ENTRYPOINT` in `src/transport/environment.rs` is still `sdk-rs`
- [ ] `docs/migration.md` names the two effects and the workaround, `CLAUDE_CODE_AUTO_COMPACT_WINDOW` or the `autoCompactWindow` setting
- [ ] Given `CLAUDE_CODE_AUTO_COMPACT_WINDOW=400000` in `options.env`, the fake CLI reports that value through `report_env`
- [ ] Given the `reason` changed and `cargo xtask parity-page` not rerun, `cargo xtask parity-check` fails on the stale `docs/parity.md`, which renders that reason

---

### EP-017: Session reads that agree with the CLI

Session lookups resolve only directories whose transcripts record the project, as the CLI does. Subagent reads return every parallel tool call.

**Definition of Done:**
- For two project paths that share their first 200 sanitized characters, `list_sessions`, `get_session_info`, `get_session_messages`, `rename_session`, `tag_session` and `delete_session` called with one path never return, change or delete the other's session.
- `get_subagent_messages` returns every call and result of a parallel tool turn, from disk and from a session store.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`):
- **Folders:** `src/claude_agent_sdk/_internal/` (`sessions.py`, `session_mutations.py`, `session_import.py`) and `tests/` (`test_sessions.py`, `test_session_mutations.py`, `test_session_helpers_store.py`).
- `main:src/claude_agent_sdk/_internal/sessions.py:157-184`: `_find_project_dir`, the unverified first prefix match.
- Branches: `origin/fix/long-path-session-dirs@ef7e096` and `origin/fix/subagent-parallel-tool-reads@ace61b6`.

#### US-079: Verify prefix-matched project directories against their transcripts
**Description:** As a Rust application developer with a deep project directory, I want the lookup to keep only directories whose transcripts record my project path so that another project's sessions are never taken for mine.

**Priority:** P0
**Size:** L
**Dependencies:** None

**Python reference:**
- **main:** `src/claude_agent_sdk/_internal/sessions.py:157-184` (`_find_project_dir` returns the first `prefix + "-"` entry with no check).
- **Branch `origin/fix/long-path-session-dirs@ef7e096`, `src/claude_agent_sdk/_internal/sessions.py`:**
  - `:32` `LITE_READ_BUF_SIZE = 65536`; `:103-105` `_full_sanitize`; `:161-167` `_parse_entry`.
  - `:170-198` `_read_session_project_path`: the last `relocated` stamp in the tail, else the first top-level string `cwd` scanning the whole file line by line.
  - `:201-221` `_dir_belongs_to_project`: every `*.jsonl` regular file; NFC; full sanitized compare.
  - `:224-255` `_find_project_dir`: exact first; `None` for 200 characters or fewer; candidates filtered by a `normcase` prefix, then sorted as plain `Path` values (`:243-249`).
  - `:424-451` `_read_session_lite`.
- **Branch tests, `tests/test_sessions.py`** (class `TestLongPathFallback`, `:2423-2702`):
  - `test_hash_mismatch_still_resolves` `:2428`
  - `test_other_project_sharing_prefix_not_listed` `:2438`
  - `test_two_long_projects_sharing_prefix_resolve_separately` `:2450`
  - `test_relocated_stamp_outranks_stale_head_cwd` `:2471`
  - `test_relocated_stamp_nested_in_tool_payload_ignored` `:2494`
  - `test_nested_cwd_before_top_level_stamp_ignored` `:2540`
  - `test_nested_only_cwd_line_skipped_for_later_genuine_stamp` `:2565`
  - `test_exact_dir_resolves_without_cwd_evidence` `:2600`
  - `test_fallback_dir_without_cwd_evidence_not_matched` `:2610`
  - `test_long_first_prompt_still_resolves` `:2649`
  - `test_unparseable_sibling_does_not_break_lookup` `:2669`

**Other upstream evidence:**
- CLI 2.1.334, functions `oLe`, `cun` and `ce` (near byte 340552040 of `~/.local/share/claude/versions/2.1.334`). They return the exact directory plus every verified prefix directory, read a 65536-byte head and tail, and ignore case only on Windows.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/paths.rs`: `:16` (`MAX_SANITIZED_LENGTH`), `:21` (`nfc`), `:188-208` (`find_project_dir_in`), `:212` (`find_project_dir`), `:502` (the test `prefix_fallback_finds_a_directory_with_another_hash`).
- `src/sessions/lite.rs:48` (`read_session_lite`, 64 KiB head and tail); `src/sessions/disk.rs:63-69` (`fold_case`, Windows only).

**Acceptance Criteria:**
- [ ] A crate-private `find_project_dirs_in(projects, project_path)` returns the exact directory first when it exists, without reading its transcripts
- [ ] Given a project path whose sanitized form is 200 units or fewer and no exact directory, the result is empty
- [ ] Given two long project paths that share the 200-unit prefix, each with its own directory under another hash, each path resolves to its own directory only
- [ ] Given a candidate whose transcript tail holds a `relocated` line with `relocatedCwd` equal to the project path, while its first `cwd` names another path, the candidate is returned
- [ ] Given a `relocatedCwd` or `cwd` that appears only nested inside a tool payload, it does not count
- [ ] Given a transcript whose first line with a `cwd` lies past the first 64 KiB, the candidate is still verified (scanning stops at the first top-level `cwd`)
- [ ] Given a candidate whose `.jsonl` files record no `cwd` and no `relocated` stamp, it is not returned
- [ ] Given an unreadable or unparseable `.jsonl` next to a matching one, the lookup goes on to the next file and returns the candidate
- [ ] Given two verified prefix directories, both are returned after the exact directory, sorted by directory name: ignoring case on Windows (as the branch, whose `WindowsPath` values compare without case) and in byte order elsewhere
- [ ] A recorded `cwd` is normalized to NFC before it is sanitized and compared with the full, untruncated sanitized project path
- [ ] On Windows the comparison ignores case, and on other systems it does not (tests gated with `cfg`)
- [ ] `prefix_fallback_finds_a_directory_with_another_hash` is rewritten so that its fallback directory holds a transcript that records the path, and a new test shows an empty fallback directory is refused

#### US-080: Route every session operation through the verified lookup
**Description:** As a Rust application developer, I want listing, reading, renaming, tagging and deleting to use only verified directories so that an operation called with my project path never touches another project's files.

**Priority:** P0
**Size:** M
**Dependencies:** Blocked by US-079

**Python reference:**
- **main, `src/claude_agent_sdk/_internal/sessions.py`:**
  - Callers of `_find_project_dir`: `:599`, `:622`, `:633` (listing); `:785`, `:800` (`get_session_info`, defined at `:739`); `:859`, `:874` (`_read_session_file`, `:844`); `:1389`, `:1403` (`_resolve_session_file_path`, `:1367`).
  - `:605-657`: the worktree scan with its own unverified prefix match.
  - `:1427-1441`: `_resolve_subagents_dir`.
- **main, other modules:**
  - `src/claude_agent_sdk/_internal/session_mutations.py`: `:527`, `:540` (`_find_session_file_with_dir`, used by rename, tag, delete and fork); `:641`, `:654` (`_append_to_session`).
  - `src/claude_agent_sdk/_internal/session_import.py:72`: an indirect caller, through `_resolve_session_file_path`.
- **Branch `origin/fix/long-path-session-dirs@ef7e096`:**
  - `src/claude_agent_sdk/_internal/sessions.py:650-691`: the rewritten listing calls `_find_project_dir` for `[canonical_dir, *worktree_paths]` and deduplicates by `normcase(dir.name)`.
  - `tests/test_sessions.py`: `test_worktree_scan_verifies_prefix_matches` `:2621`, `test_worktree_listing_agrees_with_lookup` `:2684`.
  - `tests/test_session_mutations.py`: class `TestDeleteSessionLongPathFallback` `:861`, with `test_delete_does_not_resolve_other_project_sharing_prefix` `:866` and `test_delete_own_session_with_hash_mismatch` `:888`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/disk.rs`:
  - `:40-51` (`deduplicate_by_session_id`).
  - `:77-86` (`single_project`).
  - `:88-138` (`list_sessions_for_project`, with its own prefix match at `:130`).
  - `:200-224` (`candidate_project_dirs`).
  - `:238`, `:253`, `:267`, `:309`.
- `src/sessions/mutations.rs`: `:135` (`append_to_session`, which looks up candidates at `:142`), `:160` (`find_session_file`, at `:162`), `:239-250` (`delete_session`).
- `tests/sessions.rs:353` (`long_paths_fall_back_to_the_prefix_lookup`).

**Acceptance Criteria:**
- [ ] Given projects `/<210 x>/alpha` and `/<210 x>/beta`, each with one session, `list_sessions` for `beta` returns only beta's session
- [ ] Given the same layout, `get_session_info(alpha_id, beta)` returns `None`
- [ ] Given the same layout, `get_session_messages(alpha_id, beta)` returns no message
- [ ] Given the same layout, `delete_session(alpha_id, beta)` fails with the session-not-found error, and alpha's transcript and its `<id>/` folder still exist
- [ ] Given the same layout, `rename_session` of alpha's id from beta fails with not found and leaves alpha's transcript byte for byte unchanged
- [ ] Given the same layout, `tag_session` of alpha's id from beta fails with not found and leaves alpha's transcript byte for byte unchanged
- [ ] Given beta's sessions stored under another hash, `delete_session(beta_id, beta)` deletes beta's transcript
- [ ] Given beta's sessions stored under another hash, `list_subagents` and `get_subagent_messages` for a beta session read beta's directory
- [ ] Given an exact directory and a verified other-hash directory that both hold sessions of the project, `list_sessions` lists the sessions of both, with one entry per session id
- [ ] Given a worktree listing where a sibling directory shares a worktree's prefix but records another path, that directory's sessions are not listed
- [ ] `list_sessions` with worktrees and `get_session_info` agree on which directories belong to the project
- [ ] `long_paths_fall_back_to_the_prefix_lookup` (`tests/sessions.rs:353`) passes with a transcript that records the path
- [ ] The `//!` docs of `src/sessions` carry a bullet for this difference from upstream
- [ ] `parity/differences.toml` has a `[behavior]` entry that names the alpha/beta deletion test and cites `origin/fix/long-path-session-dirs@ef7e096`
- [ ] `CHANGELOG.md` has a `### Fixed` entry under `## Unreleased`

#### US-081: Keep every parallel tool call of a subagent transcript
**Description:** As a Rust application developer reading subagent transcripts, I want every call and result of a parallel tool turn so that I see what the subagent actually did.

**Priority:** P0
**Size:** S
**Dependencies:** None

**Python reference:**
- **main, `src/claude_agent_sdk/_internal/sessions.py`:**
  - `:1474-1511`: `_build_subagent_chain`, a plain `parentUuid` walk.
  - `:1556-1640`: `get_subagent_messages`.
  - `:1710-1733`: `_entries_to_subagent_messages`, which calls the chain builder at `:1722`.
  - `:2173`: `get_subagent_messages_from_store`, at `:2241` and `:2246-2247`.
  - `:1086-1246`: `_recover_orphaned_parallel_tool_results`, with helpers at `:1025-1085` and its only caller at `:1022`. This is #1422, listed in `main:CHANGELOG.md:61`.
- **Branch `origin/fix/subagent-parallel-tool-reads@ace61b6`:**
  - `src/claude_agent_sdk/_internal/sessions.py`: `:1513` returns `_recover_orphaned_parallel_tool_results(by_uuid, chain, seen)`; the docstring is at `:1479-1481`.
  - `tests/test_sessions.py`: `test_parallel_tool_calls_keep_every_call_and_result` `:2229`, `test_parallel_tool_calls_as_last_turn` `:2271`, `test_parallel_tool_calls_limit_offset` `:2300`.
  - `tests/test_session_helpers_store.py`: `test_parallel_tool_calls_keep_every_call_and_result` `:466`.

**Other upstream evidence:**
- The TypeScript SDK's subagent reader is a plain walk up to 0.3.332 and runs the main-session recovery from 0.3.333 (`npm/0.3.334/package/sdk.mjs`, `return Ok(t,r,o)`).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/chain.rs`: `:170-171` (main chain with recovery), `:239` (`recover_orphaned_parallel_tool_results`), `:465-475` (`build_subagent_chain`), `:479` (`entries_to_subagent_messages`).
- Callers: `src/sessions/disk.rs:440`, `src/sessions/store.rs:450`.
- Tests: `chain.rs:605` (`parallel_tool_turn` helper), `:664-795`; `tests/sessions.rs:586`, `:617`, `:694`, `:1271`.

**Acceptance Criteria:**
- [ ] Given a subagent transcript on disk where one assistant turn runs three tools in parallel, `get_subagent_messages` returns the three tool calls and the three results in file order
- [ ] Given the same transcript in a session store, `get_subagent_messages_from_store` returns the same messages
- [ ] Given the parallel turn as the last turn of the transcript, every call and result is returned
- [ ] Given `limit = 2` and `offset = 1` on that transcript, the second and third messages of the recovered chain are returned
- [ ] Given a transcript without parallel calls, the result equals the plain walk, and the existing subagent tests pass unchanged
- [ ] Given a `parentUuid` cycle in a subagent transcript, the read ends and returns the walked entries
- [ ] `parity/differences.toml` has a `[behavior]` entry that names the three-call test and cites `origin/fix/subagent-parallel-tool-reads@ace61b6`
- [ ] The `//!` docs of `src/sessions` carry the matching bullet
- [ ] `CHANGELOG.md` has a `### Fixed` entry under `## Unreleased`

---

### EP-018: Settings and permission answers the CLI can use

The command line carries the sandbox settings the caller wrote. A deny always carries a message the CLI can put in a tool result.

**Definition of Done:**
- For settings that hold a `sandbox` block and an option that sets `sandbox`, exactly one `--settings` reaches the CLI, holding the merge described by `origin/fix/merge-sandbox-settings@2d18c32`.
- No deny reaches the CLI with an empty or blank message.
- `cargo xtask parity-diff` reports these differences only through `[wire]` entries that cite the branches.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`):
- **Folders:** `src/claude_agent_sdk/_internal/transport/`, `src/claude_agent_sdk/_internal/` (`query.py`), `src/claude_agent_sdk/` (`types.py`, `__init__.py`) and `tests/` (`test_transport_sandbox.py`, `test_tool_callbacks.py`).
- Branches: `origin/fix/merge-sandbox-settings@2d18c32` and `origin/fix/empty-deny-message@5446296`.

#### US-082: Merge the sandbox option into the settings' sandbox block
**Description:** As a Rust application developer, I want the `sandbox` option merged into the `sandbox` block of my settings, key by key, so that a restriction written in my settings still applies.

**Priority:** P0
**Size:** M
**Dependencies:** None

**Python reference:**
- **main:**
  - `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:451-474`: `_build_settings_value` replaces the block with `settings_obj["sandbox"] = options.sandbox`.
  - `src/claude_agent_sdk/types.py`: `:1151-1174` (`SandboxNetworkConfig`), `:1177` (`SandboxIgnoreViolations`), `:1192` (`SandboxSettings`), `:2794` (`ClaudeAgentOptions.sandbox`).
- **Branch `origin/fix/merge-sandbox-settings@2d18c32`, `src/claude_agent_sdk/_internal/transport/subprocess_cli.py`:**
  - `:73-81`: `_SANDBOX_COMBINED_LISTS`.
  - `:88`: `_SANDBOX_REPLACED_WHOLE`.
  - `:91-102`: `_without_none`.
  - `:105-118`: `_combine_sandbox_lists`.
  - `:121-150`: `_merge_sandbox_block`.
  - `:153-196`: `_merge_sandbox_settings`.
- **Branch tests, `tests/test_transport_sandbox.py`:**
  - `TestSandboxMerge` `:33-307`: keep, replace and `None` at `:34-123`; combined lists at `:150-218`; replaced whole at `:225`; non-object base at `:242`; no mutation at `:245` and `:277`; `test_fail_if_unavailable_is_not_added` at `:305`.
  - `TestSandboxFilesystemDisabled` `:310-369`.
  - `TestSandboxProxyPorts` `:371-428`.

**Other upstream evidence:**
- The CLI keeps the last `--settings` (`function vb(e,n=process.argv){return q8(e,n).at(-1)}`, 2.1.330). Probed offline on 2.1.330 and 2.1.334: two `--settings` give the second one's model.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/command.rs`: `:95-99` (`--settings`), `:350-375` (`build_settings_value`; the replacement is at `:373`), `:385` (`settings_error`).
- `src/types/config.rs`: `:855-915` (`SandboxNetworkConfig`), `:931-981` (`SandboxSettings`; both keep unknown keys in `extra`).
- Tests: `tests/command.rs:682-886` (a helper, then the sandbox tests).

**Acceptance Criteria:**
- [ ] Given settings `{"sandbox":{"enabled":true,"allowUnsandboxedCommands":false}}` and a `sandbox` option that sets only `enabled`, the `--settings` value keeps `"allowUnsandboxedCommands":false`
- [ ] Given a scalar that both sides set, the option's value wins
- [ ] Given a nested object that both sides set, its keys merge one by one, except `ripgrep` and `network.tlsTerminate`, which the option replaces whole
- [ ] Given `filesystem.denyRead`, `filesystem.denyWrite`, `network.deniedDomains`, `credentials.files` or `credentials.envVars` as lists on both sides, the result is the settings items, then the option items, with duplicate strings dropped and every non-string item kept
- [ ] Given any other list on both sides, such as `network.allowedDomains` or `excludedCommands`, the option's list replaces the settings list
- [ ] Given a JSON `null` value under any key of the option's `extra` maps, that key is treated as unset and the settings value stays
- [ ] Given a JSON `null` item inside a list of the option, the item is dropped (branch `_without_none`, `:91-102`)
- [ ] Given a merged `filesystem.disabled` equal to `true`, an option that configures the filesystem (a `filesystem` key, or a `credentials.files` entry with `mode` `deny`), and no `filesystem.disabled` in the option, the key is removed
- [ ] Given settings with `network.httpProxyPort` or `network.socksProxyPort`, an option that sets `allowedDomains`, a non-empty `deniedDomains` or `strictAllowlist: true`, and no port in the option, that port is removed
- [ ] Given an option that sets the port or `filesystem.disabled` itself, the option's value is kept
- [ ] Given a merge, no key appears that neither side set; for example `failIfUnavailable` is not added
- [ ] Given a settings `sandbox` value that is not an object, it is treated as `{}`
- [ ] Given settings text that is not a JSON object, the session fails before spawning with an error naming the settings, as today
- [ ] Given no `sandbox` option, the settings text reaches the CLI unchanged

#### US-083: Send one `--settings` when `extra_args` carries settings, and prove the merge
**Description:** As a Rust application developer who passes settings through `extra_args`, I want them used as the base of the sandbox merge and sent once so that the CLI does not discard the merged value.

**Priority:** P0
**Size:** M
**Dependencies:** Blocked by US-082

**Python reference:**
- **main:** `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:606-609` (`--settings`) and `:690-704` (the `extra_args` loop sends a second `--settings`).
- **Branch `origin/fix/merge-sandbox-settings@2d18c32`:**
  - `src/claude_agent_sdk/_internal/transport/subprocess_cli.py`: `:582-618` (`extra_args["settings"]` as the base when `options.settings` is `None`; read with `utf-8-sig` relative to `cwd`) and `:834-838` (the flag is skipped when `sandbox` is set).
  - `tests/test_transport_sandbox.py`: `TestSettingsFileWithSandbox` `:430-487`, `TestSettingsInExtraArgs` `:489-573`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/command.rs:165-171` (the `extra_args` loop) and `:1` (one-line `//!`, with no list of differences yet).
- `parity/cases/sandbox-alone.json` and `parity/cases/sandbox-merged-into-settings.json`; the `[wire]` shape at `parity/differences.toml:57-62`.
- `crates/parity-driver/src/options.rs`; `parity/drivers/python_driver.py`.

**Acceptance Criteria:**
- [ ] Given a `sandbox` option, no `settings` option and `extra_args` `settings` holding inline JSON, the command line holds exactly one `--settings`, whose value is the merge of US-082 over the `extra_args` JSON
- [ ] Given `extra_args` `settings` naming a file relative to `cwd` that starts with a byte-order mark, the file is read, merged, and sent as one `--settings`
- [ ] Given both a `settings` option and `extra_args` `settings` with a `sandbox` option, the `settings` option is the base and the `extra_args` value is not sent, as the branch does (`:834-838`); the rustdoc of `extra_args` states it
- [ ] Given no `sandbox` option, `extra_args` `settings` is passed through as today
- [ ] Given `extra_args` `settings` with no value (`None`) and a `sandbox` option, exactly one `--settings` is sent, holding only the sandbox (branch test `test_valueless_extra_args_settings_is_not_sent`, `tests/test_transport_sandbox.py:561`)
- [ ] Given `extra_args` `settings` naming a missing file with a `sandbox` option, the session fails before spawning with an error that names the path
- [ ] Given `extra_args` `settings` holding JSON that is not an object with a `sandbox` option, the session fails before spawning with "settings must be a JSON object"
- [ ] New cases `parity/cases/sandbox-merges-settings-block.json` and `parity/cases/sandbox-with-extra-args-settings.json` exist
- [ ] `parity-diff` reports their differences only through new `[wire]` entries of category `deliberate`, each citing `origin/fix/merge-sandbox-settings@2d18c32`
- [ ] The `//!` docs of `src/transport/command.rs` list the differences from upstream, this one included
- [ ] `CHANGELOG.md` has a `### Fixed` entry under `## Unreleased`

#### US-084: Send the CLI's sentence for a blank deny message
**Description:** As a Rust application developer, I want a deny with an empty or blank message to reach the CLI as "Permission to use <tool> has been denied." so that the CLI never writes an empty error tool result.

**Priority:** P0
**Size:** S
**Dependencies:** None

**Python reference:**
- **main:**
  - `src/claude_agent_sdk/_internal/query.py:640-693`: the `can_use_tool` branch; the context is built at `:647-662`; the deny at `:686-689` sends `response.message` as given.
  - `src/claude_agent_sdk/types.py:307-313`: `PermissionResultDeny`, where `message: str = ""`.
- **Branch `origin/fix/empty-deny-message@5446296`:**
  - `src/claude_agent_sdk/_internal/query.py`: `:639` (`tool_name` kept) and `:661-669` (`if not deny_message or deny_message.isspace()`).
  - `src/claude_agent_sdk/types.py:270-275`.
  - `tests/test_tool_callbacks.py:188`: `test_permission_callback_deny_never_sends_empty_message`, parametrized with six cases (no message, empty, whitespace, own message, interrupt without message, interrupt with own message).

**Other upstream evidence:**
- CLI 2.1.330 and 2.1.334 accept any string in the deny schema (`behavior:x("deny"),message:o()`). They use `Permission to use ${e.name} has been denied.` for their own denials.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/control/handlers.rs:151-215` (deny at `:207-213`).
- `src/types/permission.rs`: `:406-411` (`PermissionResult::Deny`), `:435` (`deny`), `:444` (`deny_and_interrupt`).
- `tests/control_protocol.rs:1205` (`permission_results_use_the_wire_shapes`); `parity/cases/permission-deny.json`.

**Acceptance Criteria:**
- [ ] Given a callback that returns `PermissionResult::deny("")` for tool `Bash`, the control response carries `"message":"Permission to use Bash has been denied."`
- [ ] Given `deny(" \n\t")`, the same sentence is sent
- [ ] Given `deny("\u{1c}\u{1d}\u{1e}\u{1f}")`, the same sentence is sent, as Python's `str.isspace` counts those characters
- [ ] Given `deny("\u{a0}")`, the same sentence is sent
- [ ] Given `deny(" not allowed ")`, the message is sent unchanged
- [ ] Given `deny_and_interrupt("")`, the sentence is sent with `"interrupt":true`
- [ ] The rustdoc of `PermissionResult::deny` and `deny_and_interrupt` states the substitution
- [ ] A new case `parity/cases/permission-deny-blank-message.json` exists
- [ ] `parity-diff` reports its difference only through a `[wire]` entry of category `deliberate` that cites `origin/fix/empty-deny-message@5446296`
- [ ] The `//!` docs of `src/control/mod.rs` carry a bullet for this difference
- [ ] `CHANGELOG.md` has a `### Fixed` entry under `## Unreleased`

---

### EP-019: Keep what the new CLI sends

Liveness lines stay out of the message stream. Permission requests reach the callback whole. The newest hook event is typed.

**Definition of Done:**
- A fake-CLI session that emits `keep_alive` lines yields no `Message::Unknown` for them, and still ends with `Error::ResultError` after an error result.
- A `can_use_tool` request with 2.1.334 fields delivers each untyped key in `ToolPermissionContext::extra`.
- `HookEvent::PreSkillShellCommand`, its input and its output round-trip through the control protocol.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`):
- **Folders:** `src/claude_agent_sdk/_internal/` (`query.py`, `message_parser.py`) and `src/claude_agent_sdk/` (`types.py`).
- **No Python counterpart for the new behavior.** Python `main` is the baseline these stories move away from or extend.

#### US-085: Drop `keep_alive` lines without touching the error-result bookkeeping
**Description:** As a Rust application developer, I want liveness lines kept out of my message stream so that a session waiting on background work does not yield an unknown message every 30 seconds.

**Priority:** P1
**Size:** S
**Dependencies:** None

**Python reference:**
- **main, `src/claude_agent_sdk/_internal/query.py`:**
  - `:442-629`: `_read_messages`; control routing at `:452-489`.
  - `:534-537`: `_last_error_result` set or cleared on a result.
  - `:538-546`: reset on any other message except the post-turn `session_state_changed`, a `keep_alive` line included.
  - `:575-585`: `ProcessError` turned into `ResultError`.
- **main:** `src/claude_agent_sdk/_internal/message_parser.py:397-401`: an unknown type is skipped (debug log, returns `None`).

**Other upstream evidence:**
- **TS 0.3.334** `sdk.mjs`, `readMessages`: `else if(e.type==="keep_alive"){if(dL in e){...startupMark...}continue}`, before the `result` block.
- **CLI 2.1.333 and 2.1.334:** `this.drain.inputClosed&&...)this.probeHost()`, every 30 s. `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0` disables it (changelog 2.1.333).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/control/mod.rs`: `:515` (`last_error_result`), `:609-669` (`route`; the generic branch at `:660-661` clears the error result and returns the frame), `:675` (`exit_error`).
- `src/message_parser.rs:63-70`.
- `crates/fake-claude/src/scenario.rs` (`emit` step).
- Tests: `tests/query.rs:509` (`error_result_followed_by_a_failing_exit_ends_with_a_result_error`), `tests/run_end_subprocess.rs:207` and `:249`.

**Acceptance Criteria:**
- [ ] Given the fake CLI emits `{"type":"keep_alive"}` between an assistant message and the result, `query()` yields the assistant message and the result and nothing else
- [ ] Given the same scenario, `ClaudeSdkClient::receive_response()` yields no `Message::Unknown`
- [ ] Given an error result, then a `keep_alive` line, then exit code 1, the stream ends with `Error::ResultError` carrying that result
- [ ] Given a `keep_alive` line with a `startup_mark` key, it is dropped too
- [ ] Given a frame of type `keep_alive_v2`, it is still yielded as `Message::Unknown`
- [ ] `parse_message(json!({"type":"keep_alive"}))` still returns `Message::Unknown`, since the drop happens in routing
- [ ] `parity/differences.toml` has a `[behavior]` entry stating that Python resets its last error result on `keep_alive` while Rust does not, as the TypeScript SDK does, naming the error-result test
- [ ] The `//!` docs of `src/control/mod.rs` and `src/message_parser.rs` state that `keep_alive` lines never reach the parser
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased`

#### US-086: Keep every field of a permission request
**Description:** As a Rust application developer writing a permission callback, I want every key of the CLI's `can_use_tool` request so that I can read `protected_file`, `hook_asked` and the next field the CLI adds.

**Priority:** P1
**Size:** M
**Dependencies:** None

**Python reference:**
- `main:src/claude_agent_sdk/types.py:259-291`: `ToolPermissionContext`, a dataclass with no catch-all field.
- `main:src/claude_agent_sdk/_internal/query.py:647-662`: the eight keys Python copies (`permission_suggestions` through `PermissionUpdate.from_dict`, `tool_use_id`, `agent_id`, `blocked_path`, `decision_reason`, `title`, `display_name`, `description`). `signal` is always `None`.

**Other upstream evidence:**
- CLI 2.1.333 adds `hook_asked`, `hook_ask_reason`, `held_by_session_service`, `managed_rules_only`, `plan_floor_ask_only` and `ask_only_false_cause`.
- CLI 2.1.334 adds `ask_rule_source`, `command_reason` and `protected_file`.
- Older untyped keys: `decision_reason_type`, `classifier_approvable`, `suppress_always_allow_rule` and `mcp_server`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/types/permission.rs:365-385` (`#[non_exhaustive]`; no `extra`, no serde).
- `src/control/handlers.rs:175-184` (built by struct literal).
- `src/types/macros.rs:126-144` (`extra_field!`); `src/types/hook.rs:52-54` (a flattened `extra` example).
- Tests: `tests/control_protocol.rs:1138` (assertion at `:1188`), `tests/types.rs:450`. Ledger: `parity/surface.toml:87`.

**Acceptance Criteria:**
- [ ] `ToolPermissionContext` has a public field `extra: serde_json::Map<String, serde_json::Value>`
- [ ] Given a request carrying `"protected_file":true`, `"hook_asked":true` and `"decision_reason_type":"rule"`, the callback reads those three keys in `extra` with their JSON values
- [ ] Given any request, `extra` holds none of `subtype`, `tool_name`, `input`, `permission_suggestions`, `tool_use_id`, `agent_id`, `blocked_path`, `decision_reason`, `title`, `display_name` or `description` when their values have the expected type
- [ ] Given `"title":5`, `title` is `None` and `extra["title"]` is `5`
- [ ] Given a request with only `subtype`, `tool_name` and `input`, the context equals `ToolPermissionContext::default()`
- [ ] The rustdoc of `extra` names the CLI versions that added the newest keys
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased`

#### US-087: Type the `PreSkillShellCommand` hook
**Description:** As a Rust application developer, I want a typed `PreSkillShellCommand` event, input and output so that I can approve or refuse the shell commands a skill runs without matching on `Unknown`.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-077

**Python reference:**
- **No Python counterpart:** `main:src/claude_agent_sdk/types.py:324-335` lists ten hook events without it.
- **main, the shapes the new types follow:**
  - `src/claude_agent_sdk/types.py`: `:347-535` (hook inputs), `:536` (`HookInput`), `:551-767` (hook-specific outputs), `:768` (`HookSpecificOutput`).
  - `src/claude_agent_sdk/_internal/query.py:348-372`: registration in the initialize request (`matcher`, `hookCallbackIds`, `timeout`, `onFailure`).

**Other upstream evidence:**
- **TS 0.3.334 `sdk.d.ts`:** `PreSkillShellCommandHookInput` and `PreSkillShellCommandHookSpecificOutput`.
- **CLI 2.1.334, input schema:** `hook_event_name`, `tool_name` (`Bash` or `PowerShell`), `tool_input.command`, `tool_use_id`, `command_name` and `invoked_by` (`user|claude|other`) are required; `command_source` is optional.
- **CLI 2.1.334, output:** `permissionDecision` is one of `allow|deny|ask|defer`; `deny`, `ask` and `defer` block; any `updatedInput` blocks.
- **CLI 2.1.334, matching:** matchers apply to `tool_name`; prompt and agent hooks are refused.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/types/hook.rs`:
  - `:19-43` (`HookEvent`, a `wire_enum!`).
  - `:396-419` (`HookInput`), `:426-447` (dispatch; failure becomes `Unknown` with a warning), `:493-504` (`hook_input_variants!`).
  - `:516-540` (`tool_name()`, `tool_input()`).
  - `:564-576` (`HookPermissionDecision`), `:1088-1110` (`hook_specific_outputs!`).
- `src/control/initialize.rs:121-156`.
- Tests: `tests/control_protocol.rs:1444`, `tests/types.rs:551`, `:567`, `:879`.

**Acceptance Criteria:**
- [ ] `HookEvent::PreSkillShellCommand` reads and writes the wire name `PreSkillShellCommand`, and `HookEvent::from("PreSkillShellCommand")` is no longer `Unknown`
- [ ] Given a hook registered under `PreSkillShellCommand` with matcher `Bash`, the initialize request lists it under that key with that matcher
- [ ] Given a `hook_callback` request with a full input, the callback receives `HookInput::PreSkillShellCommand` with `tool_name`, `tool_input` (`command`), `tool_use_id`, `command_name`, `command_source` and `invoked_by`
- [ ] `invoked_by` is a `wire_enum!` with `User`, `Claude` and `Other`, and an unknown value is kept as `Unknown(String)`
- [ ] `HookInput::tool_name()` and `tool_input()` return this variant's tool name and input
- [ ] `HookSpecificOutput::PreSkillShellCommand` with `Deny` and a reason serializes to `{"hookEventName":"PreSkillShellCommand","permissionDecision":"deny","permissionDecisionReason":"..."}`
- [ ] Given an input without `command_name`, the callback receives `HookInput::Unknown` and a warning is logged, as for other incomplete inputs
- [ ] The rustdoc of the output type states that `ask` and `defer` block like `deny`, that any `updated_input` blocks the command, and that the event needs CLI 2.1.332 or newer
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased`

---

### EP-020: MCP server secrets off the command line

With default options, the configurations of stdio, SSE and HTTP MCP servers reach the CLI in the initialize request, not on its command line. A CLI that cannot read them that way is refused with a message that names the opt-out.

**Definition of Done:**
- With `McpServers::Map` holding a stdio server whose `env` holds a token, the token appears in no argument of the CLI process.
- The pinned CLI lists the server in `mcp_status` (offline test).
- `McpServersDelivery::Argv` restores today's command line byte for byte.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`):
- **Folders:** `src/claude_agent_sdk/_internal/transport/`, `src/claude_agent_sdk/_internal/` (`query.py`) and `src/claude_agent_sdk/` (`types.py`).
- **No Python counterpart:** Python sends every server on the command line. This epic follows the TypeScript SDK 0.3.333 default, as a recorded difference.

#### US-088: Validate assumption: the pinned CLI reads MCP servers from the initialize request
**Description:** As the SDK maintainer, I want the initialize delivery checked against the pinned CLI, in the mixed case the crate will use, so that the default does not change on an unverified belief.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-077 (so the record names the pinned CLI 2.1.332)

**Python reference:**
- **main, `src/claude_agent_sdk/_internal/transport/subprocess_cli.py`:**
  - `:616-641`: a dict becomes `--mcp-config {"mcpServers":...}`, with SDK servers sent as `{"type":"sdk","name":...}` without `instance`.
  - `:649-650`: `--strict-mcp-config`.
- **main:** `src/claude_agent_sdk/_internal/query.py:375-391`: the initialize request carries `subtype`, `hooks`, `agents`, `excludeDynamicSections`, `systemPromptSnapshot`, `skills` and `forwardSubagentText`, and no servers.
- **main:** `src/claude_agent_sdk/types.py:2469` (`mcp_servers`) and `:2477` (`strict_mcp_config`).

**Other upstream evidence:**
- **TS 0.3.334 `sdk.mjs`, the split:** `if(bn.type==="sdk"&&bn.instance)KL.set(pt,bn);else Vm[pt]=bn`.
- **TS 0.3.334 `sdk.mjs`, the flag:** `WL=bt==="initialize"&&Object.keys(Vm).length>0&&!kb`, then `--await-initialize`.
- **Offline probe** on CLI 2.1.334: `mcp_servers_applied: true`, and `mcp_status` scope `dynamic`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/tests/offline_cli.rs`, run in CI by the `offline-cli` job ("Real CLI without the API", `.github/workflows/ci.yml:372`).
- `tests/transport.rs:1242`: writing raw frames through `SubprocessTransport`.

**Acceptance Criteria:**
- [ ] A new ignored test in `tests/offline_cli.rs` starts the pinned CLI with `--await-initialize` and an initialize request that carries one stdio server, and reads `"mcp_servers_applied":true`
- [ ] After that handshake, `mcp_status` lists the stdio server
- [ ] A second test sends an `http` server with a `headers` value in the initialize request and an SDK entry on `--mcp-config`, and `mcp_status` lists both servers
- [ ] On Linux, the second test finds the header value nowhere in `/proc/<pid>/cmdline` of the CLI (the check is gated with `cfg(target_os = "linux")`)
- [ ] A third test sends `mcpServers` as a JSON array: the CLI exits, and its stderr contains "initialize.mcpServers must be a JSON object"
- [ ] A fourth test sends servers in the initialize request without `--await-initialize`: the response carries `"mcp_servers_applied":false`
- [ ] `docs/validation/mcp-servers-over-initialize.md` records the date, the CLI version, the commands, and the four observed outputs
- [ ] Given the first or second test fails on the pinned CLI, the story ends `BLOCKED` with the record written, and the PRD changelog records that US-089 keeps `Argv` as the default

#### US-089: Deliver MCP servers in the initialize request by default
**Description:** As a Rust application developer, I want my MCP servers' configurations sent over stdin by default so that their tokens and headers are not readable in the process list.

**Priority:** P1
**Size:** L
**Dependencies:** Blocked by US-088

**Python reference:**
- **main, the command-line path this replaces:**
  - `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:616-641` and `:649-650`.
  - `src/claude_agent_sdk/_internal/query.py:375-391`: the initialize keys, to which `mcpServers` is added.
- **main:** `src/claude_agent_sdk/types.py:2469` (`ClaudeAgentOptions.mcp_servers`).

**Other upstream evidence:**
- **TS 0.3.334 `sdk.d.ts`:** the `mcpServersDelivery` documentation, with `'initialize'` the default and `'argv'` the opt-out.
- **TS 0.3.334 `sdk.mjs`:** non-SDK servers go in `mcpServers` of the initialize request; `--await-initialize` is added; `--mcp-config` is dropped for them; `--strict-mcp-config` stays.
- **TS warning code `CLAUDE_SDK_MCP_SERVERS_NOT_APPLIED`** on `mcp_servers_applied: false`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/command.rs:106-124` (`--mcp-config`).
- `src/types/config.rs`: `:611` (`McpServerConfig`), `:698-701` (`Sdk` on the wire), `:726` (`McpServers`).
- `src/control/initialize.rs`: `:41` (`McpBridges::from_servers`), `:166-191` (the initialize request).
- `src/control/mod.rs`: `:817-840` (the initialize response checks), `:843`.
- The option pattern of `forward_subagent_text` in `src/types/options.rs`: field `:106`, `Debug` `:193` and `:247`, `Default` `:303`, setter `:564`.
- Parity: `crates/parity-driver/src/options.rs:134`; `parity/drivers/python_driver.py:71`.

**Acceptance Criteria:**
- [ ] `ClaudeAgentOptions` has `mcp_servers_delivery` of a new `#[non_exhaustive]` enum `McpServersDelivery { Initialize, Argv }`, with `Initialize` as the default and a builder setter
- [ ] Given `McpServers::Map` with one stdio server and default options, the command line holds `--await-initialize` and no `--mcp-config`
- [ ] Given the same options, the initialize request holds `"mcpServers":{"<name>":<config>}`, where `<config>` equals what `--mcp-config` carries today for that server
- [ ] Given a map with one stdio server and one SDK server, `--mcp-config` carries only the SDK entry
- [ ] Given the same map, the initialize request carries only the stdio server
- [ ] Given the same map, the in-process server answers `tools/list` through the bridge
- [ ] Given a map with only SDK servers, the command line equals today's and holds no `--await-initialize`
- [ ] Given `McpServersDelivery::Argv`, the command line and the initialize request equal today's
- [ ] Given `McpServers::Json` or `McpServers::Path`, `--mcp-config` is used whatever the delivery, and the rustdoc says so
- [ ] Given `strict_mcp_config`, `--strict-mcp-config` stays on the command line with either delivery
- [ ] Given initialize delivery, the initialize request is the first line the CLI reads on stdin, for `query()` and for `ClaudeSdkClient`
- [ ] Given `"mcp_servers_applied":true` in the response, the session proceeds, and `ClaudeSdkClient::server_info()` exposes the field
- [ ] Given `"mcp_servers_applied":false`, the session proceeds, and one warning names the servers and `McpServersDelivery::Argv`
- [ ] The Rust parity driver uses `McpServersDelivery::Argv` unless a case names a delivery, so the existing cases still match Python

#### US-090: Refuse a CLI too old for initialize delivery
**Description:** As a Rust application developer on an older CLI, I want a clear error that names the opt-out so that I am not left with a session silently running without my MCP servers.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-089

**Python reference:**
- **No Python counterpart.** `main:src/claude_agent_sdk/_internal/query.py:375-391` sends no servers, so Python has no such check.

**Other upstream evidence:**
- TS 0.3.334 `sdk.mjs`, too-old texts:
  - On a response without the field: "This Claude Code ... is too old to read MCP servers over stdin, which is how this SDK sends them by default, so the session was ended and no further prompt was sent. Update ... to 2.1.326 or newer, ... or set mcpServersDelivery: 'argv', ...".
  - On `error: unknown option '--await-initialize'`: the hint "... needs Claude Code 2.1.326 or newer ...".

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/control/mod.rs:817-840` (the `hooks_applied` refusal through `Error::unsupported`, the model for this check).
- `src/error.rs`; `crates/fake-claude/src/scenario.rs` (`control_response`, `stderr`, `exit` steps).

**Acceptance Criteria:**
- [ ] Given servers sent by initialize and a response without `mcp_servers_applied`, `connect` fails with an error of kind `ErrorKind::Unsupported` whose message says the CLI is too old to read MCP servers over stdin, and names 2.1.326 and `McpServersDelivery::Argv`
- [ ] Given that refusal, no user message is written to the CLI's stdin
- [ ] Given a CLI that exits at startup with stderr `error: unknown option '--await-initialize'`, the error keeps kind `ErrorKind::Process` with that stderr, and its message ends with the same hint (2.1.326 and `McpServersDelivery::Argv`)
- [ ] Given a response without `mcp_servers_applied` while no server went through initialize (`Argv`, or SDK servers only), the session proceeds
- [ ] Given `query()` in the too-old case, the stream yields the same error before any message

#### US-091: Prove the delivery against the real CLI and record the difference
**Description:** As the SDK maintainer, I want the new default shown by the differential harness and by the real CLI so that the difference from Python is recorded and the delivery is proven end to end at no API cost.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-089

**Python reference:**
- `main:src/claude_agent_sdk/_internal/transport/subprocess_cli.py:616-641`: what the Python driver sends for the new case.

**Rust starting point:**
- `parity/differences.toml:57-62`: `[wire.stdio-server-type-key]`, location `arg --mcp-config ...`.
- `tests/offline_cli.rs`; `docs/parity.md`, generated.
- The parity cases with MCP servers, all in this repository: `parity/cases/mcp-initialize.json`, `mcp-servers-as-json-text.json`, `mcp-servers-as-path.json`, `every-cli-option.json`.

**Acceptance Criteria:**
- [ ] A new case `parity/cases/mcp-servers-over-initialize.json` holds a stdio server with an `env` value and an HTTP server with a header, and asks the Rust driver for the default delivery
- [ ] `parity-diff` reports the new case's differences (no `--mcp-config`, `--await-initialize`, `mcpServers` in the initialize request) only through new `[wire]` entries of category `deliberate`, whose reason names TS 0.3.333 and the command-line exposure
- [ ] `[wire.stdio-server-type-key]` is still used by the existing cases and is not reported stale
- [ ] Given a case that names an unknown delivery value, the Rust driver fails with an error that names the value
- [ ] A new ignored test in `tests/offline_cli.rs` connects a `ClaudeSdkClient` with a stdio server and default options to the pinned CLI, and `get_mcp_status()` lists that server
- [ ] On Linux, the same test finds the server's `env` value in no argument of the CLI process (`/proc/<pid>/cmdline`)
- [ ] The crate docs in `src/lib.rs` and `docs/migration.md` describe the option, the default, and the minimum CLI version 2.1.326 for initialize delivery
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` that states the new default, the opt-out, and the minimum CLI version

## Edge Cases & Error States

| # | Scenario | Trigger | Expected Behavior | User Message |
|---|----------|---------|-------------------|--------------|
| 1 | Two long projects share a prefix | `delete_session(alpha_id, beta)` | Not found; nothing deleted | The existing session-not-found error |
| 2 | One project under two hash variants | Sessions written by CLIs that hashed differently | Both directories listed; one entry per session id | None |
| 3 | Settings file is not an object, with a sandbox option | `settings` names a JSON array | Fails before spawning | "settings must be a JSON object" |
| 4 | `settings` in both the option and `extra_args`, with a sandbox | Caller passes both | The option is the base; the `extra_args` flag is not sent, as the branch does | None; the rustdoc of `extra_args` states it |
| 5 | Blank deny | `deny("")` | The CLI's sentence is sent | None |
| 6 | Error result, then `keep_alive`, then exit 1 | CLI waits on background work, then fails | `Error::ResultError` with the result | The result's error text |
| 7 | CLI older than 2.1.261 with initialize delivery | `unknown option '--await-initialize'` | Connect fails | The stderr line plus the opt-out hint |
| 8 | CLI 2.1.261 to 2.1.325 with initialize delivery | No `mcp_servers_applied` in the response | Connect fails before any prompt | "... too old to read MCP servers over stdin ... 2.1.326 ... McpServersDelivery::Argv" |
| 9 | CLI started without `--await-initialize` by a wrapper | `mcp_servers_applied: false` | Session proceeds | One warning naming the servers and the opt-out |

## Risks & Mitigations

| # | Risk | Probability | Impact | Mitigation |
|---|------|-------------|--------|------------|
| 1 | The new MCP default breaks users on a CLI older than 2.1.326 | Medium: `MINIMUM_CLI_VERSION` is 2.0.0 | Connect fails | US-090's error names the opt-out; changelog and migration guide state it; minor version bump |
| 2 | Upstream merges a branch with different rules than the ported ones | Medium | A recorded difference stays after a sync | Each entry cites branch and commit; `upstream-sync` reports `needs-port` with the new tests; entries are removed or rewritten then |
| 3 | Verifying candidates slows listing for long paths | Low: only for sanitized paths over 200 units | Extra file reads | The exact directory is not read; reading stops at the first matching file and at the first top-level `cwd` |
| 4 | The mixed MCP delivery (SDK entries on argv, others in initialize) misbehaves | Low to medium: unverified | Servers missing | US-088 validates it first and can keep `Argv` as the default |
| 5 | The paid end-to-end run costs money | Certain when run | About 0.80 USD a full run (`AGENTS.md`) | US-076 runs only the three tests, with the owner's go |
| 6 | The NFC assumption on the CLI side is wrong | Low | A decomposed non-ASCII path misses its directory | The same normalization as the Python branch; a test with a decomposed path documents the behavior |

## Non-Goals

- **Returning the mode in effect from `set_permission_mode`.** The CLI sends `{mode}`, and TS 0.3.334 exposes it, but Python returns `None` (`main:src/claude_agent_sdk/client.py:314`) and the change alters a public signature. See Open Questions.
- **Passing option values as `--flag=value`** (`origin/fix/flag-equals-value`). The CLI already binds a dash-leading value to its flag, and a port alone would add a `[wire]` entry for every value flag the differential cases send. It waits for upstream.
- **The typed sandbox configuration of `origin/fix/merge-sandbox-settings`:** `SandboxTlsTerminateConfig`, `SandboxFilesystemConfig`, `SandboxCredentialsConfig`, `SandboxCredentialFileEntry`, `SandboxCredentialEnvVarEntry`, `SandboxAwsPair`, `SandboxSigv4Config`, `SandboxRipgrepConfig` and the new fields. `extra` carries those keys until upstream fixes the names.
- **Sending settings, disallowed tools, managed settings or plugins in the initialize request.** The TS SDK offers them; only MCP servers are in scope.
- **The TS 0.3.334 filter of cancelled or interrupted results in subagent reads.** Neither Python `main` nor the branch does it.
- **Honoring `CLAUDE_CODE_PROJECT_DIR_NAME`** in session reads. It is an existing gap of both SDKs, unchanged from CLI 2.1.330 to 2.1.334.
- **Other CLI additions:** `BUN_ENABLE_CRASH_REPORTING=0` (TS-only), the hidden `--instruction-dirs` flag, and `startup_mark` on `keep_alive`.
- **Changing the `sdk-rs` entrypoint value** (the owner's decision of 2026-11-21).
- **Upstream contributions.** Opening pull requests or issues on the Python SDK is out of scope: the PRD covers the crate only.
- **Publishing a release:** the owner's.

## Files NOT to Modify

- `upstream/claude-agent-sdk-python/**`: read-only reference, moved only by `cargo xtask upstream-sync v0.2.189` in US-077.
- `/home/arthur/dev/claude-agent-sdk-python/**`: the Python checkout stays untouched; nothing is installed into it and nothing is written under it.
- `.github/workflows/actions.lock`: only through `gh actions-lock`.
- `Cargo.lock`: only through cargo.
- The `parity:table` region of `docs/migration.md` and the `parity:page` region of `docs/parity.md`: only through their xtask commands.
- `docs/research/*.md`, `docs/validation/entrypoint-label.md`, `docs/validation/entrypoint-billing.md`, `docs/validation/project-dir-naming.md`, `docs/validation/project-dir-naming-linux.md`: dated records; new findings go into new files.
- The workspace version, its copies, and the released sections of `CHANGELOG.md`: only through `cargo xtask release prepare`; entries go under `## Unreleased` by hand.
- The pinned version copies: only through `cargo xtask upstream-sync`.
- `tasks/prd-claude-agent-rust-sdk.md`, `tasks/prd-parity-hardening.md`, `tasks/prd-distribution-release.md` and their status files: other PRDs.
- The `[workspace.lints.clippy]` block of the root `Cargo.toml`, `clippy.toml`, and the 91.5% coverage floor in `.github/workflows/ci.yml`.
- The existing exit codes (64, 65, 66, 67) and init-frame keys (`fake_args`, `fake_env`, `fake_pid`) of `crates/fake-claude`.

## Open Questions

- **`set_permission_mode`.** Should it return the mode in effect, which the CLI may change (`manual` becomes `default`; a queued `auto` can be overtaken)? It changes a public signature and differs from Python. Owner to decide; nothing in this PRD depends on it.
- **The MCP delivery default.** Decided here as `Initialize` (Technical Decision 4), and the criteria of US-089 and US-091 follow it. The owner may overturn it for Python parity: then only the `Default` of `McpServersDelivery`, the default-options criteria of US-089, and the delivery that US-091's case asks for change.
- **Settings over initialize.** Should settings follow MCP servers into the initialize request? Settings can hold secrets in `env`. That is a follow-up PRD if wanted.
- **The next pin.** When should the pin move to an upstream tag that bundles CLI 2.1.333 or 2.1.334? It is handled by the regular watch; `keep_alive` and the new permission fields are tested with the fake CLI meanwhile.
- **The paid end-to-end run.** When does the owner approve it, for US-076 and to observe `keep_alive` and `PreSkillShellCommand` live? Nothing else waits on it.
[/PRD]
