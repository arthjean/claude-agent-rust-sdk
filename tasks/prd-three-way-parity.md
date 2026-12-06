[PRD]
# PRD: Three-way behavioral parity at 100/100 (`claude-agent-rust-sdk`)

## Changelog

| Version | Date | Author | Summary |
|---------|------|--------|---------|
| 1.0 | 2026-12-03 | Arthur Jean | Initial draft, from the three-way audit of 2026-12-03 (Python, TypeScript and Rust) |
| 1.1 | 2026-12-03 | Arthur Jean | US-094: against the reference CLI 2.1.335, the `offline-cli` test `the_pinned_cli_answers_the_handshake_and_reports_its_version` fails only on its version check (the CLI reports 2.1.335, the test expects `CLI_VERSION` 2.1.332). No aligned row covers that check, so none reopens; the job skips the test under row TR68 (gap, US-110), and US-098, which moves `CLI_VERSION` to the reference CLI, removes the skip. The other seven `offline_cli` tests and `project_directory_naming_matches_the_cli_without_calling_the_api` pass against 2.1.335 |
| 1.2 | 2026-12-04 | Arthur Jean | US-096: the themes D16 (`matcher: null` against a missing matcher) and D17 (the key order of `systemPromptSnapshot` and `excludeDynamicSections`) get tables of their own in `parity/behaviors.toml`, `R4` and `out` as the audit decides them (`actions-b.tsv`: out of score), instead of the `themes` of CT3 and CT5 that US-092 lists. CT3 and CT5 are `R2` rows aligned on what the keys hold, and US-095 lets a `typescript-differs` entry name only a gap or a row ruled R0, R1, R3b, R3c, R3d or R4, so the six entries of these two themes name D16 and D17. No score moves: an `out` row is not scored |
| 1.3 | 2026-12-04 | Arthur Jean | EP-021 review: US-098 gains the criterion that removes the `offline-cli` skip of `the_pinned_cli_answers_the_handshake_and_reports_its_version`, the story v1.1 names as the one that restores the test. The US-092 criteria of SE211 and SE213 name US-143 and US-146, the stories whose rows-closed lists hold them (they named US-142 and US-145, which close neither) |
| 1.4 | 2026-12-04 | Arthur Jean | EP-022: US-098 is BLOCKED on its external dependency. On 2026-12-04 the newest upstream Python tag is still `v0.2.189` (CLI 2.1.332); main bundles CLI 2.1.336 (`4aa51e4`) and adds a code change, `4a6e2d9` "pass option values to the CLI as --flag=value (#1501)", so the first tag that bundles 2.1.335 or newer will likely read `verdict: needs-port`, with that change overlapping US-102. npm already lists TypeScript 0.3.336. US-100 recorded CLI 2.1.335 in `docs/validation/entrypoint-labels-2.1.335.md`: `sdk-rs` occurs 0 times, `sdk-cli` is in the four switches the story names and lists the agents `sdk-py` lists, so US-101 proceeded |
| 1.5 | 2026-12-04 | Arthur Jean | EP-022, owner decision: the tested CLI is its own pin, apart from the Python tag. The crate bundles no CLI and the differential harness plays every SDK against `fake-claude`, so the CLI a Python tag bundles decides nothing the crate measures; waiting for that tag (US-098 as written) coupled `CLI_VERSION` to Python's release cadence. New command `cargo xtask cli-sync <2.1.N>` moves `CLI_VERSION`, its copies and the TypeScript SDK `0.3.N` that bundles it (`TS_SDK_VERSION`, `parity/drivers`, lockfile refreshed by npm with `--package-lock-only --ignore-scripts`), after checking that the registry's `0.3.N` declares `claudeCodeVersion` `2.1.N`. `upstream-sync <tag>` moves only the Python pin and refuses a tag that bundles a CLI newer than `CLI_VERSION`. US-098 is rewritten for this and done with `cli-sync 2.1.335`; the Python pin stays `v0.2.189` (CLI 2.1.332) until a tag carries code to port, `4a6e2d9` among it. The three-way `parity-diff` before and after the move gives the same 50 matching cases, so no row moves |
| 1.6 | 2026-12-04 | Arthur Jean | EP-022 review: the epic outcome and the third criterion of US-099 follow changelog 1.5. The outcome no longer has the Python pin name the tested CLI release (it bundles no newer one), and the TypeScript issue gives the `cargo xtask cli-sync 2.1.N` command instead of an `upstream-sync` move with a Python tag |
| 1.7 | 2026-12-04 | Arthur Jean | EP-023 review: the US-104 criterion on `parity/cases/thinking-tokens-zero.json` asked for one new `[wire]` entry, but the harness compares flags by name, so the case differs from Python at two locations, `arg --thinking` (Python absent) and `arg --max-thinking-tokens` (Rust absent), and a ledger entry matches one location. The criterion now asks for one entry per location, each naming R1 and the CLI's `MAX_THINKING_TOKENS` override |
| 1.8 | 2026-12-04 | Arthur Jean | EP-024 review: three departures. (1) US-110 defines "no subscriber" as `tracing::dispatcher::has_been_set()` returning false, but `tracing-core` 0.1.36 sets that flag in `set_default` too (`src/dispatcher.rs:849`), so the definition contradicts the third criterion (a `with_default` subscriber must still let the warning print). The crate reads the default dispatcher from a fresh thread, which sees the global default only (`src/warning.rs`); the first and second criteria are read with "no global default subscriber" in that sense. (2) US-107 says TypeScript's buffered tail holds at most 4,096 characters and the redaction reads that much; in `sdk.mjs` the buffer grows by a whole read past 4,096 and is redacted, then cut to 2,048, at each such step (`this.stderrTail=Fg(Fu(this.stderrTail),iL)`), so a secret longer than the quote is replaced whole. Redacting only the last 4,096 characters at the error quoted the last 2,048 characters of a 4,500-character bearer token in clear (`cli_output.rs::a_token_longer_than_the_quote_is_left_out_even_when_it_starts_far_back`, red before the fix). The crate now buffers as TypeScript does (`QuotedTail` in `src/transport/redact.rs`, fed in parts of at most 8 KiB); a redaction past the backtrack limit makes the session quote nothing. (3) D45 is a theme of row TR72, not a row, so it carries no `evidence` of its own: TR72 names the test of the fourth criterion, and the test of the fifth stands beside it. The review also rewrote the two `typescript-differs` entries `observed.ts-stderr-chunks-*` of `parity/differences.toml`, which said US-106 would rewrite them and which `parity-diff --typescript` reported stale: three `rust-more-robust` entries `observed.stderr-text-as-written-*` (row TR72) now record the lines Rust hands on as written |
| 1.9 | 2026-12-05 | Arthur Jean | EP-025 implementation: six departures. (1) `parity/behaviors.toml` `evidence` held one test, but US-112 names two per row; `xtask` now reads a string or a non-empty list (`xtask/src/parity/behaviors.rs`). (2) The R0(e) entry is `rust-more-robust` with no `rows`, since `rust-floor` needs an R0 row and none exists for the dropped-session guard. (3) US-111 removed `[behavior.separate-process-group]` and `[behavior.process-tree-ended]` instead of rewriting them, since US-112 removes them in the same epic. (4) The Windows "returns from `main`" test forgets its runtime and transport, because a dropped runtime kills the CLI and races the end of input. (5) The workspace policy test that needs a gap row with a story now picks one from the live ledger instead of the hard-coded TR87. (6) US-114 adds license exceptions to `deny.toml` for the TLS stack (ISC, BSD-3-Clause, CDLA-Permissive-2.0), and `rustls` 0.23.48 deprecates its `ring` provider for lacking post-quantum key exchange; the installer keeps it with an `#[expect(deprecated)]` whose reason states that the files are public and their integrity rests on the signature and the digest. The installer also refuses a signed manifest naming another version, as the CLI's updater does (`version_mismatch`). The Windows-only criteria ran on CI run 47580110350 (commit 5d55d4f), after three CI-found fixes: the Unix `PATH` split test now runs on Unix hosts only (the Unix split is the host's `split_paths`), two concurrent installs on Windows accept a `claude.version` already in place when replacing it is denied, and the discovery tests that empty `PATH` restore the environment. A security review also added a 1 MiB cap on the manifest and the sidecar, a cut-off of a binary longer than the signed manifest's `size` (2 GiB without one), and the refusal of a download base holding a user name or a password, which is never quoted in an error. |
| 1.10 | 2026-12-06 | Arthur Jean | EP-025 review: the six departures of 1.9 are kept, each proven by the final state (the Windows criteria on the Windows job of CI run 47580110350, commit 5d55d4f). One fix outside the stories' criteria: `docs/migration.md` still said the crate logs a warning when the CLI is not `CLI_VERSION`, a warning EP-024 removed; the sentence now says only that the crate is tested against `CLI_VERSION`. Two observations left to the owner: `install()` fetches the manifest and its signature on every call, so a program that calls it at each start fails offline even with the release in place (discovery still finds that release); and the embedded release key is checked against the 2.1.335 sidecar fixture only, so `cargo xtask cli-sync` does not detect a rotated key. |
| 1.11 | 2026-12-06 | Arthur Jean | EP-026 implementation: five departures. (1) Both stories rest on one internal notion, who starts the CLI (`Launch` in `src/types/options.rs`): a CLI the session starts gets the TypeScript form (MCP servers of a map and the system prompt in the initialize request), and a transport the application gave gets the Python form. A `SubprocessTransport` the application builds is such a transport, so with the delivery unset it writes the servers on `--mcp-config` and the prompt on `--system-prompt`, as Python's transport does; reading the unset delivery as `Initialize` there would have left the servers nowhere (no initialize servers from the custom-transport session, `--await-initialize` and no `--mcp-config` on its command line). (2) US-117 says nothing of custom transports: a custom transport receives no system prompt in the initialize request, as a Python custom transport receives none and as Rust behaved before (R2, the CT21 reasoning). (3) `docs/validation/system-prompt-over-initialize.md` found two boundaries: CLI 2.1.63 declares `systemPrompt` as a string, 2.1.110 as the list the crate and TypeScript send; a run against a local stand-in for the API shows 2.1.109 drops the list-form prompt and 2.1.110 applies it, so the warning names 2.1.110. (4) `[wire.ts-initialize-key-order-initialize-request-key-order]` (row D17, R4, out of score) is removed: with `appendSystemPrompt` now in the Rust request of `system-prompt-preset`, Python and Rust differ below that location, and the harness drops a key-order location only the TypeScript pairs report in that case (`xtask/src/differential/merge.rs`), so the entry went stale. (5) `cargo xtask semver-check` passes although `mcp_servers_delivery` changes type: `cargo-semver-checks` has no lint for a field type change, so the break rests on the `Breaking changes` entry of `CHANGELOG.md` and the next release must raise the minor version. The macOS and Windows halves of the 200,000-character criterion wait for CI. |
| 1.12 | 2026-12-06 | Arthur Jean | EP-026 review: the five departures of 1.11 are kept. One fix to the US-117 warning criterion: an unset system prompt now arms the warning too, since the session sends `[""]`, the empty prompt Python asks for with `--system-prompt ""` (upstream CHANGELOG #290), and a CLI older than 2.1.110 skips it and runs with its own default prompt; the criterion named only a set prompt or append text (`tests/system_prompt.rs::an_unset_prompt_on_a_cli_older_than_the_first_to_read_it_warns_once`). The e2e harness test `a_cli_older_than_2_0_0_logs_a_warning_when_a_session_starts` now expects that second warning beside the 2.0.0 one. The macOS and Windows halves of the 200,000-character criterion still wait for the CI `gates` job, so US-117 stays `IN_REVIEW`. |
| 1.13 | 2026-12-06 | Arthur Jean | EP-026 certified: the macOS and Windows halves of the 200,000-character criterion of US-117 pass on the `Quality gates` jobs of CI run 47648731466 (commit 885c7a8), whose every job is green, line coverage 93.65%. |
| 1.14 | 2026-12-06 | Arthur Jean | EP-027 implementation: four departures. (1) US-118: with the prompt written before the initialize answer, a session without hooks closed stdin right after it, before the answer, so the standard input now closes only once the handshake has ended (`wait_for_run_end_and_end_input` in `src/control/mod.rs`), as the TypeScript SDK closes it after the result; the existing test `query_fails_after_the_default_initialize_timeout_when_the_cli_never_answers` now expects the unheld prompt to be written. (2) US-120: TypeScript 0.3.335 runs a control request without `request_id` and answers it under an undefined id, success included (`handleControlRequest`); the crate answers the `error` the criterion asks for and runs no handler, since without an id the request can be neither cancelled nor matched. (3) US-122: a typed `SyncHookOutput` went through a `serde_json::Value`, so without `preserve-order` its keys were sorted, which contradicted the criterion on declaration order; hook outputs are now serialized straight into the answer frame. (4) US-121: a failed `SessionConfig::from_options` (now the malformed timeout variable) left the temporary config directory of a store resume behind; `ControlSession::prepare` removes it on any error after the load. |
| 1.15 | 2026-12-06 | Arthur Jean | EP-027 review: the four departures of 1.14 are kept. Three fixes the criteria did not name, each found by the review of the handshake (US-118): (1) a prompt stream that wrote nothing closed stdin right after the initialize request, before its answer (`stream_input` in `src/control/mod.rs` now waits for the handshake, test `an_empty_prompt_stream_keeps_the_input_open_until_the_initialize_answer`); (2) a `connect` cancelled while a `receive_messages()` stream polled during it held the session left the CLI running for as long as that stream lived (the guard of `ClaudeSdkClient::open` now closes the session on a detached task, test `a_cancelled_connect_closes_the_cli_although_a_message_stream_holds_the_session`), which the R0(e) guards this epic keeps forbid; (3) a successful `connect` emptied the connecting slot before it filled the connected one, so a concurrent control call could read `NotConnected` in between (the order is now reversed). Not applied: a held `interrupt` counts its wait for the initialize answer against its own 60 s timeout, so a handshake slower than 60 s (a large `CLAUDE_CODE_STREAM_CLOSE_TIMEOUT`) ends it with `ControlTimeout` although nothing was written. |

## Problem Statement

Only two official Claude Agent SDKs exist, for Python and for TypeScript. A Rust program that wants the Claude agent today goes through ACP (the Agent Client Protocol, which editors use to drive coding agents) or writes its own wrapper of the CLI. This crate is meant to be the Rust SDK: it runs the Claude Code CLI as a child process and speaks its JSON control protocol over stdio. The owner's target is the same observable behavior as the Python and TypeScript SDKs; the API may differ in shape, as it must in Rust.

The crate holds parity with Python only. Its ledgers (`parity/surface.toml`, `parity/tests.toml`, `parity/differences.toml`) and its differential harness (`xtask/src/differential/`) compare a Python driver and a Rust driver; `tasks/prd-parity-hardening.md:614` ruled out a TypeScript driver. The three-way audit of 2026-12-03 compared crate 0.3.1 (`868332f`), Python `main` `42ade7e` (code identical to tag `v0.2.189`, the submodule pin) and the TypeScript SDK 0.3.332 to 0.3.335. It measured 439 observable behaviors: what reaches the CLI (class W), what the application sees (A), files on disk (D), and the process lifecycle (L). It set apart 24 rows of API shape and 50 rows that only TypeScript has. Its rows, probes and evidence are in `~/.cache/claude-sdk-rust-audit/ts/`; the report for the owner is https://claude.ai/artifact/MFeSpd2yYFEczSBzTwvNnb. The audit shows three problems.

1. **A Rust developer who ports a Python or TypeScript program gets different behavior.**
   - Rust matches Python on 303 of 433 behaviors (70.0%), TypeScript on 190 of 425 (44.7%), and both on 137 of the 191 where they agree (71.7%).
   - On 83 behaviors Rust differs from every reference. Only 53 of these differences are written down with a reason that holds; 8 have a reason that does not hold and 22 are written nowhere.
   - Four are major:
     - The CLI does not know the `sdk-rs` entrypoint label, so it runs a Rust session as a non-SDK session (TR32).
     - No pinned CLI ships with the crate (TR48).
     - The MCP delivery default differed from TS 0.3.332 (CT14).
     - Servers delivered in the initialize request do not reach background sessions, and the crate does not say so (CT22).
2. **The maintainer cannot see the other reference.**
   - Python and TypeScript disagree with each other on 228 of the 439 behaviors (52%), so "same as Python" is not "same as the official SDKs".
   - TypeScript 0.3.333 changed a default with a breaking entry (`claude-agent-sdk-typescript/CHANGELOG.md:27`), and nothing in this repository could have noticed.
   - Five statements in the repository say things the audit disproved:
     - `crates/claude-agent-rust-sdk/src/control/mod.rs:74-78` ("The TypeScript SDK draws the same lines");
     - `crates/claude-agent-rust-sdk/src/mcp/server.rs:7-9`;
     - `crates/claude-agent-rust-sdk/src/mcp/rmcp_bridge.rs:20`;
     - `docs/migration.md:233` (TypeScript-only features out of scope);
     - `parity/differences.toml:69`.
3. **Features a TypeScript user relies on are missing.**
   - The TypeScript 0.3.335 package declares 243 public items. Of these, 68 exist only in TypeScript and meet clause R5 below: 44 features, and the typed inputs of 24 hook events, which are API shape (R4).
   - Rust has 2 of the 44, and accepts the 24 hook events as raw JSON.
   - 42 are missing, and so are 10 TypeScript-only behaviors of shared methods (for example `rewindFiles` with `dryRun`). Among the missing features are MCP elicitation, `setMcpServers`, `reloadPlugins`, `archiveSession` and `persistSession`.

**Why now:**
- Crate 0.3.1, released on 2026-12-03, already picks TypeScript over Python for the MCP default with no written rule for such choices, so each new divergence is decided case by case.
- The Python SDK bumped its bundled CLI three times since `v0.2.189` without a tag (`6c77545`, `c34ea6b`, `42ade7e`, now CLI 2.1.335), so the next pin move will cross a TypeScript breaking change the current tooling cannot see.
- The audit's line references and probes match the code today.

## Overview

This PRD makes the crate behave like both SDKs under one written rule, measured by a ledger that the build checks.

- **EP-021** brings the measuring instrument into the repository:
  - the rule;
  - a behavior ledger with one row per audited behavior;
  - a score command;
  - a TypeScript driver in the differential harness, run in CI.
- **EP-022** moves the pin to CLI 2.1.335 and sends an entrypoint label the CLI knows.
- **EP-023 to EP-031** close every gap the ledger lists, by area:
  - command line and environment;
  - CLI output;
  - process lifecycle;
  - initialize request;
  - control session;
  - message fidelity;
  - in-process MCP server;
  - session reads;
  - session writes and stores.
- **EP-032 to EP-034** add the TypeScript-only features in scope as opt-ins that change no default.
- **EP-035** certifies 100/100 and makes CI hold it there.

Identifiers continue the numbering of `tasks/prd-upstream-watch-2026-12.md`, which ends at EP-020 and US-091. Changes land under `## Unreleased` in `CHANGELOG.md`. Several stories change default behavior (stderr handling, process group, entrypoint label) or the type of a public field (`mcp_servers_delivery` becomes optional in US-116; absent counters read as `None` in US-125), so the next release is 0.4.0, the minor version that carries breaking changes in 0.x; the release itself is the owner's.

**References.** Every epic and story carries a Python reference block and a TypeScript reference block.

- **Python:** paths are relative to `/home/arthur/dev/claude-agent-sdk-python` at commit `42ade7e`. Its code equals tag `v0.2.189` (the submodule `upstream/claude-agent-sdk-python`) except `src/claude_agent_sdk/_cli_version.py`, so the same lines resolve in the submodule.
- **TypeScript:**
  - The repository `/home/arthur/dev/claude-agent-sdk-typescript` (tag `v0.3.335`) holds no SDK source. It has only `CHANGELOG.md`, `README.md` and `examples/session-stores/`, which includes a conformance suite; these are cited as `claude-agent-sdk-typescript/<path>:<line>`.
  - The SDK code ships only in the npm package `@anthropic-ai/claude-agent-sdk@0.3.335`, cited as `sdk.d.ts:<line>` (readable declarations and documentation) and as `sdk.mjs` with a quoted substring that `grep -F` finds exactly once (the bundle is minified).
  - Until US-094 lands, get the package with `npm pack @anthropic-ai/claude-agent-sdk@0.3.335 --ignore-scripts` in a scratch directory. A copy is at `~/.cache/claude-sdk-rust-audit/upstream/ts-335/package/`.
- **CLI:** the bundle `~/.local/share/claude/versions/2.1.335`, cited as `cli 2.1.335` with a quoted substring found by `LC_ALL=C grep -a -F`. It is searched as text only; running it against the API costs credits.
- **Rust:** paths are relative to this repository.

## Goals

| Metric | Baseline (2026-12-03) | Target | Measured by |
|---|---|---|---|
| Scored behaviors aligned under the rule | 294 of 437 (67.3%) when US-092 imports the ledger; 295 once US-093 records CT78 | 437 of 437 | `cargo xtask parity-score` (US-093) |
| TypeScript-only features in scope, implemented | 2 of 54 | 54 of 54 | same |
| Differences from either reference written nowhere | 22 | 0 | every row of `parity/behaviors.toml` records the three values and its rule clause (US-092) |
| Differential cases played by each driver | Python and Rust | Python, TypeScript and Rust; a case TypeScript cannot play names its reason | `cargo xtask parity-diff` (US-095) |

The baseline applies the rule below to the research tables (`~/.cache/claude-sdk-rust-audit/prd/actions-a.tsv`, `actions-b.tsv`, `ts-surface.tsv`). US-092 imports them into `parity/behaviors.toml` and must print these figures.
- **Behaviors (437 scored):**
  - 421 audit rows of the five areas: 439, less 17 rows of API shape (R4), less TR45, which R4 also takes out. Of these, 289 are aligned: 279 the audit found aligned (`ts/*/rows.md` and the action tables; TR23 is not, see US-103), the 9 rows clause R0 keeps (TR47, SE121, SE159, CT26, CT30, CT45, CT76, CT77, TY47), and TR65.
  - 9 rows the audit marked TypeScript-only that describe shared behavior, of which 2 are aligned (CT87, MC72).
  - 3 wire themes no row covers, of which 2 are aligned (D25, D50).
  - 4 rows found while writing this PRD (SE211 to SE214, SE212 aligned).
  - CT78 is a gap at import and aligned once US-093 records its guard.
- **TypeScript-only features (54 in scope):** 44 items of the 0.3.335 inventory and 10 TypeScript-only behaviors of shared items. Two are implemented: `mcpServersDelivery` and the `PreSkillShellCommand` hook.

## Parity Rule

The rule decides, for each observable behavior, what Rust must do. Clauses apply in order; the first that applies decides.

- **R0 Floor.** Rust keeps a guard that both references lack when the guard stops one of these, and an upstream branch, an upstream issue, or a Rust test shows the failure:
  - (a) a read or write outside the directory an operation targets;
  - (b) the loss of a transcript the CLI wrote;
  - (c) a frame the CLI turns into a request the API refuses;
  - (d) a tool call that runs without the permission callback or the hooks the program registered;
  - (e) the CLI process left running after the program closed, dropped or replaced its session, or a wait for an answer that can no longer come (the CLI's output has ended, or the CLI never reads the request);
  - (f) a CLI process that keeps privileges the program asked to drop, such as the parent's groups when the CLI runs as another user.

  The guarded behavior is the target, recorded in `parity/differences.toml` with the failure it stops.
- **R1 The CLI decides.** When the reference CLI (Technical Decision 1) settles the behavior, Rust follows the CLI. That covers:
  - a file format the CLI writes or reads;
  - a form its parser or its raw-argv scans treat differently;
  - a value it validates;
  - semantics its own text defines.
- **R2 Agreement.** When Python and TypeScript behave the same, Rust behaves the same. When Python has the path and TypeScript has no counterpart (such as a Python setting TypeScript never reads), Python is the agreement and decides; seven audit rows take this branch, written "R2 (sole reference)". A path only TypeScript has is not this branch: R5 decides it, as an opt-in.
- **R3 Divergence.** The first criterion that applies decides:
  - (a) Python's own code or comments say it mirrors TypeScript: follow TypeScript.
  - (b) One side drops, rewrites or fails on data the CLI or the program supplied, and the other keeps or handles it: follow the side that keeps it. This is the repository invariant "unknown wire data is kept".
  - (c) One side keeps credentials, environment, headers or tokens off surfaces other local users can read, or fails closed on a security control, and the reference CLI supports that path: follow that side.
  - (d) Otherwise: follow Python, the pin whose tests the port carries, and record the TypeScript difference.
- **R4 Out of score.** Some API shape changes no observable behavior, or the language or its package registry imposes it: names, types, sync or async, `Result` against exceptions, the wording of error texts, how a binary is distributed. Such a row is listed and not scored.
- **R5 TypeScript-only features.** A behavior only TypeScript has is in scope, as an opt-in Rust feature, when all three hold:
  - it is stable public API: declared in `sdk.d.ts`, with no `@alpha`, `@internal` or `@deprecated` tag, and no name or documentation that declares it experimental;
  - it works with a local CLI over stdio, not the browser SDK, the bridge or remote sessions;
  - it leaves default behavior unchanged.

  Otherwise it is excluded with a reason.

A row is **aligned** when Rust does what the rule selects. **100/100** means every scored row of `parity/behaviors.toml` is aligned and every TypeScript-only item in scope is implemented.

## Research Findings

1. **The references split.**
   - Python and TypeScript differ on 228 of 439 behaviors.
   - Where Python and TypeScript disagree on a session file format, TypeScript 0.3.335 matches the CLI 2.1.335, because the two share the listing reader. Examples: the `relocatedCwd` tail, `custom-title.json`, `continued-in`, tombstones under `<config>/state/deleted-transcripts` (`sdk.mjs` `` `function ate(){return ite(Bt(),"state","deleted-transcripts")}` ``).
   - Source: `~/.cache/claude-sdk-rust-audit/ts/sessions/rows.md`, `prd/actions-b.tsv`.
2. **The CLI settles some disputes itself.**
   - CLI 2.1.335 scans its raw arguments for flags such as `--agent-teams` and `--ignore-persisted-trust`, so a value passed as a separate argument can switch one on, while the `--flag=value` form never does (TR2).
   - When no label is set, it sets its own entrypoint: `s.set("CLAUDE_CODE_ENTRYPOINT",e?"sdk-cli":"cli")`.
   - It treats only `sdk-ts`, `sdk-py` and `sdk-cli` as SDK labels; `sdk-rs` occurs nowhere in the bundle.
   - Source: `prd/actions-a.tsv` rows TR2, TR15, TR32; `docs/validation/entrypoint-label.md`.
3. **Python says where it copies TypeScript.** Four Python comments state it:
   - `src/claude_agent_sdk/_internal/query.py:545`, the last-error reset;
   - `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:68-70`, cleanup at exit;
   - `subprocess_cli.py:697-701`, the equals form for dash-leading values;
   - `src/claude_agent_sdk/_internal/client.py:181-183`, the first prompt after initialize.
4. **TypeScript moved the MCP default.** TypeScript 0.3.333 made `mcpServersDelivery: 'initialize'` the default, marked **Breaking** (`claude-agent-sdk-typescript/CHANGELOG.md:27`). Its documentation accepts that such servers do not reach background sessions (CT22). Rust 0.3.1 already defaults to initialize delivery (EP-020).
5. **TypeScript's store tests check more than Python's.**
   - TypeScript's conformance suite (`claude-agent-sdk-typescript/examples/session-stores/shared/conformance.ts`) has five checks that the Rust suite, ported from Python's, lacks.
   - One of them requires `append([])` on a key never written to leave `load` empty (`conformance.ts:90-93`). The Python, TypeScript and Rust in-memory stores all create an entry instead (`src/claude_agent_sdk/_internal/session_store.py:64-66`; `crates/claude-agent-rust-sdk/src/session_store/memory.rs:125-137`). Python's suite checks the no-op only after a first append (`src/claude_agent_sdk/testing/session_store_conformance.py:109-113`).
   - Under R2 the Rust store keeps the references' behavior. The Rust suite gains the four other checks, which the Rust store already passes (US-149).
6. **The CLI is too large to ship in a crate.**
   - The CLI 2.1.335 binary for Linux x64 is 420,069,944 bytes (the file the official installer writes to `~/.local/share/claude/versions/2.1.335`).
   - crates.io refuses packages over 10 MB (Cargo book, "Publishing on crates.io").
   - Python ships the CLI in its wheel and TypeScript in its npm package. Rust can match what that gives a program, the pinned CLI found before `PATH`, but not how it is shipped.
7. **`sdk-rs` changes what a session gets.** CLI 2.1.329, measured offline (`docs/validation/entrypoint-label.md`):
   - With `sdk-rs`, the `init` message lists the `claude-code-guide` agent that a Python session does not get.
   - API requests carry the interactive CLI's client platform.
   - Calls under `sdk-rs` were not paid from the monthly API credit of a subscription plan (`docs/validation/entrypoint-billing.md`).
   - `sdk-cli` matched Python on the `init` agents. The two remaining differences are request attributes reserved for `sdk-ts` and `sdk-py`, and the telemetry label (`tasks/parity-audit-2-decisions.md:92-97`).
8. **Upstream tags only code changes.**
   - `v0.2.186` to `v0.2.189` came out between 2026-11-19 and 2026-11-25.
   - Since then three CLI bumps landed on `main` without a tag.

## Assumptions & Constraints

**Assumptions:**

| # | Assumption | Risk | Validation |
|---|---|---|---|
| A1 | `sdk-cli` still gives a Rust session the SDK behavior a Python session gets on CLI 2.1.335 (measured on 2.1.329). The 2.1.335 bundle reserves two more switches to `sdk-ts` and `sdk-py`: the source of the model choice (`sdk_option`) and the publication context (`sdk`) | High: it decides the default label | US-100 (offline, no API) before US-101 |
| A2 | The next Python tag bundles CLI 2.1.335 or newer, and its code changes since `42ade7e`, if any, are small enough for one port story | Medium: no tag for 8 days | US-098 waits for the tag. Only the certification (US-173) depends on it, so 100/100 waits for the tag too. If the tag's code changes need porting, US-098 ends BLOCKED and names the port story to add |
| A3 | npm keeps `@anthropic-ai/claude-agent-sdk@0.3.335` downloadable with its published `sha512` integrity | Low | US-094 checks the integrity and makes CI cache the package |
| A4 | Date strings outside the ECMAScript format parse the same under V8 (the audit probes) and JavaScriptCore, the engine of the Bun runtime the CLI ships with | Low: a probe on 2026-12-03 found Bun 1.4.4 and Node 26.14 agreeing on 31 date strings (the 22 audit cases and 9 more; its outputs were not kept, and US-139 reruns it under the CLI's Bun 1.4.6 and records it), under both `TZ=Europe/Paris` and `TZ=UTC` | US-139 writes a dated record under the CLI's Bun release and pins only the cases it confirms |
| A5 | Audit rows marked unconfirmed (Windows rows, macOS process timing) behave as the code reading says | Medium | the stories that close them test under `cfg` on the CI matrix (Linux, macOS, Windows) |
| A6 | Whether `sdk-cli` calls draw on subscription plan credits | Unknown | only a paid call can tell; listed as an open question |
| A7 | With no home directory and no `CLAUDE_CONFIG_DIR`, the TypeScript session functions throw (inferred from Node's `os.homedir()` contract, not probed) | Low: the target is Python's failure either way; the answer only sets SE188's clause, R2 if TypeScript throws, R3(d) if not | US-140 probes TypeScript 0.3.335 first and records the result |
| A8 | The offline answers of CLI 2.1.335 that EP-033 expects were read from `sdk.d.ts`, not run: the `set_mcp_servers` result (`removed`), the warning for an unknown server in the permission override, the mode `set_permission_mode` returns, and the file `update_settings` writes (`.claude/settings.local.json`, inferred) | Medium | each story's first offline test confirms its answer against the reference CLI; a different answer changes the criterion before the code, and is noted in the story |

**Constraints:**
- `AGENTS.md` "Stop for the owner":
  - no real API call without the owner's go;
  - no publishing;
  - nothing posted on GitHub;
  - the 91.5% coverage floor and the lint levels stay.
- MSRV 1.88.
- Public types are `#[non_exhaustive]`.
- Unknown wire data is kept.
- `unsafe` lives only in `src/process/sys.rs`.
- Only doc comments in `src/`.
- Every Cargo feature is described in `src/lib.rs`.

## Technical Decisions

1. **Reference versions.**
   - **Options:** keep TypeScript 0.3.332, which matches the pinned CLI 2.1.332; or use 0.3.335, which matches the CLI Python `main` bundles.
   - **Evidence:** 0.3.333 changed the MCP default, and every row was classified at 0.3.335.
   - **Choice:** TypeScript 0.3.335, CLI 2.1.335, and Python `42ade7e`. `TS_SDK_VERSION` becomes a pinned copy that must equal `0.3.<patch of CLI_VERSION>` once US-098 moves the pin.
   - **The reference CLI** is the CLI that `TS_SDK_VERSION` bundles: 0.3.N bundles 2.1.N, so 2.1.335. Clause R1 reads it, every story's "pinned CLI" means it, and from US-094 on the offline gate and the `offline-cli` CI job install it. `CLI_VERSION` stays 2.1.332 until US-098 moves the pin to a Python tag that bundles the same release, after which the two are equal.
2. **The pin move.**
   - **Options:** extend `upstream-sync` to accept an untagged commit; or wait for a tag.
   - **Evidence:** `xtask/src/release/sync.rs:150-186`, the upstream watch, and the policy tests are all tag-based.
   - **Choice:** wait for the next tag (US-098), whatever CLI it bundles at 2.1.335 or later, and rerun the three-way harness to reclassify the rows the move changes.
3. **The rule.**
   - **Options:** Python alone, as today; TypeScript alone; or the ordered rule above.
   - **Evidence:**
     - Python alone leaves 228 TypeScript divergences unexamined.
     - TypeScript alone discards the pin whose tests the port carries.
     - R0 to R3 resolve every row of the research tables (`prd/actions-a.tsv`: 194 rows; `prd/actions-b.tsv`: 186 rows), with the ambiguous ones listed there.
   - **Choice:** the ordered rule above.
   - R0 is new against the audit's rule. Without it, the rule would make Rust worse than it is today:
     - R2 would remove two path guards (SE121, `x/../../secret` in a store subagent id; SE159, a mirror path through a linked projects directory).
     - R2 would send a blank deny that the CLI turns into a tool result the API refuses (D24; the upstream branch `fix/empty-deny-message`).
     - R3(a) would write a prompt before the initialize answer even when hooks or a permission callback are registered, so a failed initialize runs that prompt unguarded (CT10).
     - R2 and R3(d) would leave the previous CLI running on reconnect (CT76) or after a failed start (CT78), and wait for answers that can no longer come (CT26, CT30, CT77).
     - R2 would let a CLI started as another user by a root parent keep root's group and supplementary groups (TR47).
   - R0 stays narrow: it keeps only the six kinds of guard it lists, each shown by a test, and every row it decides is listed in `parity/differences.toml`.
4. **Measure inside the repository.**
   - **Options:** keep the audit as an outside report; or bring it in as `parity/behaviors.toml` with a score command and a TypeScript driver.
   - **Evidence:**
     - `parity-check` already keeps the Python ledgers honest.
     - The Python-only harness missed the TypeScript 0.3.333 default.
     - The audit's TypeScript driver already played the differential cases against the fake CLI, except 6 (`~/.cache/claude-sdk-rust-audit/ts/wire/`).
   - **Choice:** bring it in (EP-021). This departs from the non-goal "A TypeScript driver" of `tasks/prd-parity-hardening.md:614`.
5. **Entrypoint label.**
   - **Options:**
     - keep `sdk-rs`, the owner's decision of 2026-11-21 (`tasks/parity-audit-2-decisions.md:78`);
     - send `sdk-cli`;
     - send `sdk-py` (ruled out: it reports Rust sessions as Python ones).
   - **Evidence:**
     - R1, and Research Finding 7.
     - The decision document already recommended `sdk-cli` as the interim label (`tasks/parity-audit-2-decisions.md:92`).
   - **Choice:** `sdk-cli` by default, and `sdk-rs` when the caller sets `CLAUDE_CODE_ENTRYPOINT` through the `env` option.
   - **Safeguards:**
     - US-100 revalidates A1 first.
     - The owner's request that Anthropic add `sdk-rs` (A1 of the audit) stays open. Once the CLI knows `sdk-rs`, a pin move restores it.
   - This overturns the owner's interim choice, so it leads the list of decisions to review.
6. **MCP delivery.**
   - **Evidence:**
     - At TypeScript 0.3.335, Python sends servers on the command line and TypeScript in the initialize request.
     - R3(c) selects the side that keeps server `env` and `headers` off the command line.
   - **Choice:** keep initialize delivery as the default and complete it to the TypeScript 0.3.335 level (US-116):
     - the `--sdk-url` fallback;
     - the boolean check of `mcp_servers_applied`;
     - no servers through a custom transport unless the delivery is set;
     - the background-session limit documented.
7. **Rust-only process protections become opt-in.**
   - **What:** the separate process group, the process-tree kill, `PR_SET_PDEATHSIG` and the kill-on-close job.
   - **Evidence:** R2, since both references signal the child only. The separate group causes the stop-on-terminal-output hang (TR88) and keeps Ctrl+C from the CLI (TR87).
   - **Choice:** the defaults follow the references: the CLI shares the program's process group and console, gets no parent-death signal and no kill-on-close job, and only the CLI itself is signaled. Clause R0(e) keeps one guard both references lack: a session, transport or runtime dropped without `close()` still ends the CLI process (EP-025). The tree kill stays available on request (US-111).
8. **The pinned CLI.**
   - **Evidence:** shipping the CLI inside the crate is impossible (Research Finding 6) and is out of score (R4).
   - **Choice:** an opt-in installer puts `CLI_VERSION` into the directory that discovery already checks before `PATH`, and verifies the checksum as `.github/scripts/install-cli.sh` does (US-114).
9. **TypeScript-only scope** (inventory: `prd/ts-surface.tsv`, 249 lines).
   - In scope: 54 features, made of 44 inventory items and 10 TypeScript-only behaviors of shared items (for example `rewindFiles` with `dryRun`, `listSessions` with `includeProgrammatic`).
   - Typed inputs for 24 hook events are out of score (R4) and kept as a P2 story (US-172).
   - 48 features are excluded with reasons. 33 are inventory items:
     - 14 unstable: 12 `@alpha`, `setMaxThinkingTokens` (`@deprecated`), and `usage_EXPERIMENTAL_*`, which R5 now excludes by name;
     - 17 not public;
     - 2 remote-session items.
   - The other 15 are the browser and bridge entry points, 12 rows the audit marked TypeScript-only whose behavior R5 excludes, and the values SE203 derives (`tool_result_meta`, `names_plan_file`).
   - Items tagged `@alpha` in TypeScript that Python offers as stable stay shared rows under R2 and R3: `sessionStore`, `loadTimeoutMs`, `taskBudget`, `InMemorySessionStore`, `importSessionToStore`, `foldSessionSummary`.
   - Two calls on borderline items:
     - `readFile` works over stdio, so it is in scope.
     - `startup()` is R4: `connect()` followed by `query()` gives the same warm start.
10. **Rows settled here, with no story.**
    - CT87 and MC72 are R3(d): TypeScript sends in-process MCP manifests in the initialize request and Python does not. Rust stays with Python, and US-092 records the TypeScript difference.
    - CT90 (control methods on a one-shot `query()`) is R4.
    - CT88, CT89, TY37, TY49, MC11, MC12 and SE208 are R5-excluded, with the reasons in the research tables.

## Quality Gates

These commands must pass for every user story:
- `cargo fmt --all --check` - formatting
- `cargo clippy --workspace --all-targets --all-features --no-deps -- -D warnings` - lint policy
- `cargo check -p claude-agent-rust-sdk --examples` - the examples build
- `cargo test --workspace --all-features` - unit, integration, fake-CLI and repository policy tests
- `cargo test -p claude-agent-rust-sdk --no-default-features --features testing` - the build without default features
- `cargo doc --workspace --all-features --no-deps` with `RUSTDOCFLAGS="-D warnings"` - documentation builds
- `cargo xtask parity-check --deny-pending` - ledgers complete, every Rust path exists, generated pages fresh (from US-093 on, it also validates `parity/behaviors.toml`)

From US-093 on, for every story that closes rows:
- `cargo xtask parity-score` - the story's rows count as aligned, and no row an earlier story closed is a gap again

For stories that change what reaches the CLI, `parity/`, `crates/parity-driver` or `crates/fake-claude`:
- `cargo xtask parity-diff` - every differential case matches its ledger entries, none is stale (Python 3.10+ with `parity/requirements.txt` through `PARITY_PYTHON`); from US-097 on, `cargo xtask parity-diff --typescript`, as CI runs it (Node and the pinned TypeScript package too)
- `cargo xtask parity-diff --coverage` - the option coverage does not shrink

For stories that add or change a public item:
- `cargo xtask semver-check` - the change is classified as intended, with no unintended break

For stories that run the real CLI offline (no API cost):
- `CLAUDE_CLI_INSTALL_DIR=<scratch dir> bash .github/scripts/install-cli.sh <reference CLI version>` (2.1.335, Technical Decision 1), then `CLAUDE_AGENT_RUST_SDK_TEST_CLI=<scratch dir>/claude cargo test -p claude-agent-rust-sdk --all-features --test offline_cli -- --ignored` - never over the owner's `~/.local/bin/claude`

For stories that touch `xtask`, a pinned copy, or a workflow:
- `cargo test -p xtask` - the xtask tests, which the commit script skips
- `gh actions-lock --verify` - every action stays locked (workflow changes)

For stories that add or bump a dependency:
- `cargo deny check licenses advisories bans sources` - licenses and advisories
- `cargo +1.88.0 check --workspace --all-features --locked` - the MSRV still builds, with the declared minimum versions

## Epics & User Stories

### EP-021: Three-way parity instrument

The repository measures how closely `claude-agent-rust-sdk` behaves like both official SDKs instead of stating it. A hand-edited ledger, `parity/behaviors.toml`, holds every behavior the 2026-12-03 audit measured and every TypeScript-only item of TS 0.3.335, each with the clause of the parity rule that decides it and its status. `cargo xtask parity-score` turns the ledger into a score per area and in total, and fails in its strict mode while a gap remains. The differential harness plays every case through the Python, TypeScript and Rust SDKs against `fake-claude`, the TypeScript SDK installed from a lockfile whose integrity npm verifies, and CI fails on any wire or journal difference that `parity/differences.toml` does not explain. Every later story of this PRD closes named rows of this ledger.

**Definition of Done:**
- `parity/behaviors.toml` holds 482 `[behaviors]` tables and 138 `[features]` tables, each behavior scored once, the rule is written at its top, and `cargo xtask parity-check` rejects a malformed table, an `evidence` that names no test or case (the literal `audit-2026-12-03` is accepted only on a key of `parity/behaviors-baseline.txt`), a `story` that names no story of this PRD, and an `aligned` R0 row that no `parity/differences.toml` entry names in its `rows`.
- `cargo xtask parity-score` prints aligned over scored rows per area, in total, and for the features; `--deny-gaps` exits non-zero while a `gap` remains; the generated region of `docs/parity.md` shows the same numbers.
- `cargo xtask parity-diff --typescript` plays every case through three drivers, the TypeScript one on `@anthropic-ai/claude-agent-sdk` at `TS_SDK_VERSION`, and prints each difference with its Python, TypeScript and Rust values.
- Every TypeScript difference is explained in `parity/differences.toml`; the CI `differential` job fetches the package through a cache and runs the three drivers with a pinned Node, and the `parity` job prints the score, on every pull request, with no secret.
- The `offline-cli` job runs the real CLI that `TS_SDK_VERSION` bundles, the reference CLI.
- Only the rows `parity/behaviors-baseline.txt` lists may cite `audit-2026-12-03` as evidence.
- This epic departs from the non-goal "A TypeScript driver" of `tasks/prd-parity-hardening.md:614`, which that PRD scoped out; that file is not edited.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`; its code equals the submodule pin `v0.2.189` except `_cli_version.py`):
- `src/claude_agent_sdk/_cli_version.py:3`: the one line where main differs from the pin (`__cli_version__ = "2.1.335"`), so a Python value the ledger records holds for both.
- `src/claude_agent_sdk/__init__.py:648`: `__all__`, the public API the Python driver plays.

**TypeScript reference** (`@anthropic-ai/claude-agent-sdk@0.3.335`, `/home/arthur/.cache/claude-sdk-rust-audit/upstream/ts-335/package/`):
- `claude-agent-sdk-typescript/CHANGELOG.md:9`: 0.3.335 "Updated to parity with Claude Code v2.1.335", the release the rule names.
- npm `package.json:103`: `"claudeCodeVersion": "2.1.335"`.
- `sdk.d.ts:3689` (`query`) and `:2177` (`pathToClaudeCodeExecutable`): the entry point the TypeScript driver plays.

**Rust starting point:**
- `xtask/src/differential/mod.rs:339-383` (`run_case`, two sides), `:435-446` (`drivers`); `xtask/src/differential/ledger.rs:151-163` (`RawEntry`, `deny_unknown_fields`).
- `xtask/src/parity/mod.rs:420-484` (`parity-check`), `xtask/src/parity/page.rs:20-31` (the generated region and the claims it forbids by hand).
- `parity/drivers/python_driver.py`, `parity/README.md`, `.github/workflows/ci.yml:190-210` (job `parity`) and `:217-257` (job `differential`).
- Audit sources, outside the repository, under `/home/arthur/.cache/claude-sdk-rust-audit/`: `ts/{transport,control,mcp,types,sessions}/rows.md`, `prd/actions-a.tsv`, `prd/actions-b.tsv`, `prd/ts-surface.tsv`, and `ts/wire/` (`ts_driver.mjs`, `harness.patch`, `run-pair.sh`, `tables.md`).

#### US-092: Write the rule and import the behavior ledger
**Description:** As the SDK maintainer, I want every behavior the three-way audit measured written once in a ledger the repository validates, each row with the clause of the rule that decides it and its status, so that every later story closes named rows and the score is counted, not claimed.

**Priority:** P0
**Size:** L
**Dependencies:** None

**Python reference:**
- `src/claude_agent_sdk/_cli_version.py:3`: main `42ade7e` differs from the pin `v0.2.189` only here, so clause R3(d), "follow Python, the pin whose tests the port carries", reads the pin.
- The audit rows cite Python line by line (`python_ref` of `actions-a.tsv`, `refs_python` of `actions-b.tsv`); the ledger keeps the observed value, not the line.

**TypeScript reference:**
- `claude-agent-sdk-typescript/CHANGELOG.md:9`: TS 0.3.335 matches CLI 2.1.335, the release rule R2 and R3 compare against.
- `sdk.d.ts:232`: an `@alpha` tag, one of the three tags (`@alpha`, `@internal`, `@deprecated`) that clause R5 excludes.

**Rust starting point:**
- `parity/surface.toml:1-21`: a ledger that writes its decision rule in its header comment, the convention this ledger follows.
- `xtask/src/differential/ledger.rs:86-111`: TOML tables read with `deny_unknown_fields`, the model for the loader.
- `AGENTS.md`, section "Parity ledgers": the list of hand-edited ledgers.
- Sources: `rows.md` of the five areas (513 rows with the P, T and R cells, the class and the verdict, 50 of them `TS-only`, TS1 to TS21 included), `actions-a.tsv` and `actions-b.tsv` (rule, target and status of every row whose verdict is not `=`, and 38 of the 50 wire themes), `ts-surface.tsv` (249 items of the TS 0.3.335 surface with their verdict and story group), `ts/wire/tables.md` (all 50 wire themes D01 to D50 with their class and values; D31 to D41 and D44 appear only there).

**Acceptance Criteria:**
- [ ] Given `parity/behaviors.toml`, when its header comment is read, then it states the references (the Python submodule pin; the TypeScript npm release whose bundled CLI is the reference CLI, named by version nowhere but `TS_SDK_VERSION`), the clauses R0 to R5 in their order with the wording of the PRD's rule section (R0 with its six guards, (a) to (f)), and the definition of an aligned row
- [ ] Given a table, then `rule` is one of `R0`, `R1`, `R2`, `R3a`, `R3b`, `R3c`, `R3d`, `R4`, `R5` and `R5-excluded`, and a fixture table whose rule is `R0` loads without a problem
- [ ] Given the file, when its `[behaviors]` tables are counted, then it holds one table per row of the five `rows.md` files whose verdict is not `TS-only` (463), one per `TS-only` row that the rule decides as a behavior and not as a TypeScript-only feature (TS16, SE203, SE204, SE205, SE206, SE209 and SE210 under R1 or R3, CT87 and MC72 under R3(d), CT90 under R4: 10), one per wire theme that no row scores (D05, D25, D27, D42 and D50, area `wire`: 5), and one per row the PRD adds after the audit files (SE211 to SE214: 4): 482 tables
- [ ] Given a wire theme of `actions-b.tsv` that rows score, then it has no table of its own and its id is listed in the `themes` key of each row that scores it: D01 TR35, D02 TR32, D03 TR33, D04 TR39, D06 TR34, D07 TR40, D08 and D09 CT24, D10 TR2, D11 TR10, D12 and D13 TR3, D14 CT7, D15 CT2, D16 CT3, D17 CT5, D18 CT69, D19 TR6, D20 TR24, D21 CT44, D22 TY44, D23 TY48, D24 CT45, D26 TY43, D28 CT50, D29 CT47, D30 CT23, D45 TR72, D46 CT97, D47 TY10, D48 TR27, D49 TR21, and D43 on the feature CT86
- [ ] Given the twelve themes of `ts/wire/tables.md` that `actions-b.tsv` leaves out, then each is listed in the `themes` key of the rows that score it: D31 MC70, D32 MC38, D33 MC3, D34 MC2, D35 MC4, D36 MC53, D37 MC26, MC44 and MC52, D38 MC46, D39 MC30, MC31 and MC32, D40 MC23 and MC28, D41 MC61, D44 TY33
- [ ] Given the file, then each of the 50 themes D01 to D50 of `ts/wire/tables.md` is either a `[behaviors]` table or listed in at least one `themes` key, and none is left without a disposition
- [ ] Given a theme whose TSV status differs from its row's (D12 and D13 `aligned` under R3(d) while TR3 is a `gap` under R3(b); D26 `aligned` under R1 while TY43 is a `gap` under R3(b)), then the row's status and rule decide, and the theme adds nothing to the score
- [ ] Given the file, when its `[features]` tables are counted, then it holds one table per item of `ts-surface.tsv` whose verdict is `in-scope`, `in-scope-done`, `in-scope-raw`, `R4`, or starts with `excluded:` (115; the 133 `shared` items and the `inventoried` entry point are not imported), and one table keyed by the audit id per `TS-only` row decided by R5 or R5-excluded that no imported item describes: TS1, TS11, CT85, CT86, MC10, MC41, MC71, TY46, SE201 and SE202 (R5), and TS5, TS13, TS15, TS19, TS20, CT88, CT89, MC11, MC12, TY37, TY49 and SE208 (R5-excluded), plus `SE203-derived-values`: 138 tables
- [ ] Given a `TS-only` row that an imported item describes, then it has no table of its own and its id is listed in the `audit` key of that item: TS2 on TS-116, TS3 on TS-110, TS4 on TS-111, TS6 on TS-050, TS7 on TS-096, TS8 on TS-094, TS9 on TS-049, TS10 and SE207 on TS-073, TS12 on TS-098, TS14 on TS-107, TS17 on TS-229 and TS-230, TS18 on TS-065, TS21 on TS-047, MC73 on TS-142, SE200 on TS-021 and TS-022, CT83 on the fifteen EP-033 items (TS-119, TS-122, TS-123, TS-125 to TS-128, TS-132 to TS-136, TS-138, TS-142, TS-145), and CT84 on the S5 and S6 items (TS-069, TS-070, TS-071, TS-227, TS-228)
- [ ] Given an alias whose TSV status differs from its item's (TS3, TS4, TS6, TS7, TS8, TS9, TS10 and TS14 `aligned`, their items `in-scope`), then the item's status decides, so no behavior is scored twice with two verdicts
- [ ] Given the values `tool_result_meta` and `names_plan_file` that TS 0.3.335 adds to session messages, then a table `[features.SE203-derived-values]` holds them with `area = "sessions"`, `rule = "R5-excluded"`, `status = "excluded"` and the reason "TS computes them from the entry's content (`...b.length>0&&{tool_result_meta:b}`, `{names_plan_file:l}`); the content they derive from reaches the application unchanged"
- [ ] Given row SE203, then it covers the fields the CLI writes on entries (`timestamp`, `isCompactSummary`, `is_meta`, `isQueuedCommand`, `origin`, and `toolDenialUnanswered`, written by CLI 2.1.335 `toolDenialUnanswered:hco(Ds)` and copied by TS `o=n$(e.toolDenialUnanswered)`), under `rule = "R3b"`, `status = "gap"` and `story = "US-137"`
- [ ] Given a `[behaviors]` table, then it holds `area`, `class` (`W`, `A`, `D`, `L` or `S`), `behavior`, `python`, `typescript`, `rust`, `rule`, `target` and `status`, the three values taken from the P, T and R cells of `rows.md`, or from the TSV row for a theme, with `n/a` for a side the source does not describe, and `themes` when it scores a theme
- [ ] Given a `[features]` table, then it holds `area` (the item's `kind`, or the `rows.md` area for a table keyed by an audit id), `behavior`, `typescript` (the `sdk.d.ts` line, or the audit row's T cell), `rust`, `rule` and `status`, `audit` or `themes` when the criteria above give them, and no `class`, `python` or `target`
- [ ] Given a `rows.md` row of class `S`, then its table holds `rule = "R4"` and `status = "out"`
- [ ] Given a row whose verdict is `=` and whose class is not `S`, then its table holds `rule = "R2"` and `status = "aligned"`
- [ ] Given row SE211 (the fork cut aware of compaction, the cutoff matched on `source_uuid`), then it holds `area = "sessions"`, `class = "D"`, `rule = "R1"`, `status = "gap"` and `story = "US-143"`
- [ ] Given row SE212 (the `type` key of an imported sidecar, kept last so a stray key cannot shadow it, `src/claude_agent_sdk/_internal/session_import.py:115-117`), then it holds `area = "sessions"`, `class = "D"`, `rule = "R3d"`, `status = "aligned"`, the TypeScript difference in `typescript`, and `evidence = "crates/claude-agent-rust-sdk/tests/session_store_helpers.rs::a_type_key_in_a_sidecar_cannot_replace_the_agent_metadata_marker"`
- [ ] Given row SE213 (a sidecar read error other than ENOENT, which TypeScript warns about and skips), then it holds `area = "sessions"`, `class = "A"`, `rule = "R3a"`, `status = "gap"` and `story = "US-146"`
- [ ] Given row SE214 (the uuid remap inside `compactMetadata` of a fork), then it holds `area = "sessions"`, `class = "D"`, `rule = "R1"`, `status = "gap"` and `story = "US-141"`
- [ ] Given the TypeScript conformance suite (`claude-agent-sdk-typescript/examples/session-stores/shared/conformance.ts`), then the import holds no row for it: the checks the Rust suite lacks are test coverage US-149 adds (the Rust store already passes them), and on a key never written the Python and TypeScript suites do not state the same contract
- [ ] Given row SE83, then it holds `rule = "R3b"`, `status = "gap"` and `story = "US-141"`, its `target` naming the four fields Python clears on a forked entry
- [ ] Given any other row or theme with a table, then `status` maps the TSV status (`aligned` to `aligned`, `change` to `gap`, `excluded` to `excluded`, `out of score` or `out-of-score` to `out`), and `rule` is the first clause the TSV rule cell names, written `R1`, `R2`, `R3a` to `R3d`, `R4`, `R5` (for `R5 in` and `R5 in scope`) or `R5-excluded` (for `R5 out` and `R5 excluded`)
- [ ] Given an inventory item, then `in-scope` maps to `R5` and `gap`, `in-scope-done` to `R5` and `aligned`, `in-scope-raw` and `R4` to `R4` and `out`, and `excluded:<reason>` to `R5-excluded` and `excluded` with that reason in `reason`
- [ ] Given row SE121, then it holds `rule = "R0"`, `status = "aligned"`, the guard (a) in `target` (a store agent id holding path segments reads nothing outside the session), and `evidence = "crates/claude-agent-rust-sdk/tests/session_store_helpers.rs::an_agent_id_that_is_not_one_segment_loads_nothing"`
- [ ] Given row SE159, then it holds `rule = "R0"`, `status = "aligned"`, the guard (b) in `target` (a frame under the real path of a linked projects directory is mirrored), and `evidence = "crates/claude-agent-rust-sdk/src/lib.rs::mirror::tests::a_frame_under_the_real_path_of_a_linked_projects_directory_is_mirrored @unix"`
- [ ] Given row CT45, then it holds `rule = "R0"`, `status = "aligned"`, the guard (c) in `target` (a blank deny message reaches the CLI as its own denial sentence), and `evidence = "parity/cases/permission-deny-blank-message.json"`
- [ ] Given row TY47, then it holds `rule = "R0"`, `status = "aligned"`, the guard (c) in `target`, and `evidence = "parity/cases/permission-deny-blank-message.json"`
- [ ] Given row CT26, then it holds `rule = "R0"`, `status = "aligned"`, the guard (e) in `target` (a control request whose write never completes times out), and `evidence = "crates/claude-agent-rust-sdk/tests/control_protocol.rs::a_control_request_whose_write_never_completes_times_out"`
- [ ] Given row CT30, then it holds `rule = "R0"`, `status = "aligned"`, the guard (e) in `target` (pending requests fail at the end of output), and `evidence = "crates/claude-agent-rust-sdk/tests/control_protocol.rs::clean_end_of_output_fails_pending_requests_at_once"`
- [ ] Given row CT76, then it holds `rule = "R0"`, `status = "aligned"`, the guard (e) in `target` (a reconnect closes the previous session first), and `evidence = "crates/claude-agent-rust-sdk/tests/client.rs::connect_on_a_connected_client_closes_the_previous_session_first"`
- [ ] Given row CT77, then it holds `rule = "R0"`, `status = "aligned"`, the guard (e) in `target` (a disconnect during a connect closes the session being opened), and `evidence = "crates/claude-agent-rust-sdk/tests/client.rs::disconnect_during_a_connect_closes_the_session_being_opened_at_once"`
- [ ] Given row TR47, then it holds `rule = "R0"`, `status = "aligned"`, the guard (f) in `target` (the child keeps none of the parent's groups when it runs as another user), and `evidence = "crates/claude-agent-rust-sdk/tests/transport.rs::the_process_runs_as_the_requested_user @unix"`
- [ ] Given row CT78, then it holds `rule = "R0"`, `status = "gap"` and `story = "US-093"`: no `parity/differences.toml` entry records its guard yet, and no test shows it for `query()`
- [ ] Given row CT10, then it holds `rule = "R0"` (R0(d) is the first clause that applies), `status = "gap"` and `story = "US-118"`, its `target` stating both halves: the prompt held until the initialize answer when hooks or a permission callback are registered, TypeScript's order otherwise
- [ ] Given row TR23 (`sandbox` with `settings` given as a file path), then it holds `rule = "R3c"` (Python drops the file's `sandbox` keys and TS refuses the pair, so neither side keeps the data and R3(b) does not decide; TS fails closed on a security control), `status = "gap"` and `story = "US-103"`, its `target` saying that the pair is refused before the CLI starts, as TS 0.3.335 does (`sdk.mjs` `Cannot use both a settings file path and the sandbox option.`), and its `rust` cell saying that Rust reads the file and merges its `sandbox` block key by key, which neither reference does (the TSV status `aligned` does not decide)
- [ ] Given row TR65, then it holds `rule = "R3b"`, `status = "aligned"` (the data is kept; how the deepest levels are represented is R4), and `evidence` naming the test of `[behavior.nesting-depth-limit]`, `crates/claude-agent-rust-sdk/src/lib.rs::transport::framing::tests::nesting_up_to_the_limit_is_read_whole_and_deeper_keeps_the_rest_of_the_line`
- [ ] Given row TR45, then it holds `rule = "R4"`, `status = "out"` and the reason that Windows merges variable names that differ only in case before the child starts, and neither reference defines which value wins
- [ ] Given rows CT87 and MC72, then each holds `rule = "R3d"`, `status = "aligned"`, and in `typescript` that TS sends in-process server manifests in the initialize request by default, which Python does not
- [ ] Given row CT90, then it holds `rule = "R4"` and `status = "out"`
- [ ] Given the features CT88, CT89, TY37, TY49, MC11, MC12 and SE208, then each holds `rule = "R5-excluded"`, `status = "excluded"` and the TSV's reason
- [ ] Given a row whose rule is `R4` or `R5-excluded` and whose TSV status says otherwise, then the rule decides: TS20 (`R5 out`, TSV status `aligned`, gone in 0.3.335) is imported as `excluded`
- [ ] Given row TR32, then `target` says `sdk-cli`, the label the CLI gives itself under an SDK that sets none, as the PRD decided (the TSV target of TR32 says `sdk-py`)
- [ ] Given a row whose rule is `R3d` and whose TypeScript value differs from Python's, then its `typescript` field is the record of that difference that clause R3(d) asks for, and no `parity/differences.toml` entry is added for it
- [ ] Given a `gap` table, then `story` names the story of this PRD whose rows-closed list holds its id or, for an inventory item, the story of its group
- [ ] Given any table that is `aligned` at import, other than the nine R0 rows above, TR65 and SE212, which name a Rust test or a case, then it holds `evidence = "audit-2026-12-03"`
- [ ] Given the import, then it writes `parity/behaviors-baseline.txt`: a header comment saying that only the import writes it, then the key of every table whose `evidence` is `audit-2026-12-03`, written `behaviors.<id>` or `features.<id>`, one per line and sorted (285 lines: 283 behaviors and 2 features)
- [ ] Given the file as imported, when its statuses are counted, then `[behaviors]` holds 294 `aligned`, 143 `gap` and 45 `out`, and `[features]` holds 2 `aligned`, 52 `gap`, 36 `out` and 48 `excluded`
- [ ] Given the file as imported, when only the rows of the five areas whose class is `W`, `A`, `D` or `L` and whose verdict is `=`, `P`, `T`, `X` or `X3` are counted, then 289 of their 421 `aligned` or `gap` rows are `aligned` and 132 are `gap`: the audit baseline of 280, plus the nine R0 rows an entry already records and TR65, with TR45 out of score and TR23 reopened as a gap; CT78 makes it 290 once US-093 records it
- [ ] Given a fixture ledger with a key the schema does not define, when the loader of the new `xtask` module reads it, then it reports the unknown key with the table's key
- [ ] Given a fixture table without one of its required keys, when the loader reads it, then it reports the missing key with the table's key
- [ ] Given a fixture table whose `class`, `rule` or `status` is outside its set, when the loader reads it, then it reports the value with the table's key
- [ ] Given a fixture `gap` table without `story`, when the loader reads it, then it reports the table
- [ ] Given a fixture table that is not `gap` and holds a `story`, when the loader reads it, then it reports the table
- [ ] Given a fixture `story` that is not of the form `US-NNN`, when the loader reads it, then it reports the table
- [ ] Given a fixture `aligned` table without `evidence`, when the loader reads it, then it reports the table
- [ ] Given a fixture `out` or `excluded` table without `reason`, when the loader reads it, then it reports the table
- [ ] Given a fixture table whose rule is `R4` and whose status is not `out`, when the loader reads it, then it reports the table
- [ ] Given a fixture table whose rule is `R5-excluded` and whose status is not `excluded`, when the loader reads it, then it reports the table
- [ ] Given a fixture table of class `S` whose rule is not `R4`, when the loader reads it, then it reports the table
- [ ] Given a fixture `audit` or `themes` id that is also a table key, when the loader reads it, then it reports the table and the id
- [ ] Given a fixture `themes` id outside D01 to D50, when the loader reads it, then it reports the table and the id
- [ ] Given the repository's `parity/behaviors.toml`, when the loader reads it, then it reports no problem
- [ ] Given `docs/research/three-way-parity-audit.md`, then it records the audit date 2026-12-03, the sources and their row counts, the mapping above (theme links and feature aliases included), and the baseline counts, so that the evidence `audit-2026-12-03` resolves to a file of the repository
- [ ] Given `parity/README.md`, then a section describes the behavior ledger: its two tables, each key (`themes` and `audit` included), the baseline list, the closing rule (`status = "aligned"`, `evidence` naming the new test, `story` removed), and that the rule lives in the file's header
- [ ] Given `AGENTS.md`, section "Parity ledgers", then one bullet names `parity/behaviors.toml` as edited by hand and states the closing rule
- [ ] Given the `AGENTS.md` table of files changed only through their tool, then it lists `parity/behaviors-baseline.txt` as written by the US-092 import only, never by hand

#### US-093: Score the ledger and publish the score
**Description:** As the SDK maintainer, I want one command that turns the behavior ledger into a score per area and in total, a strict mode CI can fail on, and the same numbers in the generated region of the parity page, so that "100/100" is measured by the repository and never written by hand; and I want every row the floor clause R0 decides tied to the `parity/differences.toml` entry that records its guard and the failure it stops, so that no R0 row is aligned on a guard the repository does not record.

**Priority:** P0
**Size:** M
**Dependencies:** Blocked by US-092

**Python reference:**
- No Python counterpart for the score: scoring the port is repository tooling.
- `src/claude_agent_sdk/_internal/client.py:98`: `await chosen_transport.connect()` with no `try`, so a `query()` whose transport fails to connect leaves it open (row CT78, the one R0 row without an entry).
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:835`: `user=self._options.user` sets the uid only, so the child keeps the parent's groups (row TR47, R0(f)).

**TypeScript reference:**
- No TypeScript counterpart: scoring the port is repository tooling.

**Rust starting point:**
- `xtask/src/main.rs:12-63` (usage text) and `:65-88` (dispatch), where `parity-score` is added.
- `xtask/src/parity/mod.rs:420-484` (`check`), `:366-388` (`test_problem`, which resolves a Rust test path, an `#[ignore]`d test included, the way `evidence` needs), `:451-458` (the `[behavior]` tests of `parity/differences.toml` checked the same way).
- `xtask/src/parity/page.rs:24-31` (`UNSUPPORTED_CLAIMS`), `:376` (`render`); `docs/parity.md:25` and `:210` (the region markers), `:1-12` (the hand-written introduction).
- `README.md:221-272` (Development section, the list of `cargo xtask` commands).
- `xtask/src/differential/ledger.rs:77-83` (`CATEGORIES`, which gains `rust-floor`), `:86-111` (`RawLedger`, `RawBehavior`) and `:151-163` (`RawEntry`), all with `deny_unknown_fields`, which gain `rows`.
- `parity/differences.toml`: `[wire.blank-deny-message]` (`:109`), `[behavior.pending-requests-fail-at-end]` (`:300`), `[behavior.reconnect-closes-previous]` (`:310`), `[behavior.run-as-user-groups]` (`:800`), `[behavior.store-agent-id-segment]` (`:670`), `[behavior.mirror-canonical-projects-dir]` (`:680`), `[behavior.control-timeout-covers-write]` (`:770`), `[behavior.disconnect-during-connect]` (`:880`): the entries that already record the R0 guards.
- `crates/claude-agent-rust-sdk/tests/client.rs:465` (`failed_connect_leaves_nothing_running`, which asserts the close for the client), `tests/query.rs:705` (`failures_before_the_first_message_are_the_only_item`, which does not assert it for `query()`).

**Acceptance Criteria:**
- [ ] Given a fixture ledger whose area `a` holds 3 `aligned` and 1 `gap` rows and whose area `b` holds 1 `aligned`, 1 `out` and 1 `excluded` row, when `cargo xtask parity-score` reads it, then it prints `a` with 3 of 4 aligned and score 75/100, `b` with 1 of 1 and 100/100, and the total with 4 of 5 and 80/100
- [ ] Given the same fixture, then the `out` and `excluded` rows are printed as counts on their own lines and enter no score
- [ ] Given a fixture whose features hold 1 `aligned`, 1 `gap` and 1 `excluded` item, when `parity-score` reads it, then it prints the features as 1 of 2 implemented and 50/100, apart from the behavior total
- [ ] Given 199 `aligned` rows and 1 `gap`, when the score is computed, then it is 99/100: the score is the floor of 100 times aligned over aligned plus gap, so 100 means no gap
- [ ] Given an area with no `aligned` or `gap` row, when `parity-score` prints it, then it says the area has no scored row instead of a score
- [ ] Given a ledger without `gap`, when `parity-score --deny-gaps` runs, then it exits 0
- [ ] Given a ledger with one `gap`, when `parity-score --deny-gaps` runs, then it exits non-zero and names the row and its story; without `--deny-gaps` it exits 0
- [ ] Given a ledger the loader of US-092 rejects, when `parity-score` runs, then it exits non-zero with the loader's problems and prints no score
- [ ] Given the `parity-check` command, when it runs, then it loads `parity/behaviors.toml` with the loader of US-092 and fails on any problem the loader reports, naming the table
- [ ] Given a fixture ledger with a key the schema does not define, when `parity-check` runs, then it fails and names the table and the key
- [ ] Given an `aligned` row whose `evidence` names a Rust test that does not exist, or an `#[ignore]`d test no CI step runs, when `parity-check` runs, then it fails and names the row and the test
- [ ] Given an `aligned` row whose `evidence` is `audit-2026-12-03` and whose key is listed in `parity/behaviors-baseline.txt`, when `parity-check` runs, then it accepts the row
- [ ] Given a fixture `gap` row set to `aligned` with `evidence = "audit-2026-12-03"`, its key absent from the baseline list, when `parity-check` runs, then it fails and says that a row aligned after the import names a test or a case
- [ ] Given a key of `parity/behaviors-baseline.txt` that names no table of `parity/behaviors.toml`, when `parity-check` runs, then it fails and names the key
- [ ] Given an `evidence` of the form `parity/cases/<case>.json` that names no file, when `parity-check` runs, then it fails and names the row
- [ ] Given a `story` that names no `#### US-NNN:` heading of `tasks/prd-three-way-parity.md`, when `parity-check` runs, then it fails and names the row
- [ ] Given a `[wire]`, `[observed]` or `[behavior]` entry of `parity/differences.toml`, then it accepts an optional `rows` key, a list of `parity/behaviors.toml` ids, and an id that names no table fails `parity-check` with the entry and the id
- [ ] Given a fixture ledger with an `aligned` row whose `rule` is `R0` and that no entry names in `rows`, when `parity-check` runs, then it fails and names the row
- [ ] Given a fixture ledger with a `gap` row whose `rule` is `R0` and that no entry names, when `parity-check` runs, then it reports no problem for that row: its story adds the entry when it closes the row, as US-118 does for CT10
- [ ] Given `CATEGORIES` of `xtask/src/differential/ledger.rs`, then it gains `rust-floor`: Rust keeps a guard that both references lack, as clause R0 decides
- [ ] Given a fixture entry whose `rows` names an R0 row and whose `category` is not `rust-floor`, when `parity-check` runs, then it fails and names the entry
- [ ] Given a fixture entry of category `rust-floor` whose `rows` names no R0 row, when `parity-check` runs, then it fails and names the entry
- [ ] Given a fixture entry whose `rows` names an R0 row and whose `reason` does not contain `R0`, when `parity-check` runs, then it fails and names the entry
- [ ] Given the repository, then `rows` ties each R0 row to the entry that records its guard: `[behavior.store-agent-id-segment]` SE121, `[behavior.mirror-canonical-projects-dir]` SE159, `[wire.blank-deny-message]` CT45 and TY47 (theme D24 rides on CT45), `[behavior.control-timeout-covers-write]` CT26, `[behavior.pending-requests-fail-at-end]` CT30, `[behavior.reconnect-closes-previous]` CT76, `[behavior.disconnect-during-connect]` CT77, `[behavior.run-as-user-groups]` TR47
- [ ] Given each of those entries, then its `reason` names clause R0, its guard ((a) for SE121, (b) for SE159, (c) for CT45 and TY47, (e) for CT26, CT30, CT76 and CT77, (f) for TR47) and the failure the guard stops, and its `category` becomes `rust-floor` (today `rust-stricter` for SE121, `deliberate` for CT45, TY47 and TR47, `rust-more-robust` for the others)
- [ ] Given a mock transport whose connect fails, when `query()` runs, then the transport is closed exactly once (new test in `tests/query.rs`)
- [ ] Given row CT78, then a new entry `[behavior.failed-connect-closes-transport]` holds: `summary` "A transport whose connect failed"; `python` "query() awaits connect() with no cleanup, and ClaudeSDKClient.disconnect() closes only a query already built, so the transport stays open"; `rust` "query() and ClaudeSdkClient::connect close the transport once, then return the connect error"; `ref` `src/claude_agent_sdk/_internal/client.py:98`; `anchor` `await chosen_transport.connect()`; `category` `rust-floor`; `rows` `["CT78"]`; a `reason` naming R0(e) and `tests/client.rs::failed_connect_leaves_nothing_running` for the client; and `test` naming the `query()` test of the previous criterion
- [ ] Given `parity/behaviors.toml` as US-092 imported it, with only row CT78 closed by this story, when `cargo xtask parity-score` runs, then it prints transport 56 of 89 (62/100), control 65 of 89 (73/100), mcp 46 of 65 (70/100), types 30 of 46 (65/100), sessions 96 of 145 (66/100), wire 2 of 3 (66/100), the behavior total 295 of 437 (67/100), and the features 2 implemented of 54 in scope (3/100)
- [ ] In `parity/behaviors.toml`, row CT78 is `aligned` with `evidence` naming the test of the `query()` criterion, and holds no `story`
- [ ] Given `cargo xtask parity-page`, then the generated region of `docs/parity.md` holds a table of the score per area, the behavior total, and the feature score, with the same numbers `parity-score` prints, and `parity-check` fails on a stale region as it does today
- [ ] Given hand-written text outside the region of `docs/parity.md`, in `README.md` or in `docs/migration.md` that says `100/100`, when `parity-check` runs, then it fails as it does on "100%" today
- [ ] Given `docs/parity.md`, then its hand-written introduction names both reference SDKs and says that the score comes from `parity/behaviors.toml`
- [ ] Given `README.md`, then its Development section lists `cargo xtask parity-score` with a one-line description, and the usage text of `xtask/src/main.rs` lists it with `--deny-gaps`
- [ ] Given `parity/README.md`, then its ledger section documents the `rows` key, the `rust-floor` category, the rule that every `aligned` R0 row of `parity/behaviors.toml` is named by a `rust-floor` entry whose reason cites R0, and the rule that only rows of the baseline list may cite `audit-2026-12-03`

#### US-094: Pin and fetch the TypeScript SDK package
**Description:** As the SDK maintainer, I want the TypeScript SDK the harness drives pinned to one version and installed only from a lockfile whose integrity hashes npm verifies, without install scripts and without the packages that carry the real CLI, so that the third driver runs the same bytes on every machine and in CI; and I want CI to fetch it through a cache and to run the offline real-CLI job against the CLI that package bundles, the reference CLI, so that the Rust tests that use the real CLI exercise the same CLI the references were measured on.

**Priority:** P0
**Size:** L
**Dependencies:** None

**Python reference:**
- No Python counterpart: the Python SDK is read from the submodule, and only its driver's dependencies are pinned, with hashes (`parity/requirements.txt`, the model this story follows for TypeScript).

**TypeScript reference:**
- npm `package.json:3` (`"version": "0.3.335"`), `:35` (`engines.node` `>=18.14.0`), `:58-62` (`peerDependencies`: `@anthropic-ai/sdk`, `@modelcontextprotocol/sdk`, `zod ^4.0.0`), `:63` (`optionalDependencies`: the platform packages that carry the CLI binary), `:103` (`claudeCodeVersion`).
- `claude-agent-sdk-typescript/README.md:16`: `npm install @anthropic-ai/claude-agent-sdk`, the install a TypeScript user runs.
- `sdk.mjs` imports only Node built-in modules (`fs`, `path`, `child_process`, ...), so the driver needs the package and `zod`, which it imports itself, and nothing else.

**Rust starting point:**
- `parity/requirements.txt` and `xtask/src/differential/requirements.rs`: hashed pins and the check that they agree with upstream (`parity-diff --check-requirements`); `parity/README.md:214-222` documents them.
- `xtask/src/differential/mod.rs:46-48` (`MINIMUM_PYTHON`), `:126-161` (`python_version`, `find_python`, with `--python` and `PARITY_PYTHON`).
- Audit: `/home/arthur/.cache/claude-sdk-rust-audit/ts/wire/package.json` and `package-lock.json` (`zod` 4.6.7 with its `integrity`), and the unpacked package in `upstream/ts-335/package/`.
- `.github/workflows/ci.yml:217-257` (job `differential`), `:372-377` (job `offline-cli`, `CLAUDE_CODE_VERSION: 2.1.332`); `xtask/src/release/sync.rs:58-61` (the copy `CLAUDE_CODE_VERSION: {cli}` in `ci.yml`, next to the one in `e2e.yml` at `:54-57`); `crates/claude-agent-rust-sdk/tests/workspace.rs:1829-1840` (`the_pinned_cli_runs_without_the_api_on_every_push_and_never_with_a_secret`, which asserts `CLI_VERSION` at `:1833`), `:1035-1063` (`ci_runs_the_differential_harness_on_every_pull_request_without_secrets`).

**Acceptance Criteria:**
- [ ] Given `xtask`, then a constant `TS_SDK_VERSION` holds `"0.3.335"`
- [ ] Given `parity/drivers/package.json`, then it requires `@anthropic-ai/claude-agent-sdk` at exactly `TS_SDK_VERSION` and `zod` at one exact version, and `parity/drivers/package-lock.json` gives each a `resolved` URL and an `integrity` hash
- [ ] Given an `xtask` unit test, when it reads the constant, `package.json` and the lockfile, then the three name the same SDK version, and it fails naming both versions when one differs
- [ ] Given the lockfile, when `cargo xtask parity-fetch` runs, then it installs into `target/parity-typescript/` with `npm ci`, install scripts disabled, and `node_modules` holds exactly `@anthropic-ai/claude-agent-sdk` and `zod`: no peer dependency and no optional platform package
- [ ] Given the installed package, when the fetch ends, then the installed `package.json` holds `version` equal to `TS_SDK_VERSION` and `claudeCodeVersion` equal to `2.1.` followed by the patch number of `TS_SDK_VERSION`, and the fetch fails naming both values otherwise
- [ ] Given a lockfile whose `integrity` does not match the downloaded tarball, when `parity-fetch` runs, then it fails with npm's integrity error and the next run installs again instead of trusting the partial tree
- [ ] Given a tree installed from the same lockfile, when `parity-fetch` runs again, then npm is not run (unit test with a stand-in npm named by `PARITY_NPM`, which records its calls)
- [ ] Given no `node` or `npm` (`--node` and `PARITY_NODE` name Node, `PARITY_NPM` names npm), or a Node older than the `engines.node` of the locked package, when `parity-fetch` runs, then it fails before any download and names the program and the minimum version
- [ ] Given `cargo xtask parity-diff --check-requirements`, when the locked `zod` is outside the SDK's `peerDependencies.zod` range as the lockfile records it, then it fails and names both
- [ ] Given any `xtask` command other than `cli-sync` (US-098, changelog 1.5), then none runs `npm install` or rewrites the lockfile; `parity-fetch` runs only `npm ci`
- [ ] Given the `differential` job of `ci.yml`, then it runs `actions/setup-node` referenced by tag with a pinned `node-version` that satisfies the locked package's `engines.node`, and `.github/workflows/actions.lock` lists that action under `.github/workflows/ci.yml`
- [ ] Given the `differential` job, then it restores an npm package cache keyed on the hash of `parity/drivers/package-lock.json` and then runs `cargo xtask parity-fetch`
- [ ] Given a cache miss in the `differential` job, when `parity-fetch` runs, then npm downloads the package and checks it against the lockfile's `integrity`, and a mismatch fails the job instead of skipping TypeScript
- [ ] Given `ci_runs_the_differential_harness_on_every_pull_request_without_secrets`, then it asserts the `setup-node` step, its `node-version`, the cache keyed on `parity/drivers/package-lock.json` and the `parity-fetch` command, and fails when the job holds `npm install`
- [ ] Given `TS_SDK_VERSION` `0.3.N`, then the reference CLI is `2.1.N`, the CLI that the TypeScript reference bundles (2.1.335 today), and an `xtask` unit test derives it from `parity/drivers/package.json`
- [ ] Given the `offline-cli` job, then `CLAUDE_CODE_VERSION` is the reference CLI, `2.1.335`, while `CLI_VERSION` in `src/lib.rs` and `CLAUDE_CODE_VERSION` in `e2e.yml` stay `2.1.332` until US-098
- [ ] Given `UPSTREAM_COPIES`, then its `ci.yml` copy reads `CLAUDE_CODE_VERSION: {reference_cli}`, a placeholder `Values` (`xtask/src/release/repo.rs:252-263`) gains and fills from `TS_SDK_VERSION`, so `upstream-sync` moves it together with `TS_SDK_VERSION` (US-098), and `every_upstream_copy_is_in_this_checkout` (`xtask/src/release/sync.rs:305`) still passes
- [ ] Given `the_pinned_cli_runs_without_the_api_on_every_push_and_never_with_a_secret`, then it asserts that the `offline-cli` job installs the reference CLI read from `parity/drivers/package.json`, not `CLI_VERSION`
- [ ] Given an existing `#[ignore]`d test that the `offline-cli` job runs (`.github/workflows/ci.yml:408`) and that fails against the reference CLI, then the story leaves the test's code unchanged, records the failure in the PRD changelog, and reopens as `gap`, with a story, the `parity/behaviors.toml` row the test covers
- [ ] Given such a test, then the `offline-cli` job passes it to `--skip <name>` after `--ignored`, on a line preceded by a comment that names the reopened row and the story that will restore it, so the job stays green on every push; that story's criteria remove the skip
- [ ] Given a `--skip` in the `offline-cli` job without a comment that names a `gap` row of `parity/behaviors.toml` and that row's `story`, when `the_pinned_cli_runs_without_the_api_on_every_push_and_never_with_a_secret` runs, then it fails and names the skipped test
- [ ] Given `AGENTS.md`, then its "Pinned versions" rule says that the `offline-cli` job of `ci.yml` holds the reference CLI, derived from `TS_SDK_VERSION`, and that `e2e.yml` holds `CLI_VERSION`
- [ ] Given `parity/README.md`, then a "TypeScript dependencies" section states what is pinned, why the peer and optional packages are left out, and the command that regenerates the lockfile

#### US-095: Add a TypeScript driver to the differential harness
**Description:** As the SDK maintainer, I want the differential harness able to play every case through the TypeScript SDK too, with each difference printed with its Python, TypeScript and Rust values, the ledger able to state TypeScript's value, and the cases TypeScript cannot play marked with the reason, so that US-096 can explain every TypeScript difference and enforce the three-way run. This lifts the non-goal "A TypeScript driver" of `tasks/prd-parity-hardening.md:614`.

**Priority:** P0
**Size:** M
**Dependencies:** Blocked by US-094, US-093
**Dependency notes:** Blocked by US-094; blocked by US-093 (the `rows` key of `parity/differences.toml` entries)

**Python reference:**
- `src/claude_agent_sdk/__init__.py:648`: `__all__`, the only API the Python driver uses; the TypeScript driver keeps the same contract with the TypeScript exports.

**TypeScript reference:**
- `sdk.d.ts:3689` (`query`), `:2177` (`pathToClaudeCodeExecutable`), `:678` (`createSdkMcpServer`), `:10976` (`tool`), `:1137` (`InMemorySessionStore`): the public API the driver plays.
- TS 0.3.335 `sdk.mjs`, control request ids: `let o=Math.random().toString(36).substring(2,15)` (random base-36, no `req_<n>_` counter: theme D08).
- TS 0.3.335 `sdk.mjs`, the request frame: `let s={request_id:o,type:"control_request",request:e` (`request_id` before `type`: theme D09).

**Rust starting point:**
- `xtask/src/differential/mod.rs:164-180` (`python_driver`), `:339-383` (`run_case`), `:435-446` (`drivers`).
- `xtask/src/differential/ledger.rs:77-83` (`CATEGORIES`), `:151-163` (`RawEntry`), `:195-206` (`Entry::matches`, whose `case = "*"` matches every case); `xtask/src/differential/compare.rs:181` (`REQUEST_ID_RANDOM`, the normalization of Python's random suffix).
- `parity/case.schema.json` (top-level keys, `additionalProperties: false`); `parity/cases/every-other-cli-option.json` (sets `max_buffer_size`), `parity/cases/mcp-cancel.json`, `parity/cases/message-stream.json`.
- Audit: `ts/wire/ts_driver.mjs` (the driver to port: the option map, exit status 3 on what TypeScript cannot express), `ts/wire/harness.patch` (a two-sided comparison with TypeScript: request id normalization, raw journal labels), `ts/wire/tables.md` (TS 0.3.335 against Rust: 44 cases differ, 5 are unsupported, `mcp-cancel` fails).

**Acceptance Criteria:**
- [ ] Given the fetched SDK, when `parity/drivers/ts_driver.mjs` plays a case, then it uses only the package's public exports, sets `pathToClaudeCodeExecutable` to `fake-claude`, writes the journal format of `parity/README.md`, and exits 0, 1, 2 or 3 as the Python driver does
- [ ] Given `cargo xtask parity-diff --typescript`, when a case runs, then the Python, TypeScript and Rust drivers play it in that order, each in its own directory under `target/parity-diff/run-<n>/<case>/`
- [ ] Given `cargo xtask parity-diff` without `--typescript`, when the corpus runs, then only the Python and Rust drivers play it and the output is the same as before this story
- [ ] Given a difference of a three-way run, when it is printed, then the line reads `<location>: python=<value> typescript=<value> rust=<value>`, with `<absent>` for a side that sent nothing
- [ ] Given TypeScript's random control request ids, when frames are compared, then they are replaced like Python's random suffix, and the Normalization table of `parity/README.md` gains that row
- [ ] Given a `[wire]` or `[observed]` entry, then it takes a `typescript` key, JSON text, a missing key meaning TypeScript sent nothing there; in a three-way run it matches a difference only when the case, the location and the three values agree, and in a run without TypeScript on `python` and `rust` alone
- [ ] Given a fixture with a location where Rust equals Python and TypeScript differs, and no entry, when the case runs with `--typescript`, then it is reported `differ`
- [ ] Given `CATEGORIES`, then it gains `typescript-differs`: Rust and Python agree, TypeScript differs, and the entry's `rows` names either a `gap` row whose story will move Rust, or a row whose rule keeps the value Rust and Python share (R0, R1, R3(b), R3(c), R3(d)) or scores nothing (R4); D25, an `aligned` R1 row, is one
- [ ] Given an entry of category `typescript-differs` without `rows`, or with an empty list, when the ledger loads, then loading fails and names the entry
- [ ] Given a case with the new key `typescript_unsupported` (a reason), when it runs with `--typescript`, then only the Python and Rust drivers play it, its line says the TypeScript side was skipped with the reason, and its entries match on `python` and `rust` alone
- [ ] Given a case marked `typescript_unsupported` that the TypeScript driver plays to the end, when `parity-diff --typescript` runs the full corpus, then the run fails and names the stale mark
- [ ] Given an unmarked case the TypeScript driver reports unsupported, when it runs with `--typescript`, then it is reported `unsupported` and fails the run
- [ ] Given `message-over-buffer-limit` (no TypeScript option bounds a stdout message: row TR61), `mcp-servers-as-json-text` and `mcp-servers-as-path` (TypeScript `mcpServers` takes only an object), `system-prompt-file` (TypeScript `systemPrompt` has no file form: row TR3) and `mcp-cancel` (TypeScript never answers a cancelled tool call: row MC61), then each carries `typescript_unsupported` with that reason
- [ ] Given `every-other-cli-option`, then it no longer sets `max_buffer_size`, so the TypeScript driver plays it, and `parity-diff --coverage` still finds `max_buffer_size` observable through `message-over-buffer-limit`
- [ ] Given `message-stream`, when the journals are compared, then TypeScript's unknown message and unknown content block equal Rust's `Unknown` values (themes D46 and D47) without an entry
- [ ] Given no Node, when `parity-diff --typescript` runs, then it fails before the first case and names Node; it never prints `match` for a case whose TypeScript side did not run
- [ ] Given `parity-diff --typescript --repeat 3`, when the three drivers run, then the three runs give the same lines
- [ ] Given `parity-diff --coverage`, when it runs, then it plays Python and Rust only, as today, and its output says the TypeScript side is not measured
- [ ] Given `parity/README.md`, then it describes the TypeScript driver and `--typescript`, how a TypeScript journal event is compared where TypeScript hands the application the CLI's raw JSON, the `typescript` key, the new category, and the `typescript_unsupported` mark

#### US-096: Explain every TypeScript difference in the ledger
**Description:** As the SDK maintainer, I want every difference the TypeScript side shows recorded in `parity/differences.toml` with the row that decides it, so that a three-way run passes only when each difference is explained and a new one fails it.

**Priority:** P0
**Size:** L (the audit counted 185 distinct unexplained location and value groups between TS 0.3.335 and Rust, 47 of them across several cases, which `case = "*"` folds)
**Dependencies:** Blocked by US-095

**Python reference:**
- No Python counterpart: the ledger of the port.

**TypeScript reference:**
- TS 0.3.335 `sdk.mjs`, control request ids: `let o=Math.random().toString(36).substring(2,15)` (theme D08, normalized by US-095 rather than recorded).

**Rust starting point:**
- `parity/differences.toml` (the `[wire]` and `[observed]` entries that gain `typescript`); `ts/wire/tables.md` in the audit folder (the difference table and the themes D01 to D50, each difference with its Python, TypeScript and Rust values).
- `xtask/src/differential/ledger.rs:195-206` (`Entry::matches`, whose `case = "*"` matches every case); `xtask/src/parity/page.rs:376` (`render`, the generated tables of `docs/parity.md`).

**Acceptance Criteria:**
- [ ] Given every existing `[wire]` and `[observed]` entry, then it carries the `typescript` value TypeScript sends at its location, or no key where TypeScript sends nothing
- [ ] Given each difference a three-way run shows and no existing entry explains, then one entry explains it, with `case = "*"` where the same location and values recur in several cases, and `rows` naming the `parity/behaviors.toml` row (or the row that carries its theme) that decides it
- [ ] Given an entry whose `rows` names a `gap` row, then its `reason` names that row's story, which removes or rewrites the entry when it moves Rust
- [ ] Given the corpus, when `cargo xtask parity-diff --typescript` runs, then every case prints `match` or the TypeScript skip line of its mark, and no entry is stale
- [ ] Given an entry whose `typescript` value no run produces, when the corpus runs with `--typescript`, then the run fails and names the stale entry
- [ ] Given `parity-diff --typescript --repeat 3`, when the corpus runs, then the three runs give the same lines
- [ ] Given `cargo xtask parity-page`, then each `[wire]` and `[observed]` table of `docs/parity.md` shows the TypeScript value next to Python's and Rust's, and the `typescript-differs` entries get a table of their own

#### US-097: Run the three-way harness in CI
**Description:** As the SDK maintainer, I want CI to play every case through the three SDKs on each pull request and to print the score, so that a change that moves Rust away from either reference fails before it merges. This is where the departure from `tasks/prd-parity-hardening.md:614` that the EP-021 Definition of Done names reaches CI.

**Priority:** P0
**Size:** S
**Dependencies:** Blocked by US-093, US-094, US-096

**Python reference:**
- No Python counterpart: CI of the port.

**TypeScript reference:**
- npm `package.json:35`: `engines.node` `>=18.14.0`, which the Node of the `differential` job (US-094) satisfies.

**Rust starting point:**
- `.github/workflows/ci.yml:217-257` (job `differential`, which fetches the TypeScript package since US-094), `:190-210` (job `parity`, three operating systems).
- `crates/claude-agent-rust-sdk/tests/workspace.rs:1024-1032` (`ci_checks_the_parity_ledgers_on_every_pull_request`), `:1035-1063` (`ci_runs_the_differential_harness_on_every_pull_request_without_secrets`).
- `AGENTS.md`, Validation table, row of `cargo xtask parity-diff` ("needs Python 3.10+ ..."); `README.md:247-254`; `parity/README.md:30-49` ("Running it").

**Acceptance Criteria:**
- [ ] Given the `differential` job, when its `Differential cases` step runs, then it runs `cargo xtask parity-diff --typescript` after `cargo xtask parity-fetch`
- [ ] Given a case the three-way run reports `differ`, when the `differential` job runs, then the job fails
- [ ] Given the `differential` job, then it keeps `permissions: contents: read`, `persist-credentials: false`, no `if:` and no `secrets.`
- [ ] Given the `parity` job, then a step runs `cargo xtask parity-score` (without `--deny-gaps`) on each of its three operating systems, so every run prints the score
- [ ] Given `ci_runs_the_differential_harness_on_every_pull_request_without_secrets`, then it asserts `parity-diff --typescript`
- [ ] Given `ci_checks_the_parity_ledgers_on_every_pull_request`, then it asserts the `cargo xtask parity-score` step
- [ ] Given `AGENTS.md`, then the Validation row of `cargo xtask parity-diff` names the check as `cargo xtask parity-diff --typescript` and names Node and npm next to Python, with the minimum Node version
- [ ] Given `parity/README.md` ("Running it") and `README.md:247-254`, then both say the harness plays three SDKs with `--typescript` and how to install Node for it
- [ ] Given `tasks/prd-parity-hardening.md`, then it is unchanged, and the PRD frame of `tasks/prd-three-way-parity.md` names its line 614 as the non-goal this PRD lifts

---

### EP-022: One pinned CLI, and an entrypoint it knows

The CLI version the crate tests and the TypeScript reference name one CLI release, 2.1.335 or newer, and the Python pin bundles no newer one (changelog 1.5), so the CLI the crate warns about, the CLI CI runs offline and the CLI the TypeScript reference bundles are one release. A Rust session reaches the CLI with an entrypoint label the CLI knows, `sdk-cli`, the label the CLI gives itself when an SDK sets none, so it gets the agents, the client platform and the SDK switches a Python session gets. `sdk-rs` stays one `env` value away for the day the CLI learns it. The default changes only after an offline record against CLI 2.1.335 confirms it.

**Definition of Done:**
- `CLI_VERSION` is `2.1.N` with N of 335 or more, `TS_SDK_VERSION` is `0.3.N`, a test ties the two, and the Python pin bundles no newer CLI (changelog 1.5).
- `docs/validation/entrypoint-labels-2.1.335.md` records, without the API, what CLI 2.1.335 does with `sdk-py`, `sdk-cli`, `sdk-rs` and no label.
- With default options the CLI receives `CLAUDE_CODE_ENTRYPOINT=sdk-cli`; with `env_var("CLAUDE_CODE_ENTRYPOINT", "sdk-rs")` it receives `sdk-rs`.
- In `parity/behaviors.toml`, row TR32 (which carries theme D02) is `aligned`.
- The daily `Upstream watch` opens one issue `Port TypeScript release <version>` per stable release of `@anthropic-ai/claude-agent-sdk` newer than `TS_SDK_VERSION`, never twice for one version and none when the registry cannot be read, and `bash .github/scripts/upstream-watch.test.sh` covers each case offline.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`):
- `src/claude_agent_sdk/_cli_version.py:3`: main bundles CLI 2.1.335; no tag holds it on 2026-12-03 (`v0.2.189` bundles 2.1.332).
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:759-769`: the entrypoint defaults to `sdk-py` whatever the inherited environment holds, and `options.env` overrides it.

**TypeScript reference** (`@anthropic-ai/claude-agent-sdk@0.3.335`):
- `claude-agent-sdk-typescript/CHANGELOG.md:9` and `:23`: TS 0.3.N is "Updated to parity with Claude Code v2.1.N".
- TS 0.3.335 `sdk.mjs`: `if(!Nt.CLAUDE_CODE_ENTRYPOINT)Nt.CLAUDE_CODE_ENTRYPOINT="sdk-ts"` (TS keeps an inherited label).

**CLI evidence:** `cli 2.1.335` `s.set("CLAUDE_CODE_ENTRYPOINT",e?"sdk-cli":"cli")` (the label the CLI gives itself; `e` is a non-interactive run, as under an SDK).

**Rust starting point:**
- `xtask/src/release/sync.rs:21-94` (`UPSTREAM_COPIES`), `:148-190` (the plan of `upstream-sync`).
- `crates/claude-agent-rust-sdk/src/lib.rs:352` (`CLI_VERSION`), `:359` (`UPSTREAM_SDK_VERSION`); `src/transport/environment.rs:9` (`ENTRYPOINT`), `:242-245`.
- `docs/validation/entrypoint-label.md`, `docs/validation/entrypoint-switches-2.1.334.md`, `tasks/parity-audit-2-decisions.md:76-100`, `parity/differences.toml` `[wire.entrypoint-label]`.

#### US-098: Move the tested CLI to 2.1.335 with the TypeScript SDK that bundles it
**Description:** As the SDK maintainer, I want the CLI the crate is tested against and the TypeScript reference moved together, by a command of their own, to CLI 2.1.335, so that the CLI the crate warns about, the CLI CI runs offline and the CLI the TypeScript reference bundles are one release, and a TypeScript reference that drifts from `CLI_VERSION` fails a test. The Python pin moves on its own when a tag carries code to port (changelog 1.5).

**Priority:** P0
**Size:** M
**Dependencies:** Blocked by US-092, US-094, US-095, US-096, US-097

**Rust starting point:**
- `xtask/src/release/sync.rs` (`UPSTREAM_COPIES`, `plan`), `xtask/src/release/repo.rs` (`Values`), `xtask/src/differential/typescript.rs` (`TS_SDK_VERSION`, `pins`, `reference_cli`).
- `parity/drivers/package.json`, `parity/drivers/package-lock.json`; `.github/workflows/ci.yml` (job `offline-cli`), `.github/workflows/e2e.yml`.

**Acceptance Criteria:**
- [ ] Given `cargo xtask cli-sync 2.1.N`, when the registry's `@anthropic-ai/claude-agent-sdk@0.3.N` declares `claudeCodeVersion` `2.1.N`, then it rewrites every copy of `CLI_COPIES` (`CLI_VERSION`, its copies, `TS_SDK_VERSION`, `package.json`), refreshes the lockfile with npm without install scripts, adds a `### Changed` entry under `## Unreleased`, and commits nothing
- [ ] Given a version not newer than `CLI_VERSION`, not a `2.1.N` release, missing from the registry, whose TypeScript release declares another CLI, or whose lockfile refresh fails or names another version, then `cli-sync` fails naming the cause and leaves every file as it was
- [ ] Given `cargo xtask upstream-sync <tag>`, then it moves only the Python pin, the upstream version and the commit, and refuses, before writing anything, a tag whose package bundles a CLI newer than `CLI_VERSION`, naming the `cli-sync` command to run first
- [ ] Given an `xtask` unit test, when it reads `CLI_VERSION` from `src/lib.rs`, `TS_SDK_VERSION`, `package.json` and the lockfile, then `TS_SDK_VERSION` equals `0.3.` followed by the patch number of `CLI_VERSION` and the three TypeScript copies agree; otherwise it fails naming both versions
- [ ] Given `cli-sync 2.1.335` run on this repository, then `CLI_VERSION` and `CLAUDE_CODE_VERSION` of `ci.yml` (job `offline-cli`) and `e2e.yml` read `2.1.335`, the `offline-cli` job no longer skips `the_pinned_cli_answers_the_handshake_and_reports_its_version`, and the `offline_cli` suite passes against CLI 2.1.335
- [ ] Given the three-way `cargo xtask parity-diff` run before the move and after it, then the PRD changelog lists every case whose lines changed beyond the values written as tokens, and every row of `parity/behaviors.toml` whose wire behavior changed gets the status the rule selects
- [ ] Given `AGENTS.md`, `RELEASING.md`, `README.md` and the usage of xtask, then each names `cargo xtask cli-sync` and what it moves, and the `Port TypeScript release` issue gives the `cli-sync` command

#### US-099: Watch TypeScript SDK releases
**Description:** As the SDK maintainer, I want the daily `Upstream watch` to open one issue per release of `@anthropic-ai/claude-agent-sdk` newer than `TS_SDK_VERSION`, carrying that release's changelog, so that a TypeScript behavior change reaches the ledger the day it ships. The audit missed 0.3.333, which changed the default MCP delivery, because nothing watched TypeScript.

**Priority:** P1
**Size:** S
**Dependencies:** Blocked by US-094

**Python reference:**
- No Python counterpart: the watch is repository tooling. The Python side is already watched by the `detect` job, whose shape this story copies.

**TypeScript reference:**
- `claude-agent-sdk-typescript/CHANGELOG.md:25-27`: the section `## 0.3.333`, whose first entry is "**Breaking:** Changed the `mcpServersDelivery` default to `'initialize'`", the change the watch would have carried.
- `claude-agent-sdk-typescript/CHANGELOG.md:3`: each release is a `## <version>` heading, so the section of a version is read the way `changelog_section` reads Python's.

**Rust starting point:**
- `.github/scripts/upstream-watch.sh:1-28` (the header that documents each subcommand and the fail-closed rule), `:40-42` (`title_of`), `:54-56` (`newer`), `:59-69` (`changelog_section`), `:76-127` (`detect`), `:129-153` (`report`), `:155-162` (dispatch).
- `.github/scripts/upstream-watch.test.sh:15-42` (the stand-in `gh`, the model for a stand-in `npm`), `:97` (`check`), `:116-244` (the cases, among them `:204` "Lookup failure: the run fails and never says up to date", the model for the unreachable registry).
- `.github/workflows/upstream-watch.yml:24-48` (job `detect`, no write permission), `:52-78` (job `report`, the only one with `issues: write`).
- `crates/claude-agent-rust-sdk/tests/workspace.rs:1228-1299` (`the_upstream_watch_runs_daily_and_only_its_issue_job_can_write`).
- `parity/drivers/package.json` (US-094): the pinned TypeScript SDK version.

**Acceptance Criteria:**
- [ ] Given a stand-in `npm` whose `npm view @anthropic-ai/claude-agent-sdk versions --json` lists 0.3.334, the pinned 0.3.335, 0.3.336, 0.3.337 and 0.3.338-beta.1, when `upstream-watch.sh detect-typescript` runs, then it lists 0.3.336 and 0.3.337 in that order, and neither the pin, an older version nor a prerelease
- [ ] Given a registry whose newest stable version is the pin, when `detect-typescript` runs, then it exits 0, prints that TypeScript is up to date with the pinned version, and lists nothing
- [ ] Given a listed version, when the body of its issue is written, then it names the version, the pinned version read from `parity/drivers/package.json`, the CLI 2.1.N that 0.3.N bundles, the section `## <version>` of `CHANGELOG.md` of `anthropics/claude-agent-sdk-typescript` read through `gh api`, and the `cargo xtask cli-sync 2.1.N` command that moves the tested CLI and the TypeScript reference together (changelog 1.5)
- [ ] Given a changelog without a section for the version, then the body says so instead of quoting a section
- [ ] Given each listed version, when `upstream-watch.sh report-typescript <version> <body-file>` runs, then it opens one issue titled `Port TypeScript release <version>`, and with `--dry-run` it prints the issue instead
- [ ] Given an issue with that title, open or closed, when `report-typescript` runs, then it opens none and names the existing issue
- [ ] Given a stand-in `npm` that exits non-zero, as an unreachable registry does, when `detect-typescript` runs, then it exits non-zero, names the registry read that failed, never prints up to date, and lists nothing, so the workflow opens no issue
- [ ] Given a `parity/drivers/package.json` that is missing or names no SDK version, or a changelog that `gh api` cannot read, when `detect-typescript` runs, then it exits non-zero and names what it could not read
- [ ] Given `upstream-watch.test.sh`, then it covers each criterion above offline with the stand-ins, and `bash .github/scripts/upstream-watch.test.sh` passes
- [ ] Given `.github/workflows/upstream-watch.yml`, then the `detect` job runs `upstream-watch.sh detect-typescript` with no write permission, and the `report` job, still the only one with `issues: write`, runs `report-typescript` once per listed version with the same `dry-run` input
- [ ] Given `the_upstream_watch_runs_daily_and_only_its_issue_job_can_write`, then it asserts the `detect-typescript` step in `detect`, the `report-typescript` call in `report`, and the title `Port TypeScript release` in the script
- [ ] Given `AGENTS.md`, then the "Parity ledgers" bullet on the daily `Upstream watch` (`AGENTS.md:78`) names the TypeScript issue title, and the Validation row of `upstream-watch.sh` (`AGENTS.md:48`) names every tool the test needs (`git`, and `jq` when the script reads `package.json` with it)
- [ ] Given `README.md:256`, then the sentence "Once a day, the `Upstream watch` workflow" says it watches both reference SDKs

#### US-100: Validate assumption: what CLI 2.1.335 does with `sdk-rs`, `sdk-cli` and `sdk-py`
**Description:** As the SDK maintainer, I want the entrypoint labels measured against CLI 2.1.335 without calling the API, by reading the binary and by running it offline, so that the default label moves to `sdk-cli` on a recorded fact and not on the code reading of an older CLI.

**Priority:** P0
**Size:** S
**Dependencies:** None

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:759-769`: Python sends `sdk-py`, overriding an inherited label, and lets `options.env` override it.

**TypeScript reference:**
- TS 0.3.335 `sdk.mjs`: `if(!Nt.CLAUDE_CODE_ENTRYPOINT)Nt.CLAUDE_CODE_ENTRYPOINT="sdk-ts"`.

**CLI evidence** (each found with `LC_ALL=C grep -a -F` in `~/.local/share/claude/versions/2.1.335`; `sdk-rs` is found 0 times):
- `cli 2.1.335` `s.set("CLAUDE_CODE_ENTRYPOINT",e?"sdk-cli":"cli")`: the label the CLI gives itself under an SDK that sets none.
- Switches that hold `sdk-cli`: `e==="sdk-ts"||e==="sdk-py"||e==="sdk-cli"` (the SDK-session test, found twice); `case"sdk-cli":case"sdk-ts":case"sdk-py":return"claude_code_sdk"` (the client platform of API requests); `"cli","sdk-cli","sdk-py","sdk-ts","claude-vscode","claude-desktop","claude-desktop-3p"` (per-model client settings); `"cli","claude-code-github-action","claude-desktop","claude-desktop-3p","claude-vscode","sdk-cli","sdk-py","sdk-ts"` (the 400,000-token auto-compact default).
- Switches that hold `sdk-ts` and `sdk-py` but not `sdk-cli`: `e.entrypoint==="sdk-ts"||e.entrypoint==="sdk-py"` (request attributes, already named in `tasks/parity-audit-2-decisions.md:95-97`); `case"sdk-ts":case"sdk-py":return"sdk_option"` (where the model choice came from: `sdk_option` against `cli_flag`); `n==="sdk-ts"||n==="sdk-py"?"sdk"` (a publish context: `sdk` against `print`). The last two are not named in the earlier records.

**Rust starting point:**
- `docs/validation/entrypoint-label.md` (CLI 2.1.329: the binary reading and the offline agents table, the method to repeat).
- `docs/validation/entrypoint-switches-2.1.334.md:51-104` (counting the switches, and the offline `get_context_usage` run).
- `tasks/parity-audit-2-decisions.md:76-100` (the `sdk-cli` interim and the two differences it was known to leave).
- `crates/claude-agent-rust-sdk/tests/offline_cli.rs:57-70` (the offline options: placeholder key, closed port, empty home and configuration, `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`).

**Acceptance Criteria:**
- [ ] Given `docs/validation/entrypoint-labels-2.1.335.md`, then it records the date, the CLI 2.1.335 binary it read, and the offline method: placeholder API key, `ANTHROPIC_BASE_URL` on a closed local port, empty home and configuration directories, `DISABLE_TELEMETRY=1` and `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`, so no request reaches the API or telemetry
- [ ] Given the record, then a table gives the number of occurrences in CLI 2.1.335 of `sdk-rs` and of each switch string of this story's CLI evidence, each marked as holding `sdk-cli` or not, with the commands that count them
- [ ] Given the record, then a table gives the `agents` list of the `init` message for `CLAUDE_CODE_ENTRYPOINT` set to `sdk-py`, `sdk-cli` and `sdk-rs`, and unset, from one offline run each
- [ ] Given the record, then a table gives `autoCompactThreshold` and `rawMaxTokens` of a `get_context_usage` answer for the same four labels, from offline runs
- [ ] Given the record, then it lists what `sdk-cli` still misses next to `sdk-py`: the three switches that hold only `sdk-ts` and `sdk-py`, and telemetry that counts the session as `sdk-cli`
- [ ] Given the record shows the `agents` of `sdk-cli` differing from those of `sdk-py`, or `sdk-cli` absent from one of the four switches that hold it in this story's CLI evidence, then US-101 is `BLOCKED` and the PRD changelog records why
- [ ] Given `sdk-rs` occurs in CLI 2.1.335, then the record says where, and the PRD changelog reopens the default label as a question for the owner instead of US-101 proceeding
- [ ] Given the record, then it changes no code, no test and no row of `parity/behaviors.toml`

#### US-101: Send `sdk-cli` by default and `sdk-rs` on request
**Description:** As a Rust application developer, I want my sessions labeled with an entrypoint the CLI knows so that they get the agents, the client platform and the SDK settings a Python session gets; and as the SDK maintainer, I want `sdk-rs` one `env` value away, through the override both reference SDKs already offer, for the day the CLI learns it.

**Priority:** P0
**Size:** M
**Dependencies:** Blocked by US-092, US-094, US-100

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:759-761`: the comment, "defaults to sdk-py regardless of inherited process env; options.env can override it".
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:767-769`: the label, then `**self._options.env`, then `CLAUDE_AGENT_SDK_VERSION`.

**TypeScript reference:**
- TS 0.3.335 `sdk.mjs`: `if(!Nt.CLAUDE_CODE_ENTRYPOINT)Nt.CLAUDE_CODE_ENTRYPOINT="sdk-ts"`: TypeScript names itself and keeps an inherited label (theme D03, rule R3(d): Rust follows Python and overrides it).

**CLI evidence** (row TR32 and its theme D02 are R1):
- `cli 2.1.335` `s.set("CLAUDE_CODE_ENTRYPOINT",e?"sdk-cli":"cli")`: `sdk-cli` is the CLI's own label for a run under an SDK that sets none, so it claims no other SDK.
- `cli 2.1.335` `case"sdk-cli":case"sdk-ts":case"sdk-py":return"claude_code_sdk"`: `sdk-cli` gets the SDK client platform; `sdk-rs` falls to the interactive default.
- `cli 2.1.335` `e==="sdk-ts"||e==="sdk-py"||e==="sdk-cli"`: the SDK-session test, false for `sdk-rs`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/environment.rs:8-9` (`ENTRYPOINT_VARIABLE`, `ENTRYPOINT`), `:242-245` (the label, then `options.env`), unit tests `:344` (`layers_apply_in_the_upstream_order`) and `:376` (`caller_can_override_the_entrypoint_and_set_claudecode`).
- `src/types/options.rs:650-651` (`env_var`, whose rustdoc gains the `sdk-rs` route).
- Tests that assert `sdk-rs`: `tests/transport.rs:248` (in `the_child_environment_is_built_in_the_documented_order`), `:310-329` (`the_auto_compact_window_set_by_the_caller_reaches_the_cli_next_to_the_sdk_rs_entrypoint`), `tests/sdk_mcp.rs:1587`; `tests/offline_cli.rs:136-153` (`a_session_with_the_sdk_rs_entrypoint_lists_the_agent_a_python_session_does_not`); `tests/e2e/handshake.rs:13-18` and `tests/e2e/harness.rs:17-18` (the end-to-end test that expects `sdk-rs`).
- `crates/claude-agent-rust-sdk/tests/workspace.rs:151-162` (`the_entrypoint_label_and_the_run_time_names_follow_the_crate_name`, which pins `const ENTRYPOINT: &str = "sdk-rs";`).
- `parity/differences.toml:25-31` (`[wire.entrypoint-label]`), `parity/cases/env-overrides-entrypoint.json`, `parity/cases/inherited-environment.json`; `docs/migration.md:79-87`.

**Acceptance Criteria:**
- [ ] Given default options and a fake CLI that reports `CLAUDE_CODE_ENTRYPOINT`, when `query()` starts it, then the CLI receives `sdk-cli` (`tests/transport.rs`)
- [ ] Given the same, when `ClaudeSdkClient::connect` starts it, then the CLI receives `sdk-cli`
- [ ] Given `CLAUDE_CODE_ENTRYPOINT=cli` in the inherited environment and default options, when the CLI starts, then it receives `sdk-cli`, as Python overrides an inherited label
- [ ] Given `.env_var("CLAUDE_CODE_ENTRYPOINT", "sdk-rs")`, when the CLI starts, then it receives `sdk-rs`
- [ ] Given `.env_var("CLAUDE_CODE_ENTRYPOINT", "")`, when the CLI starts, then it receives the empty value as given, as Python passes `options.env` unchanged
- [ ] Given the public API, then no item is added or changed: the `sdk-rs` route is the existing `env` option, documented in the rustdoc of `ClaudeAgentOptionsBuilder::env_var` and in the crate docs of `src/lib.rs`
- [ ] Given the pinned CLI offline, when a session opens with default options, then its `init` message lists no `claude-code-guide` agent (new ignored test in `tests/offline_cli.rs`, run by the `offline-cli` job)
- [ ] Given the pinned CLI offline, when a session opens with `CLAUDE_CODE_ENTRYPOINT=sdk-rs` in `env`, then its `init` message lists `claude-code-guide`, which replaces `a_session_with_the_sdk_rs_entrypoint_lists_the_agent_a_python_session_does_not`
- [ ] Given the end-to-end handshake test, then it expects `sdk-cli` with default options and its name and the copy of it in `tests/e2e/harness.rs` say "default entrypoint"; it is compiled, not run
- [ ] Given `the_auto_compact_window_set_by_the_caller_reaches_the_cli_next_to_the_sdk_rs_entrypoint` (`tests/transport.rs:313`), then it is rewritten for the `sdk-cli` default (default options plus the window variable; the CLI receives both values) and renamed `the_auto_compact_window_set_by_the_caller_reaches_the_cli_next_to_the_default_entrypoint`, and its doc comment cites what `docs/validation/entrypoint-labels-2.1.335.md` records for the window under `sdk-cli`; `parity/tests.toml` has no key to update, since the test is Rust-only and no upstream test maps to it
- [ ] Given the policy test of `tests/workspace.rs:151`, then it pins `const ENTRYPOINT: &str = "sdk-cli";` and keeps its checks of the run-time names, under a name that no longer says the label follows the crate name
- [ ] Given `[wire.entrypoint-label]`, then it reads `rust = '"sdk-cli"'` and `category = "rust-follows-cli"`, and its reason cites rule R1, the CLI's own label, the switches `sdk-cli` shares with `sdk-py`, the three it does not (request attributes, model-choice source, publish context), and the `sdk-rs` route
- [ ] Given `cargo xtask parity-diff`, when the cases run, then `env CLAUDE_CODE_ENTRYPOINT` differs from Python only through that entry, and `env-overrides-entrypoint` still shows the caller's value on both sides
- [ ] Given `docs/migration.md:79-87`, then the paragraph says that the crate sends `sdk-cli` where Python sends `sdk-py`, what a session gets and misses with each label, as `docs/validation/entrypoint-labels-2.1.335.md` records it, and how to send `sdk-rs`
- [ ] Given `CHANGELOG.md`, then a `### Changed` entry under `## Unreleased` states the new default label, why, and the `env` route to `sdk-rs`
- [ ] In `parity/behaviors.toml`, row TR32 (which carries theme D02) is `aligned` with `evidence` naming the test of the first criterion, and holds no `story`

---

### EP-023: Command line and environment

The arguments and the environment the crate gives the CLI follow the rule: option values are bound to their flag as the TypeScript SDK binds them, the sandbox block fails closed as TypeScript makes it, argument values are spelled as Python spells them, and the environment keeps what the program set where a reference keeps it.

**Definition of Done:**
- No option value can be read by the CLI as a flag of its own: every typed option travels as `--flag=value`, except the two fixed `stream-json` values and the JSON-or-path flags, which keep TypeScript's rule.
- An enabled sandbox reaches the CLI with `failIfUnavailable: true` unless the program set it, and a `null` the program wrote in the sandbox option reaches the CLI.
- A settings file path combined with the sandbox option fails before the CLI is spawned.
- `--max-budget-usd` and the JSON values on the command line are byte for byte what Python writes.
- `CLAUDE_AGENT_SDK_VERSION` from the `env` option, `NoDefaultCurrentDirectoryInExePath`, and the Windows credential directory of a store resume reach the CLI as the selected reference sets them.
- Rows TR2, TR19, TR24, TR25, D20, TR23, TR7, TR10, TR15, TR17, TR36, TR46 and D05 are `aligned` in `parity/behaviors.toml`.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`):
- **Folders:** `src/claude_agent_sdk/_internal/transport/` (`subprocess_cli.py`, which builds the command line and the environment) and `src/claude_agent_sdk/_internal/` (`session_resume.py`).
- **Upstream branch:** `fix/flag-equals-value` (commit `9104964`, "pass option values to the CLI as --flag=value", "as the TypeScript SDK sends them") makes Python send the equals form too; it is not on a tag.

**TypeScript reference** (npm `@anthropic-ai/claude-agent-sdk@0.3.335`, local copy `/home/arthur/.cache/claude-sdk-rust-audit/upstream/ts-335/package/`):
- `sdk.mjs` builds the command line in one function: `function ib(e,t){let n=String(t);if(n.length>1` is its rule for flags that keep two arguments.
- `claude-agent-sdk-typescript/CHANGELOG.md:361`: the values of named options are sent in the same argument as their flag.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/command.rs:1-24` (module docs listing the deliberate differences), `:43-241` (`build_arguments`), `:243-255` (`Arguments::flag` and `Arguments::pair`), `:381-424` (`build_settings_value`).
- `crates/claude-agent-rust-sdk/src/transport/environment.rs:180-279` (`Environment`, `build_environment`).
- `crates/claude-agent-rust-sdk/src/resume.rs:206-218` (`MaterializedResume::apply`).
- Tests: `crates/claude-agent-rust-sdk/tests/command.rs` (reads the arguments through `SubprocessTransport::command_arguments`, `src/transport/subprocess.rs:186`), `tests/process_env.rs`, `tests/session_resume.rs`.
- Harness: `xtask/src/differential/compare.rs:1-34` (an argument `--name=value` is kept apart from `--name value`, under the key `--name=`; JSON values are compared parsed), `xtask/src/differential/ledger.rs:195-206` (an entry matches one case, or every case with `case = "*"`, by location and by exact values).

#### US-102: Bind option values with the equals form
**Description:** As a Rust application developer, I want every option value bound to its flag in one argument so that a value that starts with dashes, such as a model name or a directory, can never switch on a CLI flag.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092
**Rows closed:** TR2 (R1), TR19 (R3a)

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:571-572`: `--model` and its value as two arguments (main); `:532`: `--system-prompt-file` and its path as two arguments, even when the path starts with `-`.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:594-598`: `--resume=` already uses the equals form, which "always binds the value to the flag".
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:690-704`: extra args; a value that starts with `-` goes as `--flag=value`, and the comment at `:695-700` says it "Mirrors the equivalent guard in the TypeScript SDK".
- `tests/test_transport.py:1005` (`test_build_command_with_extra_args`) and `:2807` (`test_dash_leading_value_uses_equals_form`).

**TypeScript reference:**
- `sdk.mjs` `Z.push(it("--model",g))`, and the same `it(...)` form for `--tools`, `--allowedTools`, `--add-dir` (`Z.push(it("--add-dir",me))`), `--permission-mode` (`Z.push(it("--permission-mode",_))`), `--setting-sources` and `--json-schema`.
- `sdk.mjs` `Z.push("--tools=default")` and `Z.push(it("--tools",G.join(",")))`: an empty list gives `--tools=`.
- `sdk.mjs` `function ib(e,t){let n=String(t);if(n.length>1`: two arguments, unless the value is longer than one character and starts with `-`; used for `--mcp-config` (`Z.push(...ib("--mcp-config",ie({mcpServers:R})))`) and for every extra arg, `settings` included (`for(let[me,bn]of Object.entries(Rt))if(bn===null)Z.push(`).
- `claude-agent-sdk-typescript/CHANGELOG.md:361`, `:886`, `:909`.

**CLI evidence:**
- `cli 2.1.335` `process.argv.includes("--agent-teams")` and `cli 2.1.335` `process.argv.includes("--ignore-persisted-trust")`: the CLI scans its raw arguments, so a two-argument value equal to such a flag switches it on; a value inside `--flag=value` cannot.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/command.rs:48-49` (the fixed `--output-format stream-json` and `--verbose`), `:51-237` (every `arguments.pair` call), `:125-128` (`--add-dir` as two `OsString`s), `:141-151` (`--mcp-config`, JSON text and path), `:193-202` (extra args: `value.starts_with('-')` gives the equals form, so a lone `-` does too), `:239` (`--input-format stream-json`).
- `crates/claude-agent-rust-sdk/tests/command.rs:205` (`resume_and_session_id_use_the_equals_form`), `:620` (`extra_args_forms`), `:633` (`dash_leading_extra_arg_value_uses_the_equals_form`).
- Parity cases `parity/cases/every-cli-option.json` and `every-other-cli-option.json` set every typed option.

**Acceptance Criteria:**
- [ ] Given `model("m")`, when the command line is built (`SubprocessTransport::command_arguments`, `tests/command.rs`), then it holds the argument `--model=m` and no argument `--model`
- [ ] Given the options of `parity/cases/every-cli-option.json` and `every-other-cli-option.json`, when the command line is built, then each typed option value is in one `--flag=value` argument, and the only flags followed by a separate value are `--output-format` and `--input-format` (fixed values), and `--system-prompt-file`, `--settings`, `--mcp-config` and extra args, whose value is a separate argument unless it starts with `-` (TS `ib`, R1 before Python's two-argument form at `subprocess_cli.py:532`); `--system-prompt` and `--append-system-prompt` are left to the control epic (US-117), which moves the system prompt to the initialize request, as TS does
- [ ] Given `tools` set to an empty list, when the command line is built, then it holds `--tools=`
- [ ] Given two `add_dirs`, one of them a path that is not valid UTF-8 (Unix only), when the command line is built, then it holds `--add-dir=<first>` then `--add-dir=<second>`, each with the bytes of its path
- [ ] Given `model` set to `--ignore-persisted-trust`, when the command line is built, then it holds `--model=--ignore-persisted-trust` and no argument equals `--ignore-persisted-trust`
- [ ] Given an inline JSON `settings`, when the command line is built, then `--settings` and the JSON are two arguments
- [ ] Given `settings` set to the path `-local.json`, when the command line is built, then it holds `--settings=-local.json`
- [ ] Given a `SystemPromptFile` whose path is `-x.md`, when the command line is built, then it holds `--system-prompt-file=-x.md` and no argument `-x.md`
- [ ] Given `McpServers::Path` of `-servers.json`, when the command line is built, then it holds `--mcp-config=-servers.json`
- [ ] Given the extra arg `("input", Some("-"))`, when the command line is built, then it holds `--input` followed by the argument `-`
- [ ] Given the extra arg `("resume", Some("--version"))`, when the command line is built, then it holds `--resume=--version` and no argument `--version`
- [ ] Given two recordings where one side sends `--name value` and the other `--name=value` with the same value, when the differential harness compares them, then it reports one difference at `arg --name (form)` with the values `"separate"` and `"equals"`, and none at `arg --name` or `arg --name=`
- [ ] Given the same two forms with different values, when the harness compares them, then it reports the form difference and the value difference
- [ ] Each flag whose form now differs from Python has one `[wire]` entry with `case = "*"`, location `arg --<name> (form)`, category `deliberate`, and a reason that names R1 and the raw-argument scans of CLI 2.1.335, and the harness matches every existing case with them
- [ ] A new case `parity/cases/extra-arg-lone-dash.json` sends the extra arg `-`, and its form difference from Python is the one `[wire]` entry of that case, whose reason names R3a and `subprocess_cli.py:695-700`
- [ ] The module docs of `src/transport/command.rs` list the equals form among the deliberate differences
- [ ] In `parity/behaviors.toml`, rows TR2 and TR19 are `aligned` with `evidence` naming the test of the first criterion and the test of the lone-dash criterion
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` that states the new argument form and the two-argument exceptions

#### US-103: Merge the sandbox block as the references do
**Description:** As a Rust application developer who enables the sandbox, I want the CLI to refuse to run commands when it cannot sandbox them, every value I wrote to reach it, and a settings file combined with the sandbox option refused, so that a missing dependency or a replaced `sandbox` block never runs my commands unsandboxed.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092
**Rows closed:** TR24 (R3c), D20 (R3c), TR25 (R2), TR23 (R3c: TS fails closed on a security control; the audit recorded it `aligned` with Python)

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:471`: the sandbox option replaces the settings' `sandbox` block as given, `None` values included, and adds no `failIfUnavailable`.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:474`: `json.dumps(settings_obj)` writes a `None` as `null`.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:451-474`: a `settings` file path is read (`:465-470`) and its whole `sandbox` block replaced by the option (`:471`), so keys of the file's block such as `failIfUnavailable` are dropped without a word.
- `tests/test_transport.py:1674` (`test_build_command_with_sandbox_only`) and `:1893` (`test_sandbox_network_config`).

**TypeScript reference:**
- `sdk.mjs` `if(t.enabled===!0&&s.failIfUnavailable===void 0)s.failIfUnavailable=!0`: set after the merge, so a value from the option or from the settings' block wins.
- `sdk.mjs` `if(ret.has(o)||s===void 0)continue;`: the merge skips only `undefined`; a `null` replaces the settings' value.
- `sdk.mjs` `if(r&&!eet(r))throw Error("Cannot use both a settings file path and the sandbox option.`: a settings value that is not inline JSON, combined with the sandbox option, is refused before the CLI starts; the settings value includes a `settings` entry of the extra args.
- `sdk.d.ts:2369-2374`: the `failIfUnavailable` default, "unless this option or an inline `settings` sandbox block sets it".
- `claude-agent-sdk-typescript/CHANGELOG.md:1441`.

**Other upstream evidence:**
- `cli 2.1.335` `pYo="Sandbox required but unavailable"`: the pinned CLI reads `failIfUnavailable` and stops with that error, so the fail-closed path exists (the support R3c asks for).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/command.rs:388-424` (`build_settings_value`; a file path is read at `:403-413`), `:446-465` (`without_null`, which drops every `null`), `:518-567` (`merge_sandbox_settings`).
- `crates/claude-agent-rust-sdk/tests/command.rs:689` (`sandbox_alone_becomes_the_settings_object`), `:721`, `:742`; the settings-file tests `:776` (`sandbox_reads_a_relative_settings_file_from_the_working_directory`), `:796`, `:838`, `:1146`, `:1211`.
- `parity/tests.toml:1120-1122` and `:1124`: the Python tests that read a settings file with a sandbox, mapped to those Rust tests.
- `parity/differences.toml:117-159` (`[wire.sandbox-merge-*]`, `[wire.sandbox-extra-args-*]`); cases `parity/cases/sandbox-alone.json`, `sandbox-merged-into-settings.json`, `sandbox-merges-settings-block.json`, `sandbox-with-extra-args-settings.json`.

**Acceptance Criteria:**
- [ ] Given `sandbox` with `enabled: true` and no `failIfUnavailable` in the option or in the settings, when the command line is built, then the `--settings` value holds `sandbox.failIfUnavailable: true`
- [ ] Given `enabled: true` and `failIfUnavailable: false` in the option (through `SandboxSettings::extra`), when the command line is built, then the value sent is `false`
- [ ] Given `enabled: true` in the option and `failIfUnavailable: false` in the `sandbox` block of the inline settings, when the command line is built, then the value sent is `false`
- [ ] Given `enabled` false or unset, when the command line is built, then no `failIfUnavailable` is added
- [ ] Given `enabled: true` and `failIfUnavailable: null` in the option, when the command line is built, then the value sent is `null` and no `true` is added
- [ ] Given a sandbox option whose `extra` holds `"x": null`, when the command line is built, then the `sandbox` block sent holds `"x": null`
- [ ] Given a `null` in the option for a key the settings' block sets, when the command line is built, then the block sent holds `null` for that key
- [ ] Given a combined list (`filesystem.denyRead`) whose option items include a `null`, when the command line is built, then the list sent keeps the `null` after the settings' items
- [ ] Given a `sandbox` option and `settings` given as a file path, when `connect` runs, then it fails with `ErrorKind::Config` before the CLI starts, and the message names both `settings` and `sandbox`
- [ ] Given the same options and a path to a file that does not exist, when `connect` runs, then the error is the same `ErrorKind::Config` error, since the file is not read
- [ ] Given a `sandbox` option, no `settings` option, and a `settings` entry of `extra_args` that is a file path, when `connect` runs, then it fails with the same `ErrorKind::Config` error
- [ ] Given a `settings` file path and no `sandbox` option, when the command line is built, then the path is sent as given
- [ ] The rustdoc of `ClaudeAgentOptions::sandbox` states the `failIfUnavailable` default, that `null` values are sent, and that a settings file path cannot be combined with it
- [ ] The cases with an enabled sandbox report `failIfUnavailable` only through one new `[wire]` entry (`case = "*"`, location `arg --settings /sandbox/failIfUnavailable`, Python absent, Rust `true`) whose reason names R3c and TS 0.3.335
- [ ] A new case `parity/cases/sandbox-null-values.json` sends `null` values in the option and matches Python with no new entry
- [ ] `parity/differences.toml` has a `[behavior]` entry for the refused settings file, whose `python` says Python reads the file and replaces its whole `sandbox` block (`subprocess_cli.py:465-471`), whose reason names R3(c) and TS 0.3.335 with the sentence "TS fails closed on a security control", and whose test is that of the refusal criterion
- [ ] The `parity/tests.toml` entries at `:1120-1122` and `:1124` name the refusal test, each with a `note` naming the difference
- [ ] In `parity/behaviors.toml`, rows TR24, D20, TR25 and TR23 are `aligned` with `evidence` naming the tests of the first, sixth and ninth criteria
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for the default, for the `null` values, which the 0.3.1 entry said were dropped, and for the refused settings file

#### US-104: Spell argument values as Python does
**Description:** As the SDK maintainer, I want the budget, the thinking switch and the JSON values on the command line written as the selected reference writes them so that the CLI receives the same text from every SDK, and a wildcard skill name never widens a permission rule.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092
**Rows closed:** TR7 (R3c), TR10 (R3d), TR15 (R1), TR17 (R3d)

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:153`: a skill name ending in `:*` or ` *` is refused; `__*` is accepted. Test `tests/test_transport.py:776`.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:562-563`: `str(max_budget_usd)` (`1e-05`, `1e+16`, `5.0`).
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:721-724`: `max_thinking_tokens` 0 goes as `--max-thinking-tokens 0`. Test `tests/test_transport.py:357`.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:474`, `:636`, `:738`: `json.dumps` for the merged settings, `--mcp-config` and `--json-schema` (`", "` and `": "` separators, every character outside ASCII escaped as `\uXXXX`, floats in `repr` form).

**TypeScript reference:**
- `sdk.mjs` `e.endsWith("__*")`, next to the `:*` and ` *` checks; `claude-agent-sdk-typescript/CHANGELOG.md:832`.
- `sdk.mjs` `Z.push(it("--max-budget-usd",`: JavaScript number text (`0.00001`, `1e-7`); recorded as the TS difference of TR10.
- `sdk.mjs` `Yu=ls===0?{type:"disabled"}:{type:"enabled",budgetTokens:ls}` and `Z.push("--thinking=disabled")`.
- `sdk.mjs` `Z.push(it("--json-schema",ie(S)))`: compact JSON; recorded as the TS difference of TR17.

**CLI evidence:**
- `cli 2.1.335` `process.env.MAX_THINKING_TOKENS?U_(process.env.MAX_THINKING_TOKENS):e.maxThinkingTokens`: an inherited `MAX_THINKING_TOKENS` overrides `--max-thinking-tokens 0`.
- `cli 2.1.335` `else if(e.thinking==="disabled")et={type:"disabled"}`: `--thinking disabled` is not overridden.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/command.rs:23-24` (module docs on the budget spelling), `:77-79` (`format!("{budget:?}")`), `:204-226` (thinking), `:134-135`, `:236` and `:423` (`Value::to_string` for `--mcp-config`, `--json-schema` and `--settings`), `:320-330` (`validate_skill_name`).
- `parity/differences.toml:41-56` (`[wire.budget-exponent-spelling]`, `[wire.budget-integer-spelling]`).
- `crates/claude-agent-rust-sdk/tests/command.rs:350` (`max_thinking_tokens_alone`), `:580` (`other_invalid_skill_names_are_rejected_with_their_reason`).

**Acceptance Criteria:**
- [ ] Given `Skills::List` holding `mcp__server__*`, when the command line is built, then it fails with `ErrorKind::Config` whose message says wildcard-suffix names are not allowed
- [ ] Given `Skills::List` holding `mcp__server__tool`, when the command line is built, then it holds `Skill(mcp__server__tool)`
- [ ] Given `max_budget_usd` of `0.00001`, `2.5e-7`, `1e16` and `1.5e300`, when the command line is built, then the values are `1e-05`, `2.5e-07`, `1e+16` and `1.5e+300`
- [ ] Given `max_budget_usd` of `0.0001`, `0.1` and `5.0`, when the command line is built, then the values are `0.0001`, `0.1` and `5.0`
- [ ] Given `max_budget_usd` of NaN, positive infinity and negative infinity, when the command line is built, then the values are `nan`, `inf` and `-inf`, as Python's `str` writes them
- [ ] Given `max_thinking_tokens(0)` and no `thinking`, when the command line is built, then it holds `--thinking=disabled` and no `--max-thinking-tokens`
- [ ] Given `max_thinking_tokens(4096)` and no `thinking`, when the command line is built, then the `--max-thinking-tokens` value is `4096`
- [ ] Given `max_thinking_tokens(0)` and `thinking` adaptive, when the command line is built, then it holds `--thinking=adaptive` and no `disabled`
- [ ] Given an output schema `{"type":"object","properties":{"a":{"type":"string"}}}`, when the command line is built, then the `--json-schema` value is the text `{"type": "object", "properties": {"a": {"type": "string"}}}`
- [ ] Given a schema string holding `é`, U+1F600 and U+007F, when the command line is built, then they are written `\u00e9`, `\ud83d\ude00` and `\u007f`, as Python's `json.dumps` writes them (`ensure_ascii`): probed on CPython 3.15.2, `json.dumps({"a":"é😀\x7f"})` gives `{"a": "\u00e9\ud83d\ude00\u007f"}`
- [ ] Given schema numbers `1e-05`, `2.0` and `2`, when the command line is built, then they are written `1e-05`, `2.0` and `2`
- [ ] Given `McpServers::Map` with `McpServersDelivery::Argv` and one stdio server built with `McpStdioServerConfig::new`, which holds no `type` key (US-116 decides that key), when the command line is built, then the `--mcp-config` value is the text Python's `json.dumps` writes for it
- [ ] Given a `sandbox` option and inline settings, when the command line is built, then the `--settings` value is written by the same writer
- [ ] Given inline `settings` and no `sandbox`, or `McpServers::Json`, when the command line is built, then the text is passed as given
- [ ] `[wire.budget-exponent-spelling]` is removed, `[wire.budget-integer-spelling]` stays, and the module docs of `src/transport/command.rs` say the budget is written as Python's `str` writes a float
- [ ] A new case `parity/cases/thinking-tokens-zero.json` sets `max_thinking_tokens` to 0, and its differences from Python, at `arg --thinking` and at `arg --max-thinking-tokens`, are one new `[wire]` entry each, whose reason names R1 and the CLI's `MAX_THINKING_TOKENS` override
- [ ] `parity/differences.toml` has a `[behavior]` entry for the `__*` refusal, naming R3c and the test of the first criterion
- [ ] In `parity/behaviors.toml`, rows TR7, TR10, TR15 and TR17 are `aligned` with `evidence` naming the tests of the first, third, sixth and ninth criteria, and rows TR10 and TR17 keep their `typescript` values

#### US-105: Environment precedence and Windows variables
**Description:** As a Rust application developer, I want the variables I set to reach the CLI where a reference lets them, and the Windows safeguards TypeScript sets, so that the CLI reports my version, finds my credentials after a store resume on Windows, and never runs an executable from its working directory.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092
**Rows closed:** TR36 (R3b + R3d), TR46 (R3b), D05 (R3c). TR45 is out of score (R4), recorded by US-092.

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:764-770`: inherited variables, then `CLAUDE_CODE_ENTRYPOINT`, then the `env` option, then `CLAUDE_AGENT_SDK_VERSION`, which always wins.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:765`: no `NoDefaultCurrentDirectoryInExePath`.
- `src/claude_agent_sdk/_internal/session_resume.py:82-91`: a store resume sets only `CLAUDE_CONFIG_DIR`; `:340-367`: the credentials are copied, redacted, into the temporary directory.
- `tests/test_transport.py:1103` (`test_env_vars_passed_to_subprocess`) and `:1156` (`test_caller_can_override_entrypoint`).

**TypeScript reference:**
- `sdk.mjs` `if(!Nt.CLAUDE_AGENT_SDK_VERSION)Nt.CLAUDE_AGENT_SDK_VERSION="0.3.335"`: a value from the `env` option is kept.
- `sdk.mjs` `process.env.CLAUDE_AGENT_SDK_VERSION="0.3.335";let{abortController`: an inherited value is overwritten (TS also writes its own process environment, which the crate leaves out: R3d).
- `sdk.mjs` `if(Nt.CLAUDE_CONFIG_DIR=r,process.platform==="win32")Nt.CLAUDE_SECURESTORAGE_CONFIG_DIR=`: on Windows, the `env` option's value, then the process's, then the option's `CLAUDE_CONFIG_DIR`, then the process's, else `""`.
- `sdk.mjs` `process.env.NoDefaultCurrentDirectoryInExePath="1"`: set at load on every platform, so the CLI inherits it.
- `claude-agent-sdk-typescript/CHANGELOG.md:1184`.

**Other upstream evidence:**
- `cli 2.1.335` `function m9(){let t=process.env.CLAUDE_SECURESTORAGE_CONFIG_DIR;if(t!==void 0)return(t||M(R(),".claude"))`: the CLI reads its credential store there, `""` meaning `~/.claude`.
- `cli 2.1.335` `process.env.NoDefaultCurrentDirectoryInExePath="1";Ns("main_tsx_entry")`: the CLI sets the variable for its own children too.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/environment.rs:231-246` (the order: inherited, entrypoint, `env` option, SDK version), `:241` (where `CLAUDECODE` is removed).
- `crates/claude-agent-rust-sdk/src/resume.rs:206-218`.
- Cases `parity/cases/env-overrides-entrypoint.json`, `inherited-environment.json`.

**Acceptance Criteria:**
- [ ] Given `env_var("CLAUDE_AGENT_SDK_VERSION", "custom")`, when a session starts under the fake CLI, then the CLI's environment (`fake_env`) holds `custom`
- [ ] Given an inherited `CLAUDE_AGENT_SDK_VERSION=old` and no such `env` option, when a session starts, then the CLI's environment holds the crate version (`tests/process_env.rs`)
- [ ] On Windows, given a resume from a session store and no related variable, when the session starts through `query` under the fake CLI, then the CLI's environment holds `CLAUDE_SECURESTORAGE_CONFIG_DIR` set to `""` (a `#[cfg(windows)]` test, run by the Windows job of the CI matrix)
- [ ] On Windows, given a store resume and `env_var("CLAUDE_CONFIG_DIR", <dir>)`, when the session starts, then `CLAUDE_SECURESTORAGE_CONFIG_DIR` is `<dir>` while `CLAUDE_CONFIG_DIR` points at the temporary directory
- [ ] Given `Platform::Windows`, a store resume, and both an `env` option and a process value of `CLAUDE_SECURESTORAGE_CONFIG_DIR`, when the options are applied, then the `env` option's value is used (a unit test that runs on every platform)
- [ ] Given a store resume on Unix, when the session starts, then no `CLAUDE_SECURESTORAGE_CONFIG_DIR` is added
- [ ] Given default options on any platform, when a session starts, then the CLI's environment holds `NoDefaultCurrentDirectoryInExePath=1`
- [ ] Given an inherited `NoDefaultCurrentDirectoryInExePath=0` and no such `env` option, when a session starts, then the CLI's environment holds `1`
- [ ] Given `env_var("NoDefaultCurrentDirectoryInExePath", "0")`, when a session starts, then the CLI's environment holds `0`
- [ ] A new case `parity/cases/env-overrides-sdk-version.json` sets `CLAUDE_AGENT_SDK_VERSION` in `env`, and its difference from Python is one new `[wire]` entry whose reason names R3b
- [ ] Every case reports `NoDefaultCurrentDirectoryInExePath` only through one new `[wire]` entry (`case = "*"`, location `env NoDefaultCurrentDirectoryInExePath`, Python absent, Rust `"1"`) whose reason names R3c
- [ ] A new `[behavior]` entry records the Windows credential directory of a store resume, naming R3b and the test of the fourth criterion
- [ ] In `parity/behaviors.toml`, rows TR36, TR46 and D05 are `aligned` with `evidence` naming the tests of the first, third and seventh criteria
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for the three changes

---

### EP-024: CLI output

What the CLI writes on stdout and stderr reaches the program as the selected reference delivers it: stderr is always read by the crate, shown on the program's own stderr when nobody asked for it, handed to the callback as written, and quoted (with secrets redacted) in the error of a failed process; stdout keeps every frame a reference keeps; and the warnings Python prints reach a program that set up no logging.

**Definition of Done:**
- With no `stderr` callback, a CLI line written to stderr appears on the program's stderr, and the CLI never holds the program's terminal as its stderr.
- A non-zero exit gives a `Process` error whose message ends with the last 2,048 characters of stderr, redacted as TypeScript redacts them, with or without a callback.
- A stdout line that is JSON but not an object, a corrupt line, a lone carriage return, and a message over 1 MiB no longer end the session.
- A program with no `tracing` subscriber sees the version warnings and the shadowed-callback warning on its stderr, the last one once per process per text.
- Rows TR71, TR72, TR75, TY27, TR88, D45, TR76, CT20, TR57, TR59, TY7, TR60, TY8, TR61, TR66, TR67, TR68 and CT95 are `aligned` in `parity/behaviors.toml`.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`):
- **Folder:** `src/claude_agent_sdk/_internal/transport/` (`subprocess_cli.py`: `_LineFramer` at `:177`, `_parse_stdout_line` at `:213`, `_handle_stderr` at `:872`, `_read_messages_impl` at `:1056`, `_check_claude_version` at `:1153`); `src/claude_agent_sdk/types.py` (the shadowed-callback warning).

**TypeScript reference** (npm `@anthropic-ai/claude-agent-sdk@0.3.335`, local copy `/home/arthur/.cache/claude-sdk-rust-audit/upstream/ts-335/package/`):
- `sdk.mjs` `stdio:["pipe","pipe","pipe"],signal:s,env:o,windowsHide:!0`: the three streams are always piped.
- `sdk.mjs` `let e=aet({input:this.processStdout})`: stdout read line by line.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/subprocess.rs`: `:31` (`DEFAULT_MAX_BUFFER_SIZE`), `:254-270` (the stderr task, started only with a callback), `:521-532` (stderr inherited without a callback), `:589-666` (`read_output`), `:668-752` (`VersionCheck`, `warn_if_untested`), `:774-884` (`StderrTail`, `forward_stderr`, `emit_stderr_line`).
- `crates/claude-agent-rust-sdk/src/transport/framing.rs:40-91` (`LineFramer`, `parse_stdout_line`, `parse_json`).
- `crates/claude-agent-rust-sdk/src/error.rs:281-300` (`Error::process`), `:539-544` (`Error::stderr`).

#### US-106: Always pipe the CLI's stderr
**Description:** As a Rust application developer, I want the crate to always read the CLI's stderr, show it on my program's stderr when I set no callback, give my callback the text as written, and keep its tail in process errors so that a failed CLI can explain itself and never stops my program at a terminal.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092
**Rows closed:** TR71 (R3b), TR72 (R3b), D45 (R3b), TR88 (R2). TR75 and TY27, the tail in the text of the error, ship with its redaction in US-107.

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:825-836`: stderr piped only with a callback, otherwise inherited, so it shows on the program's stderr.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:877-903`: each line is right-trimmed and a blank line is skipped (`:878-880`); a line without a newline is flushed once it passes `max_buffer_size` (`:900-903`), which defaults to 1 MiB (`:42`).
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:1112-1118`: the error says "Command failed with exit code N" and `stderr` is the placeholder "Check stderr output for details" (`:1116`).
- Tests: `tests/test_transport.py:2396`, `:2428`, `:2455`.

**TypeScript reference:**
- `sdk.mjs` `if(g)xn(y),this.options.stderr?.(y)`: the callback gets each decoded chunk as read, untrimmed; without a callback the text only feeds the tail.
- `sdk.mjs` `if(this.stderrTail+=y,this.stderrTail.length>2*iL)`: the tail is kept whether or not a callback is set.
- `sdk.d.ts:2528-2532` (`stderr?: (data: string) => void`); `claude-agent-sdk-typescript/CHANGELOG.md:894`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/subprocess.rs:526-532`, `:254-270`, `:655-664`, `:774-835` (8 KiB tail, `STDERR_TAIL_BYTES` at `:44`), `:837-884` (`emit_stderr_line` trims and skips blank lines at `:869-874`).
- `crates/claude-agent-rust-sdk/src/types/config.rs:1124-1139` (`StderrCallback`); `examples/stderr_callback.rs:21`.
- Tests: `tests/transport.rs:539` (`the_stderr_callback_receives_each_non_empty_line_trimmed`), `:1030` (`without_a_callback_the_error_output_is_inherited_not_piped`, a host re-exec test), `:1389` (`a_failed_process_keeps_the_last_lines_of_its_captured_error_output`).
- `parity/differences.toml:530-538` (`[behavior.process-error-stderr]`).

**Acceptance Criteria:**
- [x] Given no `stderr` callback and a CLI that writes a marker line to stderr, when a host process runs a session, then the marker appears on the host's stderr (host re-exec test, replacing the test at `tests/transport.rs:1030`)
- [x] On Linux, given no `stderr` callback, when a session is connected, then the CLI's file descriptor 2 is a pipe (`/proc/<pid>/fd/2` reads `pipe:[...]`)
- [x] Given no `stderr` callback and a host whose own stderr is closed, when the CLI writes to stderr and the session runs to its result, then the session ends normally
- [x] Given a callback and a CLI that writes `a\n` then `b\r\n`, when the session runs, then the callback receives `a\n` and `b\r\n`
- [x] Given a callback and a CLI that writes a blank line and a line with trailing spaces, when the session runs, then the callback receives `\n` and the line with its spaces
- [x] Given a callback and any stderr text, when the session ends, then the concatenation of what the callback received equals the text the CLI wrote
- [x] Given a callback and stderr bytes that are not valid UTF-8, when the session runs, then the callback receives the text with U+FFFD in their place
- [x] Given a callback, `max_buffer_size(4096)`, and a stderr line without a newline longer than 4,096 characters, when the session runs, then the callback receives it before the newline arrives
- [x] Given a callback, no `max_buffer_size`, and a stderr line without a newline longer than 1 MiB, when the session runs, then the callback receives it before the newline arrives
- [x] Given no callback and a CLI that writes `boom` to stderr and exits with code 1, when the session reads its output, then `Error::stderr()` of the `Process` error holds `boom`
- [x] Given no callback and a CLI that writes 10,000 bytes to stderr and exits with code 1, when the error is read, then `Error::stderr()` holds the last 8 KiB
- [x] The rustdoc of `Error::stderr` says it holds the last 8 KiB of the CLI's stderr, with or without a callback
- [x] The rustdoc of `ClaudeAgentOptions::stderr` says the CLI's stderr is always read, and shown on the program's stderr when no callback is set
- [x] The rustdoc of `StderrCallback` says the callback receives the text as the CLI wrote it, newlines, blank lines and trailing spaces included
- [x] The rustdoc of `ClaudeAgentOptions::max_buffer_size` says that, when the option is unset, a stdout message has no limit while a stderr line without a newline is still delivered once it reaches 1 MiB
- [x] `examples/stderr_callback.rs` trims each piece of text it receives before it tests and prints it
- [x] `[behavior.process-error-stderr]` says the error keeps the tail in `Error::stderr()` with or without a callback
- [x] A new `[behavior]` entry records the untrimmed callback text, naming R3b and the test of the fourth criterion
- [x] In `parity/behaviors.toml`, rows TR71, TR72, D45 and TR88 are `aligned` with `evidence` naming the tests of the first, fourth, fifth and second criteria (changelog 1.8: D45 is a theme of TR72, which names the test of the fourth criterion)
- [x] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for the piped stderr and the callback text

#### US-107: Quote the redacted stderr tail in process errors
**Description:** As a Rust application developer who logs errors, I want a process error's message to end with the last lines the CLI wrote to stderr, with its tokens and keys replaced as the TypeScript SDK replaces them, so that a failed session explains itself and logging it never writes a credential the CLI printed.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-106
**Rows closed:** TR75 (R3b), TY27 (R3b). The tail reaches the text of the error only here, together with its redaction.

**Python reference:**
- **No Python counterpart:** the Python error carries no stderr text (`src/claude_agent_sdk/_internal/transport/subprocess_cli.py:1112-1118`, placeholder at `:1116`).

**TypeScript reference:**
- `sdk.mjs` `Claude Code process exited with code ${e}${r}${this.formatStderrTail()}` and `sdk.mjs` `` Error(`Claude Code process terminated by signal ${t}${this.formatStderrTail()}`) ``: the tail ends both messages.
- `sdk.mjs` `formatStderrTail(){let e=Fg(Fu(this.stderrTail),iL)`: the whole buffered tail is redacted first, then cut to its last 2,048 characters (`sdk.mjs` `var uet=2000,iL=2048,$Q="sdk-exit-after-stderr-drained",det=200`), trimmed, and written as `. stderr: <tail>`, so a secret across the cut is replaced whole.
- `sdk.mjs` `if(this.stderrTail+=y,this.stderrTail.length>2*iL)`: the buffered tail holds at most 4,096 characters, so the redaction reads at most that much.
- `sdk.mjs` `function Fu(e){return[...XQe,...QQe].reduce(`: the rules, applied one after the other in this order: `sdk.mjs` `XQe=[oL.bearer,oL.basic,...vQ,oL.sk,...DQ],QQe=[...PQ,ZQe,...IQ,...LQ]` (bearer and basic credentials, `sk-ant-`, `sk-proj-` and other `sk-` keys, AWS access keys, GitHub, GitLab, Slack, Square and Facebook tokens, Slack webhook URLs, JWTs, Google API keys and OAuth secrets, Stripe keys).
- `sdk.mjs` `oL={bearer:[/\bBearer\s+`: the first rule, with a lookahead that asks for at least 8 token characters. No rule has the `u` flag, so `\s` matches JavaScript's whitespace set (no-break space and U+FEFF included), while `\w`, `\d`, `\b` and the `i` flag stay ASCII (node: `/\bBearer\s+x/.test("Bearer\u00a0x")` is true, `/k/i.test("\u212a")` is false).
- Patterns built from strings: `sdk.mjs` `function Im(e,t,n,r,o="",s="",i="g"){`, `sdk.mjs` `function Uu(e){return` (a digit within the next 65 characters) and `sdk.mjs` `function sL(e){return` (nested lookaheads: so many alphanumerics, a digit and a letter).
- `sdk.mjs` `ZQe=[new RegExp("(?<![A-Za-z0-9_-])`: the JWT rule, the only lookbehind (one character), with a lazy group.

**Rust starting point:**
- The tail of US-106 (`crates/claude-agent-rust-sdk/src/transport/subprocess.rs:774-835`) and the error built at `:655-664`.
- `crates/claude-agent-rust-sdk/src/error.rs:281-283`: the rustdoc of `Error::process` says the error output "never reaches a log through the text of the error", which this story reverses.
- No regex crate is a dependency today (`crates/claude-agent-rust-sdk/Cargo.toml`).
- **Regex approach:** the rules use positive and negative lookaheads (some nested, some lazy), one single-character negative lookbehind, lazy quantifiers, and the `i` flag; no backreference. The `regex` crate supports none of the lookarounds. Use `fancy-regex`, which adds lookahead, constant-size lookbehind and lazy quantifiers on top of `regex` and keeps JavaScript's syntax, so each TS pattern ports as written, with three translations. `\s` becomes JavaScript's explicit class `[\t\n\v\f\r \u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000\ufeff]` (Rust's Unicode `\s` misses U+FEFF and adds U+0085, which JavaScript leaves out). `\w`, `\d` and `\b` take their ASCII forms. The `i` flag folds ASCII letters only, as JavaScript does without `u`. The bound on the work is the engine's backtrack limit (`RegexBuilder::backtrack_limit`, `fancy-regex` 0.20.2 `src/lib.rs:815`), not a clock: past it, a match returns `RuntimeError::BacktrackLimitExceeded`, and the fallback leaves the stderr text out of the message (fail closed), so a redaction that cannot finish never quotes unredacted text. The input is at most 4,096 characters. The implementer pins the version after checking its docs.

**Acceptance Criteria:**
- [x] Given no callback and a CLI that writes `boom` to stderr and exits with code 1, when the session reads its output, then the `Process` error's message ends with `. stderr: boom`
- [x] Given a CLI that writes 5,000 characters to stderr and exits with code 1, when the error is read, then its message holds only the last 2,048 characters after `. stderr: `
- [x] Given a CLI that writes to stderr and is killed by a signal, when the error is read, then its message ends with the same `. stderr: ` suffix
- [x] Given a CLI that exits with code 1 and writes nothing to stderr, when the error is read, then its message has no `. stderr:` suffix
- [x] A fixture `crates/claude-agent-rust-sdk/tests/fixtures/stderr-redaction.json` holds input texts and the output TS 0.3.335's `Fu` gives for each, recorded once with Node from the npm package, offline: at least one input per rule of `XQe` and `QQe`, and near misses for each lookaround (a token one character too short, a token without a digit, a key preceded by a letter)
- [x] The fixture holds whitespace cases: `Bearer` followed by a no-break space (U+00A0), by U+FEFF, and by U+0085, each before a token, and a `Basic` credential after `:` and a no-break space
- [x] The fixture holds case-folding near misses: a Kelvin sign (U+212A) in place of `k` and a long s (U+017F) in place of `s` in text that a rule with the `i` flag would otherwise match
- [x] Given each fixture input, when the crate's redaction runs on it, then the output equals the fixture's
- [x] Given a CLI that writes `Authorization: Bearer abcdefghijklmnop1234` and `sk-ant-api03-` followed by 40 key characters, then exits with code 1, when the error is read, then its message holds `Bearer <token>` and `<token>` and neither secret
- [x] Given a CLI that writes `Bearer` and a no-break space before a 20-character token, then exits with code 1, when the error is read, then its message holds `Bearer <token>` and not the token
- [x] Given the same CLIs, when the error is read, then `Error::stderr()` holds the text as written
- [x] Given a CLI whose stderr holds a key that crosses the 2,048-character cut, when the error is read, then no part of the key is in the message (changelog 1.8: also a token longer than the quote that starts more than 4,096 characters back)
- [x] Given a backtrack limit lowered through a `testing`-feature setter and a stderr text that exceeds it, when the error is built, then the fallback path is taken (the test asserts the path, not a duration), the message has no `. stderr:` suffix, and `Error::stderr()` still holds the text
- [x] Given the default backtrack limit and each fixture input, when the redaction runs, then the fallback path is not taken
- [x] Given a `stderr` callback, when the CLI writes a token, then the callback receives it unredacted, as TS's callback does
- [x] The rustdoc of `Error::process` (`src/error.rs:281-283`) says the message ends with the redacted last 2,048 characters of the CLI's stderr, and no longer says the error output never reaches a log through the text of the error
- [x] `[behavior.process-error-stderr]` says the error carries the redacted tail in its text with or without a callback
- [x] In `parity/behaviors.toml`, rows TR75 and TY27 are `aligned` with `evidence` naming the tests of the first and second criteria
- [x] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for the redacted stderr tail in the error message

#### US-108: Add the stderr hint to initialize failures
**Description:** As a Rust application developer on a CLI older than 2.1.261, I want the error of a CLI that exits on `--await-initialize` to name the opt-out and quote its stderr without a callback so that I can fix it from the error alone.

**Priority:** P1
**Size:** S
**Dependencies:** Blocked by US-092, US-106
**Rows closed:** TR76 (R3c, TR27 chain), CT20 (R3c, TR27 chain)

**Python reference:**
- **No Python counterpart:** Python never sends `--await-initialize` (`src/claude_agent_sdk/_internal/transport/subprocess_cli.py:631-638` puts every server on `--mcp-config`).

**TypeScript reference:**
- `sdk.mjs` `this.stderrTail.includes("unknown option '--await-initialize'")`: the test, made on the tail captured with or without a callback.
- `sdk.mjs` `which puts the servers' env and headers on its command line`: the end of the hint, placed after the exit code and before the `. stderr: ` tail.
- `claude-agent-sdk-typescript/CHANGELOG.md:27`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/control/mod.rs:156-162` (`UNKNOWN_AWAIT_INITIALIZE`, `INITIALIZE_DELIVERY_HINT`), `:941-964` (`initialize_failure`, which appends the hint after the message).
- `crates/claude-agent-rust-sdk/src/types/config.rs:762-768`: the rustdoc says the hint needs a `stderr` callback.
- `crates/claude-agent-rust-sdk/tests/mcp_delivery.rs:503` (`a_cli_that_does_not_know_await_initialize_fails_with_the_opt_out_hint`).

**Acceptance Criteria:**
- [x] Given servers sent in the initialize request, no `stderr` callback, and a CLI that writes `error: unknown option '--await-initialize'` and exits with code 1, when `connect` runs, then it fails with `ErrorKind::Process` whose message names 2.1.326 and `McpServersDelivery::Argv`
- [x] Given the same failure, when the message is read, then the hint comes before `. stderr: ` and says that `Argv` puts the servers' env and headers on the command line
- [x] Given the same CLI and `McpServersDelivery::Argv`, when `connect` runs, then the error has no hint
- [x] Given servers sent in the initialize request and a CLI that exits with code 1 and other stderr text, when `connect` runs, then the error has no hint
- [x] The rustdoc of `McpServersDelivery::Initialize` no longer says a callback is needed
- [x] In `parity/behaviors.toml`, rows TR76 and CT20 are `aligned` with `evidence` naming the test of the first criterion
- [x] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for the hint without a callback

#### US-109: Frame stdout as the references do
**Description:** As a Rust application developer, I want every frame the CLI writes delivered, and a bad line skipped instead of ending my session, so that one odd line or one large tool result does not cost me the session.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092
**Rows closed:** TR57 (R3b), TR59 and TY7 (R3b), TR60 and TY8 (R3b), TR61 (R3b + R2). TR65 is aligned under R3b by US-092; this story only updates its ledger entry.

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:195-204`: lines end at `\n` only, so `{..}\r{..}\n` is one line that fails to parse; `:224` strips a CRLF's `\r`.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:227-229`: a line that does not start with `{` (an array, a string, a number, `null`) is skipped with a debug log.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:231-234`: a line that starts with `{` and does not parse raises `SDKJSONDecodeError`, which ends the stream.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:42` (1 MiB default) and `:1065-1083` (the limit counted in characters, for a complete line and for a partial one).
- Tests: `tests/test_subprocess_buffering.py:186`, `:235`, `:260`, `:331`, `:478`.

**TypeScript reference:**
- `sdk.mjs` `let e=aet({input:this.processStdout})`: Node's line reader ends a line at LF, CRLF or a lone CR, with no size limit.
- `sdk.mjs` `if(n.trim()){let r;try{r=Ge(n)}catch(o){xn(` and `sdk.mjs` `Non-JSON stdout: ${n}`: a line that does not parse is logged and skipped.
- `sdk.mjs` `for await(let e of this.transport.readMessages()){if(e.type==="control_response")`: any parsed value other than a control frame reaches the program, so an array, a string or a number is delivered; `null` throws there.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/framing.rs:45-58` (`LineFramer::push`, LF only), `:69-83` (`parse_stdout_line`: non-`{` lines skipped at `:75-79`, a parse failure is an error at `:80-82`), `:424-429` (`carriage_return_line_endings_are_tolerated`).
- `crates/claude-agent-rust-sdk/src/transport/subprocess.rs:31`, `:611-634` (limit in bytes), `:638-653` (a truncated last line is dropped).
- `crates/claude-agent-rust-sdk/src/message_parser.rs:65-83` (`parse_message` refuses a non-object), called at `src/query.rs:210` and `src/client.rs:379`; `src/control/mod.rs:659-668` (`route`).
- `crates/claude-agent-rust-sdk/tests/transport.rs:420` (`a_corrupt_line_yields_a_decode_error_and_ends_the_stream`).
- `parity/differences.toml:440-448` (`[behavior.message-limit-in-bytes]`), `:590-598` (`[behavior.nesting-depth-limit]`); `parity/tests.toml:938-946`.

**Acceptance Criteria:**
- [x] Given a CLI that writes `{"type":"a"}\r{"type":"b"}\n`, when `query()` runs, then it yields two messages, `a` then `b`
- [x] Given a CLI that writes a message line ending in CRLF, when `query()` runs, then it yields the message
- [x] Given a CLI that writes the line `[1,2]`, when `query()` runs, then it yields `Message::Unknown` holding `[1,2]`
- [x] Given a CLI that writes the lines `"text"`, `42` and `true`, when `query()` runs, then it yields three `Message::Unknown` values holding them
- [x] Given a CLI that writes the line `null` followed by a message, when `query()` runs, then it yields only that message
- [x] Given `parse_message` called with `json!([1])`, when it runs, then it still fails with `ErrorKind::MessageParse`, as Python's `parse_message` does
- [x] Given a CLI that writes `{"type":` on one line followed by a message, when `query()` runs, then it yields that message and no error
- [x] Given the same corrupt line, when the session reads it, then a `debug` event holds its first 200 characters
- [x] Given default options and a CLI that writes a 3 MiB message line, when `query()` runs, then it yields that message whole
- [x] Given `max_buffer_size(2048)` and a line of 1,500 characters that takes 3,000 bytes, when `query()` runs, then it yields the message
- [x] Given `max_buffer_size(2048)` and a line of 2,049 characters, when `query()` runs, then the stream ends with `ErrorKind::JsonDecode` whose message names the limit
- [x] Given `max_buffer_size(2048)` and a partial line of 2,049 characters with no newline yet, when the session reads it, then the stream ends with the same error
- [x] The rustdoc of `ClaudeAgentOptions::max_buffer_size` says the limit counts characters, and that when the option is unset a stdout message has no limit while a stderr line without a newline is still delivered once it reaches 1 MiB (US-106)
- [x] `[behavior.nesting-depth-limit]` stays, with a `reason` that names R3b (the line arrives with its data kept) and R4 (the levels past 512 kept as their JSON text)
- [x] `[behavior.message-limit-in-bytes]` is removed, and new `[behavior]` entries record the lone CR, the non-object values, the skipped corrupt line and the absent default limit, each naming R3b and its test
- [x] The `parity/tests.toml` entries of `test_malformed_complete_line_raises` and `test_buffer_size_exceeded` point to the tests of the seventh and eleventh criteria, with a `note` naming the difference
- [x] In `parity/behaviors.toml`, rows TR57, TR59, TY7, TR60, TY8 and TR61 are `aligned` with `evidence` naming the tests of the first, third, seventh and ninth criteria
- [x] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for the four changes

#### US-110: Warn without a tracing subscriber
**Description:** As a Rust application developer who set up no logging, I want the warnings the Python SDK prints to reach my stderr, once where Python shows them once, and no warning Python does not give, so that a CLI too old for my options is not a silent failure.

**No subscriber, defined:** no global default subscriber, that is `tracing::dispatcher::has_been_set()` returns false when the session connects (in `tracing` since the declared minimum, 0.1.40: `src/dispatcher.rs:145`). A subscriber set with `tracing::subscriber::with_default` does not count: the warnings are emitted from tasks the crate spawns, such as the stderr and stdout readers, which a scoped default does not reach. Tests that set a global default go in a test file of their own, because a process can set it only once.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092
**Rows closed:** TR66 (R3d), TR67 (R3d), TR68 (R2), CT95 (R3d)

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:1166-1175` and `:1176-1189`: `logger.warning`, which Python's last-resort handler prints to stderr when the program configured no logging.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:1153-1175`: no warning for a version other than the tested one.
- `src/claude_agent_sdk/types.py:2353-2380`: `warnings.warn`, shown "once per *process*" for each distinct message (docstring `:2359-2364`).
- Tests: `tests/test_transport.py:2356`, `tests/test_verbatim_prompts.py:233`, `tests/test_option_warnings.py:237` and `:348`.

**TypeScript reference:**
- No counterpart for the version warnings: `too old to report its version` and `verbatimPrompts is enabled, but` occur 0 times in `sdk.mjs`, which has no version check.
- `sdk.mjs` `process.emitWarning(r,{code:"CLAUDE_SDK_CAN_USE_TOOL_SHADOWED"})`: printed by Node to stderr; recorded as the TS difference of CT95.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/subprocess.rs:687-692` and `:700-704` (`tracing::warn!`), `:712-752` (`WARNED_UNTESTED`, `warn_if_untested`), `:35` and `:163` (`CLAUDE_AGENT_SDK_SKIP_VERSION_CHECK`).
- `crates/claude-agent-rust-sdk/src/control/mod.rs:813` and `:822-828` (the shadowed warning, logged at every connect).
- `crates/claude-agent-rust-sdk/src/lib.rs:130-134` and `README.md:26-28` (both say the crate warns on another version).
- Tests: `tests/transport.rs:615` (`a_cli_older_or_newer_than_the_tested_version_warns_once`), `:1156` (`the_shadow_warning_is_logged_again_on_every_session`), `:1010` (a host re-exec test to copy).
- `parity/differences.toml:230-238` (`[behavior.shadow-warning-per-session]`), `:550-558` (`[behavior.untested-cli-version]`); `parity/tests.toml:1140-1142`.

**Acceptance Criteria:**
- [x] Given no global default subscriber (changelog 1.8: read from a fresh thread, since `has_been_set()` is also true under a scoped default) and an init frame without `claude_code_version`, when a host process runs a session, then the host's stderr holds the line that starts `Claude Code at` and says it is too old to report its version
- [x] Given a global default subscriber set with `tracing::subscriber::set_global_default` in a test file of its own, and the same frame, when a host process runs a session, then the warning is one event that subscriber records and nothing is printed to the host's stderr
- [x] Given no global default and a subscriber set only with `tracing::subscriber::with_default` around the session, and the same frame, when a host process runs the session, then the host's stderr holds the warning
- [x] Given no global default subscriber, `verbatim_prompts`, and an init frame reporting `2.1.200`, when a host process runs a session, then the host's stderr holds the `verbatim_prompts is enabled, but` warning
- [x] Given an init frame reporting a version other than `CLI_VERSION`, when a session runs, then no warning is logged or printed
- [x] Given `CLAUDE_AGENT_SDK_SKIP_VERSION_CHECK` set, when a session runs on a CLI that reports no version, then no warning is logged or printed
- [x] Given two sessions connected in one process with the same shadowed `can_use_tool` configuration, when both connect, then the warning is emitted once
- [x] Given a second configuration whose warning names another tool, when it connects in the same process, then its warning is emitted once too
- [x] Given no global default subscriber and a shadowed configuration, when a host process connects, then the host's stderr holds the warning text
- [x] Given no global default subscriber and a host whose stderr is closed, when a warning is due, then the session goes on without a panic
- [x] The crate docs at `src/lib.rs:130-134` and `README.md` no longer say the crate warns on another CLI version, and say that warnings go to stderr when no global default subscriber is set
- [x] `[behavior.untested-cli-version]` is removed, `[behavior.shadow-warning-per-session]` describes one warning per process per text, and the `parity/tests.toml` entries at `:1141` and of `test_repeat_shadowed_configs_dedupe_under_default_filter` name the tests of the fifth and seventh criteria
- [x] In `parity/behaviors.toml`, rows TR66, TR67, TR68 and CT95 are `aligned` with `evidence` naming the tests of the first, fourth, fifth and seventh criteria
- [x] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for the printed warnings, the removed version warning and the shadowed warning

---

### EP-025: Process lifecycle and the pinned CLI

By default the CLI is a plain child of the program, as in both references: it shares the program's process group and console, only it is signaled when the session closes, and it gets `SIGTERM` (or, on Windows, the end of its input) when the program exits. Under R0(e), a session, transport or runtime the program drops still ends the CLI process itself. The Rust-only protections for the rest of the tree (own process group, process-tree kill, parent-death signal, kill-on-close Job Object) stay available behind one option. Windows `PATH` search behaves as Python's, and a program can install the CLI release the crate is pinned to, which discovery then finds before `PATH`.

**Definition of Done:**
- With default options on Unix, a `SIGINT` sent to the program's process group reaches the CLI (Unix test), and the CLI's stderr is a pipe (US-106, Linux test), so a terminal setting cannot stop the CLI for writing to the terminal.
- With default options on Windows, the CLI shares the program's console (Windows test) and sees the end of its input when the program exits.
- With default options, dropping the session, its transport or the runtime without closing still ends the CLI process (R0(e)).
- `ProcessScope::Tree` restores today's supervision, test for test.
- With the `install-cli` feature, `cli::install_cli()` puts `CLI_VERSION` in the reserved directory after checking its digest (and, with US-115, the signed manifest), and `find_cli()` returns it before `PATH`.
- Rows TR85, TR86, TR87, TR89, TR50 and TR48 are `aligned` in `parity/behaviors.toml`.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`):
- **Folders:** `src/claude_agent_sdk/_internal/transport/` (`subprocess_cli.py`: spawn at `:828-836`, close at `:984-1001`, the exit hook at `:68-82`, discovery at `:272-343`) and `scripts/` (`download_cli.py`, which bundles the CLI in the wheel).

**TypeScript reference** (npm `@anthropic-ai/claude-agent-sdk@0.3.335`, local copy `/home/arthur/.cache/claude-sdk-rust-audit/upstream/ts-335/package/`):
- `sdk.mjs` `stdio:["pipe","pipe","pipe"],signal:s,env:o,windowsHide:!0`: no `detached`, so the CLI stays in the program's process group.
- `claude-agent-sdk-typescript/CHANGELOG.md:1341`: the SDK ships the native CLI as a per-platform optional dependency.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/process/mod.rs:1-13` (the supervision contract), `:83-85` (`kill_on_drop` on Windows, `sys::prepare`), `:114-130` (the Linux spawning thread that ties the parent-death signal to the process).
- `crates/claude-agent-rust-sdk/src/process/sys.rs:362-390` (own group, `PR_SET_PDEATHSIG`), `:392-466` (`ProcessTree` on Unix), `:468-520` (`exit_registry`), `:529-537` (`signal_group`), `:554-558` (Windows creation flags), `:569-649` (Job Object).
- `crates/claude-agent-rust-sdk/src/cli.rs:1-14`, `:63-108`, `:162-199`.

#### US-111: Signal only the child by default on Unix; tree kill on request
**Description:** As a Rust application developer on Linux or macOS, I want the CLI to behave as a normal child process by default, as it does under the Python and TypeScript SDKs, so that Ctrl+C reaches it and it stays in my program's process group, while a session I drop still ends its CLI and I can still ask for the whole process tree to be ended with the session.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092
**Rows closed:** none alone: TR85, TR86, TR87 and TR89 each have a Windows half, so they close in US-112, whose evidence names the Unix tests of this story. **Kept under R0(e):** a dropped session, transport or runtime ends the CLI process itself (not its descendants), which neither reference does.

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:828-836`: `anyio.open_process` with no new session, no process group and no Windows creation flag.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:984-1001`: close waits, then `terminate()`, then `kill()`, each on the child only.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:68-82`: at interpreter exit, `SIGTERM` to each live child; the comment at `:68-71` says it "mirrors the TypeScript SDK's parent-exit cleanup". It is the only cleanup outside `close()`: a transport the program drops leaves the CLI running until the interpreter exits (the R0(e) failure).
- `tests/test_transport.py:2517` (`test_kill_active_children_terminates_process`).

**TypeScript reference:**
- `sdk.mjs` `try{e.stdin.end()}catch{}else e.kill("SIGTERM")`: at process exit, each live child gets `SIGTERM` (the Windows branch ends its stdin: US-112).
- `sdk.mjs` `s.kill("SIGTERM"),setTimeout((a)=>{if(a.exitCode===null)a.kill("SIGKILL")}`: close signals the child only.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/process/sys.rs:365` (`process_group(0)`), `:381` (`PR_SET_PDEATHSIG`), `:432-450` (`sweep`: group `SIGTERM`, then `SIGKILL` after the grace), `:468-520` (`exit_registry`, the exit hook, keyed by group), `:529-537` (`signal_group`).
- `crates/claude-agent-rust-sdk/src/process/mod.rs:3-13` (the shutdown a dropped handle or a dropped runtime runs: the R0(e) guard).
- The option pattern of `mcp_servers_delivery` (`McpServersDelivery`, `src/types/config.rs:755-772`).
- Tests: `tests/shutdown.rs:89` (`dropping_the_transport_without_closing_still_ends_the_process`), `:156` (`descendants_end_with_the_session`), `:180`, `:224`, `:280` (`the_process_leads_its_own_process_group`), `:377` (`a_program_that_exits_without_closing_gives_its_sessions_sigterm`), `:437` (`a_cli_that_ignores_the_end_of_its_input_ends_when_the_program_exits`), `:492` (`the_process_dies_when_its_parent_dies_abruptly`), `:529` (`dropping_the_runtime_lets_the_process_handle_termination`), `:597`.
- `parity/differences.toml:210-228` (`[behavior.separate-process-group]`, `[behavior.process-tree-ended]`); `parity/tests.toml:114-117`, `:1147`.

**Acceptance Criteria:**
- [x] `ClaudeAgentOptions` has `process_scope` of a new `#[non_exhaustive]` enum `ProcessScope { Child, Tree }`, with `Child` as the default and a builder setter
- [x] On Unix, given default options, when a session is connected, then the CLI's process group is the program's (`ps -o pgid=`) *(`the_cli_stays_in_the_process_group_of_the_program`)*
- [x] On Unix, given default options and a host process that leads its own group, when the test sends `SIGINT` to that group, then the CLI receives it and exits *(`an_interrupt_sent_to_the_program_group_reaches_the_cli`)*
- [x] On Unix, given default options and a process the CLI started in the background, when `close()` returns, then that process is still running (the test ends it) *(`a_process_the_cli_started_outlives_close`)*
- [x] On Unix, given default options and a CLI that ignores `SIGTERM`, when `close()` runs, then the CLI is killed within the escalation steps and no other process is signaled *(`a_cli_deaf_to_sigterm_is_killed_and_nothing_else_is_signaled`)*
- [x] On Unix, given default options, when a host process returns from `main` with a session open, then the CLI gets `SIGTERM`, sent to its process id *(`a_program_that_leaves_with_a_session_open_tells_its_cli_to_end`)*
- [x] On Unix, given default options, when the transport is dropped without `close()`, then the CLI process ends (`tests/shutdown.rs:89` run with the child scope)
- [x] On Unix, given default options, when the runtime is dropped with a session open, then the CLI gets `SIGTERM` sent to its process id and ends (`tests/shutdown.rs:529` run with the child scope)
- [x] On Unix, given default options and a CLI that ignores the end of its input, when a host process leaves through `exit` with a session open, then the CLI ends (`tests/shutdown.rs:437` run with the child scope)
- [x] On Linux, given default options, when the host process that started the session is killed with `SIGKILL`, then the CLI is not signaled by the crate: no parent-death signal is armed (the test ends the CLI) *(`the_cli_outlives_a_parent_killed_abruptly`)*
- [x] On Unix, given `ProcessScope::Tree`, when the tests of `tests/shutdown.rs` that cover the group, the descendants and the parent-death signal run, then they pass as today
- [x] On Unix, given `ProcessScope::Tree`, when a session is connected, then the CLI leads its own process group
- [x] On Unix, given default options and a CLI killed by a signal, when the session reads its output, then the error is still a retryable `Process` error (`tests/shutdown.rs:597`)
- [x] On Windows, given either scope, when the tests of `tests/shutdown.rs` and `tests/transport.rs` run, then they pass as today: the Windows supervision is unchanged until US-112 *(Superseded within the epic: US-112 changed the Windows default, so the Windows tests of the child scope are new, not "as today"; the Tree-scope tests are unchanged. Ran on the Windows job of CI, run 47580110350 on commit 5d55d4f.)*
- [x] The rustdoc of `ProcessScope` describes both scopes and states that both end the CLI process when the session is dropped
- [x] The module docs of `src/process/mod.rs` and of the Unix part of `src/process/sys.rs` name the upstream lines each scope follows
- [x] `[behavior.separate-process-group]` and `[behavior.process-tree-ended]` describe the tree supervision as what `ProcessScope::Tree` gives, and the `parity/tests.toml` entries that name renamed tests are updated *(Departure: US-112 removes both entries, so they were removed here rather than rewritten; the Tree supervision is described in the rustdoc of `ProcessScope::Tree` and the module docs of `src/process`.)*
- [x] `parity/differences.toml` has a `[behavior]` entry that records under R0(e) that a dropped transport or runtime ends the CLI process, names the failure it stops (a CLI left running after its session is gone, as `subprocess_cli.py:68-82` allows until the interpreter exits), and names the test of the seventh criterion *(Departure: the entry `[behavior.dropped-session-ends-cli]` is `rust-more-robust`, not `rust-floor`, because `rust-floor` requires `rows` naming an R0 row and `parity/behaviors.toml` has none for this guard; its `reason` cites clause R0(e).)*
- [x] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` that states the new default on Unix, that a dropped session still ends the CLI, and that `ProcessScope::Tree` restores the previous supervision

#### US-112: Share the console and end stdin at exit by default on Windows
**Description:** As a Rust application developer on Windows, I want the CLI to share my program's console and console process group by default and to see the end of its input when my program exits, as under the TypeScript SDK, while a session I drop still ends its CLI and `ProcessScope::Tree` keeps today's Job Object.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-111
**Rows closed:** TR85 (R3a), TR86 (R2), TR87 (R2), TR89 (R3d), each with the Unix test of US-111 and the Windows test of this story. **Kept under R0(e):** a dropped transport or runtime still ends the CLI process (`kill_on_drop`), which neither reference does.

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:828-836`: no Windows creation flag, so the CLI shares the program's console and console process group (or opens a console under a GUI parent).
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:68-82`: at interpreter exit, `terminate()` on Windows; the comment at `:68-71` says it mirrors the TypeScript SDK, which ends the input instead (R3a: follow TS).

**TypeScript reference:**
- `sdk.mjs` `try{e.stdin.end()}catch{}else e.kill("SIGTERM")`: at process exit on Windows, each live child sees the end of its stdin.
- `sdk.mjs` `stdio:["pipe","pipe","pipe"],signal:s,env:o,windowsHide:!0`: no `detached`; `windowsHide` hides a console window, recorded as the TS difference of TR89 (`claude-agent-sdk-typescript/CHANGELOG.md:989`, `:1859`).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/process/sys.rs:554-558` (`prepare`: `CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP`), `:569-649` (Job Object, `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` at `:629`).
- `crates/claude-agent-rust-sdk/src/process/mod.rs:84` (`kill_on_drop(cfg!(windows))`, which the child scope keeps for the CLI itself).
- Windows closes every handle of a process that exits, the pipe to the CLI's stdin included; the first criterion shows whether that ends the CLI's input or whether an exit hook that closes stdin, registered as `exit_registry` registers its own, is needed.
- Tests: `tests/transport.rs:986` (`the_process_gets_no_console_window_even_when_its_parent_has_one`); `tests/shutdown.rs:89`, `:123` (`a_process_deaf_to_the_end_of_input_ends_at_the_first_escalation_step`), `:156`, `:295` (`dropping_the_runtime_kills_the_process`), `:492`.

**Acceptance Criteria:**
- [x] On Windows, given default options, when a host process leaves through `std::process::exit` with a session open, then the fake CLI records the end of its stdin *(Ran on the Windows job of CI, run 47580110350 on commit 5d55d4f.)*
- [x] On Windows, given default options, when a host process returns from `main` with a session open, then the fake CLI records the end of its stdin *(Departure: the host forgets its runtime and transport before returning, because a dropped runtime kills the CLI (`kill_on_drop`, seventh criterion) and that kill races the end of input.)* *(Ran on the Windows job of CI, run 47580110350 on commit 5d55d4f.)*
- [x] On Windows, given default options, when a session is connected from a process that has a console, then the CLI is attached to that console (the test at `tests/transport.rs:986` inverted) *(Ran on the Windows job of CI, run 47580110350 on commit 5d55d4f.)*
- [x] On Windows, given default options and a process the CLI started in the background, when `close()` returns, then that process is still running (the test ends it) *(Ran on the Windows job of CI, run 47580110350 on commit 5d55d4f.)*
- [x] On Windows, given default options and a CLI that ignores the end of its input, when `close()` runs, then the CLI is terminated within the escalation steps and its background process is not (`tests/shutdown.rs:123` run with the child scope) *(Ran on the Windows job of CI, run 47580110350 on commit 5d55d4f.)*
- [x] On Windows, given default options, when the transport is dropped without `close()`, then the CLI process ends (`tests/shutdown.rs:89` run with the child scope) *(Ran on the Windows job of CI, run 47580110350 on commit 5d55d4f.)*
- [x] On Windows, given default options, when the runtime is dropped with a session open, then the CLI process is terminated (`tests/shutdown.rs:295` run with the child scope) *(Ran on the Windows job of CI, run 47580110350 on commit 5d55d4f.)*
- [x] On Windows, given default options, when the host process that started the session is terminated abruptly, then the crate does not end the CLI, since no kill-on-close Job Object holds it (`tests/shutdown.rs:492` inverted; the test ends the CLI) *(Ran on the Windows job of CI, run 47580110350 on commit 5d55d4f.)*
- [x] Given `ProcessScope::Child` and `Platform::Windows`, when the creation flags are chosen, then they hold neither `CREATE_NEW_PROCESS_GROUP` nor `CREATE_NO_WINDOW` (a unit test that runs on every platform) *(`process::flag_tests::the_child_scope_starts_the_cli_on_windows_with_no_creation_flag`, run on Linux)*
- [x] On Windows, given `ProcessScope::Tree`, when the tests of `tests/shutdown.rs` that cover the descendants and the Job Object, and the test at `tests/transport.rs:986`, run, then they pass as today *(Ran on the Windows job of CI, run 47580110350 on commit 5d55d4f.)*
- [x] The module docs of the Windows part of `src/process/sys.rs` name the upstream lines each scope follows
- [x] `[behavior.separate-process-group]` and `[behavior.process-tree-ended]` are removed, and the `parity/tests.toml` entries that name renamed tests are updated
- [x] The R0(e) `[behavior]` entry of US-111 also names the test of the sixth criterion
- [x] In `parity/behaviors.toml`, rows TR85, TR86, TR87 and TR89 are `aligned` with `evidence` naming, for TR85, the sixth criterion of US-111 and the first here; for TR86, the fourth of US-111 and the fourth here; for TR87, the third of US-111 and the ninth here; for TR89, the third here *(Departure: `evidence` held one test per row, so `xtask` now accepts a list of tests (`xtask/src/parity/behaviors.rs`, `Reader::one_or_more`); TR87 names its Unix test and the unit test of the ninth criterion; TR85, TR86 and TR89 name the one test that runs on every platform or, for TR89, the Windows test.)*
- [x] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for the new default on Windows: shared console, no separate console process group, and the end of input at exit

#### US-113: Skip quoted PATH entries on Windows
**Description:** As a Rust application developer on Windows, I want the `PATH` search to skip the entries the Python SDK skips so that a program ported from Python finds the same `claude.exe`.

**Priority:** P1
**Size:** S
**Dependencies:** Blocked by US-092
**Rows closed:** TR50 (R2, sole reference)

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:280-289`: on Windows, `PATH` is split on `os.pathsep` without removing quotes, and only absolute entries are searched (`:288`), so a quoted entry is skipped. Test `tests/test_transport.py:2754` (`test_finds_native_exe_on_path`).

**TypeScript reference:**
- No counterpart: TS runs the executable it ships or `pathToClaudeCodeExecutable` (`sdk.d.ts:2177`) without a `PATH` search.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/cli.rs:180-199` (`search_path_entries`, which uses `std::env::split_paths`, at `:185`; on Windows that function removes quotes).
- Tests: `crates/claude-agent-rust-sdk/tests/discovery.rs`; the unit tests of `src/cli.rs`.

**Acceptance Criteria:**
- [x] On Windows, given a `PATH` whose only entry holding `claude.exe` is written with quotes (`"C:\Tools\Claude"`), when `find_cli()` runs with no reserved install, then it does not return that file (a `#[cfg(windows)]` test through the public API, run by the Windows job of the CI matrix) *(Ran on the Windows job of CI, run 47580110350 on commit 5d55d4f.)*
- [x] On Windows, given the same directory written without quotes, when `find_cli()` runs, then it returns its `claude.exe` (the same `#[cfg(windows)]` test file) *(Ran on the Windows job of CI, run 47580110350 on commit 5d55d4f.)*
- [x] Given `Platform::Windows` and a `PATH` value holding `;;`, a quoted entry and a relative entry, when the entries are split, then each is kept as written and only absolute entries are searched (a unit test of the split that runs on every platform) *(`cli::tests::windows_path_entries_are_kept_as_written_and_only_absolute_ones_are_searched`; Python's absolute check is the host's `Path::is_absolute`, as before)*
- [x] In `parity/behaviors.toml`, row TR50 is `aligned` with `evidence` naming the test of the first criterion
- [x] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for the quoted `PATH` entries

#### US-114: Install the pinned CLI on request
**Description:** As a Rust application developer, I want one call that installs the CLI release the crate is tested against, checked against the digest its manifest gives, where the crate looks first, so that my program runs the pinned CLI as a Python program runs the one its wheel bundles.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092
**Rows closed:** TR48 (R2; the shipping mechanism is out of score under R4)

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:272-277` and `:330-343`: the CLI bundled in the wheel is used first; `PATH` and the known locations come after.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:52-54`: `claude.version` beside the bundled binary records its version.
- `scripts/download_cli.py:352-370`: the bundling step that copies the binary, makes it executable and writes `claude.version`.

**TypeScript reference:**
- `sdk.d.ts:2177`: `pathToClaudeCodeExecutable` "Uses the built-in executable if not specified".
- `sdk.mjs` `not found. Reinstall @anthropic-ai/claude-agent-sdk without --omit=optional`: the shipped binary is the only default.
- `sdk.mjs` `header?.glibcVersionRuntime===void 0`: musl detection picks the `-musl` package on Linux, at run time, because Node is one binary on every Linux.
- `claude-agent-sdk-typescript/CHANGELOG.md:1341`, `:1054`.

**Other upstream evidence (the download protocol, not a rule input):**
- `.github/scripts/install-cli.sh:24-70` (this repository): `<base>/<version>/manifest.json`, `platforms[<platform>].checksum` (SHA-256), `<base>/<version>/<platform>/claude`, with `-musl` platforms on Linux.
- `cli 2.1.335` `function YFo(e){return e.startsWith("win32")?"claude.exe":"claude"}`: the binary is `claude.exe` on `win32-*` platforms.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/cli.rs:20-23` (directory and binary names), `:63-84` (`managed_install_dir`), `:91-108` (`find_cli` rustdoc), `:162-178` (`CliLocator::find`: reserved directory, then `PATH`, then known locations).
- `crates/claude-agent-rust-sdk/src/lib.rs:30-75` (the feature list), `:127-134`; `crates/claude-agent-rust-sdk/Cargo.toml` `[features]`; `README.md:25-36`.
- `parity/differences.toml:560-568` (`[behavior.no-bundled-cli]`); `tasks/parity-audit-2-decisions.md:45-74` (the design proposed for this installer).
- **Choice:** feature `install-cli`, the name of the script that already installs a pinned CLI in CI and of the earlier decision record; function `cli::install_cli()`, async, returning `Result<PathBuf>`, with no version argument, because the binary it installs is always `CLI_VERSION`, the one the crate is tested against (a program that wants another release sets `cli_path`); `cli::CliInstaller` for the download base and the target directory. The binary goes in `<reserved>/<CLI_VERSION>/`, so programs built on different crate versions do not replace each other's CLI.
- **HTTPS client:** `reqwest` with its default features off and `rustls` on the `ring` crypto provider, compiled only with the feature, so one crypto stack serves this story and the signature check of US-115. It trusts the system's root certificates, so a corporate certificate authority works, and nothing links OpenSSL. The implementer pins the versions and the feature names after checking each crate's docs.
- **musl:** chosen at compile time with `cfg!(target_env = "musl")`. A binary built for a gnu target links glibc, so its host has glibc; TS detects at run time only because Node is one binary everywhere.
- **Notes for the implementer:** the CLI binary is 420,069,944 bytes for 2.1.335 on Linux x86-64, and crates.io refuses crates over 10 MB. The CI matrix (`.github/workflows/ci.yml:29`) runs Linux gnu, macOS and Windows, with no musl job, so the musl branch is shown by a unit test only.

**Acceptance Criteria:**
- [x] The crate has a feature `install-cli`, off by default, and without it the crate's dependencies are unchanged *(`cargo tree -e normal` and the features of `tokio` compared before and after with every other feature on: identical)*
- [x] `deny.toml` bans `openssl-sys`, so a dependency that would link OpenSSL fails the dependency check *(also: license exceptions in `deny.toml` for the TLS stack only: ISC (`ring`, `untrusted`, `rustls-webpki`), BSD-3-Clause (`subtle`), CDLA-Permissive-2.0 (`webpki-root-certs`, wasm32 only))*
- [x] `cli::CliInstaller` is `#[non_exhaustive]`, built with `new()`, with setters `download_base` and `install_dir` and an async `install()`; `cli::install_cli()` runs it with the defaults
- [x] Given a test server on loopback (plain HTTP) serving a manifest and a binary for this platform, when `install()` runs, then the binary is at `<install_dir>/<CLI_VERSION>/claude` (`claude.exe` on Windows) and the returned path names it
- [x] Given that install, when the directory is read, then `claude.version` beside the binary holds `CLI_VERSION`
- [x] On Unix, given that install, when the file mode is read, then it is executable (`0o755`)
- [x] Given a CLI at `<reserved>/<CLI_VERSION>/claude`, another at `<reserved>/claude` and another on `PATH`, when discovery runs, then it returns the first
- [x] Given only `<reserved>/<other version>/claude` and a CLI on `PATH`, when discovery runs, then it returns the one on `PATH`
- [x] Given a binary whose SHA-256 differs from the manifest, when `install()` runs, then it fails with an `Error` of a new kind `ErrorKind::CliInstall` whose message holds both digests, and nothing is left at the target or in a temporary file
- [x] Given a manifest with no entry for this platform, when `install()` runs, then it fails with `ErrorKind::CliInstall` naming the platform
- [x] Given a download base with `http://` on a host other than loopback, when `install()` runs, then it fails with `ErrorKind::Config` before any request
- [x] Given a server that closes the connection in the middle of the binary, when `install()` runs, then it fails and the target holds no partial file
- [x] Given an install already in place whose `claude.version` holds `CLI_VERSION` and whose digest matches the manifest, when `install()` runs, then it returns the path without downloading the binary again
- [x] Given two `install()` calls running at once, when both finish, then both return the same path and the binary is complete
- [x] Given the operating system, architecture and C library as arguments, with `linux`, `x86_64` or `aarch64` and `musl`, when the platform is chosen, then it is `linux-x64-musl` or `linux-arm64-musl`, and with `gnu` it is `linux-x64` or `linux-arm64` (a unit test of the choice that runs on every platform)
- [x] On each platform of the CI matrix, given the loopback test server, when `install()` runs through the public API, then the binary it requests is under the platform of the build target: `linux-x64` on the Linux job, `darwin-arm64` or `darwin-x64` on the macOS job, `win32-x64` on the Windows job (a `cfg`-gated test) *(the Linux branch ran locally, the macOS and Windows branches on CI run 47580110350)*
- [x] Given no CLI anywhere and the feature on, when `connect` runs, then it fails with `ErrorKind::CliNotFound` and no request is made, and the message names `cli::install_cli()` *(`discovery.rs::with_the_installer_the_not_found_error_names_it_and_connect_installs_nothing`: the reserved directory stays absent, since `connect` never calls the installer)*
- [x] The crate docs list the feature as ``//! - `install-cli`:`` in `src/lib.rs`, and `README.md` and the `find_cli` rustdoc describe the install and the lookup order
- [x] The rustdoc of `CliInstaller` says the download trusts the system's root certificates
- [x] `[behavior.no-bundled-cli]` describes the opt-in install and the versioned directory searched first
- [x] In `parity/behaviors.toml`, row TR48 is `aligned` with `evidence` naming the test of the seventh criterion
- [x] `CHANGELOG.md` has a `### Added` entry under `## Unreleased` for the feature, the function and the lookup order

#### US-115: Verify the signed release manifest
**Description:** As a Rust application developer, I want the installer to check the manifest's signature as the CLI's own updater does so that a tampered mirror or download host cannot pass a binary whose digest it also rewrote.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-114
**Rows closed:** none of its own: it hardens the download of TR48, as the pinned CLI's updater checks its own.

**Python reference:**
- **No Python counterpart:** `scripts/download_cli.py:345-370` bundles a CLI already installed on the build machine and checks no signature.

**TypeScript reference:**
- **No TypeScript counterpart:** the CLI comes from the npm registry as a per-platform package (`claude-agent-sdk-typescript/CHANGELOG.md:1341`), checked by npm's integrity field.

**Other upstream evidence (the signature scheme):**
- `cli 2.1.335` `if(h!=="allow-unsigned-legacy")throw new fU(n,"sidecar_missing")`: the updater requires `<base>/<version>/manifest.json.raw-sig.json` (fields `signature`, base64, and `publicKeySha256`).
- `cli 2.1.335` `aGl=Buffer.from("claude-code-manifest-v1\x00")` and `cli 2.1.335` `k=Ln("sha512",Buffer.concat([aGl,e]),R,Buffer.from(y,"base64"))`: the signature covers that prefix followed by the manifest bytes, with SHA-512 and the 4096-bit RSA public key the binary embeds (PKCS#1 v1.5, Node's default for an RSA key).

**Rust starting point:**
- The installer of US-114 (`cli::CliInstaller::install`), between the manifest download and the binary download.
- **Notes for the implementer:** embed the public key of the pinned CLI's updater, copied from the CLI 2.1.335 binary, with a test that its SHA-256 matches the `publicKeySha256` the real sidecar of `CLI_VERSION` names (recorded once in a fixture, offline). `ring` verifies RSA PKCS#1 SHA-512 and comes with `rustls`; it can also sign with a test key read from a PKCS#8 fixture, so the tests need no key generation. The tests set their own public key through a setter that exists only with the `testing` feature.

**Acceptance Criteria:**
- [x] Given a test server serving a manifest, a sidecar signed with the test key, and a binary, when `install()` runs with that test key, then it installs the binary
- [x] Given a manifest changed by one byte after signing, when `install()` runs, then it fails with `ErrorKind::CliInstall` and the binary is never requested
- [x] Given a missing sidecar (HTTP 404), when `install()` runs, then it fails with `ErrorKind::CliInstall`, as the CLI's updater does outside its legacy policy
- [x] Given a sidecar whose `publicKeySha256` is not the embedded key's, when `install()` runs, then it fails with `ErrorKind::CliInstall` whose message names both values
- [x] Given a sidecar that is not JSON, or whose `signature` is not base64, when `install()` runs, then it fails with `ErrorKind::CliInstall`
- [x] Without the `testing` feature, no public item lets a program replace the embedded key
- [x] The SHA-256 of the embedded key equals the `publicKeySha256` recorded in the fixture taken from the real sidecar of `CLI_VERSION` *(fixture `src/cli/fixtures/release-2.1.335-manifest.json.raw-sig.json`; the real manifest of 2.1.335 also verifies offline against the embedded key)*
- [x] The rustdoc of `cli::install_cli()` and `CliInstaller` says the manifest's signature is checked before the binary is downloaded
- [x] The `CHANGELOG.md` entry written for US-114 says the manifest's signature is checked

---

### EP-026: The initialize request

The initialize request carries what the references put in it, and nothing they keep out. MCP server configurations follow the TypeScript SDK 0.3.335 rules in every branch (the `--sdk-url` fallback, the boolean check of `mcp_servers_applied`, the `type` key of a stdio server), a custom transport receives no server unless the application asks for it, as with Python, and the limit of initialize delivery is documented. The system prompt and its append text travel in the initialize request, as the TypeScript SDK sends them, so a long prompt no longer breaks the command line.

The custom transport is the one branch TypeScript lacks (its `spawnClaudeCodeProcess` still receives the arguments the SDK built), so Python, the sole reference there, decides it under rule R2 (sole reference). The stderr hint for a CLI that exits on `--await-initialize` (TR76, CT20) is not part of this epic: US-108 adds it on top of the stderr pipe of US-106.

**Definition of Done:**
- By default, a CLI the SDK starts receives the stdio, SSE and HTTP servers of a map in the initialize request, with `--await-initialize` and nothing on `--mcp-config`, and no deprecation warning is emitted, as with TypeScript 0.3.335.
- When `extra_args` holds the key `sdk-url` or a key that starts with `sdk-url=`, the servers go on `--mcp-config` and `--await-initialize` is absent, whatever the delivery.
- An initialize answer whose `mcp_servers_applied` is present but not a boolean is refused like one without the key.
- A custom transport whose delivery is unset receives no server, and its session runs.
- A 200,000-character system prompt runs a session against the fake CLI on Linux, macOS and Windows, where the spawn fails today on Linux and Windows.
- The rustdoc of `McpServersDelivery` states that Claude Code does not hand initialize-delivered servers on to the Claude Code processes it starts, such as a background session.
- In `parity/behaviors.toml`, rows CT7, CT14, CT15, CT18, CT19, CT21, CT22, CT23, TR3, TR27 and TS16 are `aligned`.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`):
- **Folders:** `src/claude_agent_sdk/_internal/transport/` (`subprocess_cli.py`), `src/claude_agent_sdk/_internal/` (`query.py`, `client.py`).
- `src/claude_agent_sdk/_internal/query.py:374-391`: the initialize request carries no MCP server and no system prompt; both go on the command line (`_internal/transport/subprocess_cli.py:525-538`, `:616-641`).

**TypeScript reference** (`@anthropic-ai/claude-agent-sdk@0.3.335`, `/home/arthur/.cache/claude-sdk-rust-audit/upstream/ts-335/package/`):
- `sdk.d.ts:2136-2155`: the `mcpServersDelivery` documentation (default `'initialize'`, the limit on the Claude Code processes it starts at `:2145-2146`, the `--sdk-url` fallback at `:2150-2151`).
- `sdk.d.ts:5107-5109`: the initialize request type holds `jsonSchema`, `systemPrompt?: string[]` and `appendSystemPrompt`.
- `claude-agent-sdk-typescript/CHANGELOG.md:27`: 0.3.333 made `'initialize'` the default.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/control/initialize.rs:176-208` (the initialize request), `src/transport/command.rs:51-61` and `:130-152` (system prompt and MCP servers on the command line), `src/types/config.rs:738-807` (`McpServersDelivery` and the split).
- Tests: `crates/claude-agent-rust-sdk/tests/mcp_delivery.rs`, `tests/offline_cli.rs` (run by the CI `offline-cli` job).

#### US-116: Complete the initialize delivery of MCP servers
**Description:** As a Rust application developer, I want my MCP servers delivered exactly as the TypeScript SDK 0.3.335 delivers them, and not at all to a custom transport unless I ask, so that a session never runs without its servers, never fails on a CLI that cannot read them, and the trade-off of the default is written down.

**Priority:** P1
**Size:** L
**Dependencies:** Blocked by US-092, US-104
**Dependency notes:** Blocked by US-092, US-104 (it writes the `--mcp-config` text with Python's `json.dumps` separators; this story decides whether a stdio server's `type` key is in that text: only when the application wrote it, as the 13th and 15th criteria state, so US-104's server built without `type` holds none)
**Rows closed:** CT18, CT19 and TS16 under R3c (TR27 chain); CT21 under R2 (sole reference); CT23 under R2. TR27 and CT14 (R3c), CT15 and CT22 (R3c, TR27 chain) are already aligned and stay so.

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:616-641`: every server dictionary goes to `--mcp-config` as the caller wrote it, so `"type": "stdio"` is written only when the caller wrote it (CT23).
- `src/claude_agent_sdk/_internal/client.py:88-98`: a custom transport is used as given and never sees the options, so no server reaches it (CT21, rule R2 (sole reference)).
- `src/claude_agent_sdk/_internal/query.py:374-391`: the initialize request carries no `mcpServers`.

**TypeScript reference:**
- TS 0.3.335 `sdk.mjs`, the `--sdk-url` fallback: `Se?.["sdk-url"]!==void 0`, `Object.keys(Se??{}).some((ft)=>ft.startsWith("sdk-url="))`, and the switch `GL=pt==="initialize"&&Object.keys(Gm).length>0&&!Tb` (CT19, TS16).
- TS 0.3.335 `sdk.mjs`, the boolean check: `if(typeof i!=="boolean")`, followed by the too-old error (CT18).
- TS 0.3.335 `sdk.mjs`, the default: `mcpServersDelivery:pt="initialize"`; `sdk.d.ts:2138-2140` gives the reason (server `env` and `headers` stay off the command line, where other users of the machine could read them), which is rule R3(c) (TR27, CT14).
- `sdk.d.ts:2145-2146`: Claude Code does not pass initialize-delivered servers on to the Claude Code processes it starts (CT22).
- `claude-agent-sdk-typescript/CHANGELOG.md:27`: the 0.3.333 default change, with no deprecation warning left in 0.3.335 (CT15).
- No TypeScript counterpart for a custom transport: `spawnClaudeCodeProcess` still receives the arguments the SDK built, so Python decides CT21 under R2 (sole reference).

**CLI evidence:** `cli 2.1.335` `one difference is that a Claude Code process this one starts is not handed them` (the limit on the Claude Code processes it starts, in the schema text of the initialize `mcpServers`).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/types/config.rs`: `:1-8` and `:438-441` (the stdio `type` key docs), `:680-688` (stdio serialization), `:738-776` (`McpServersDelivery`), `:790-807` (`split`, which reads no `extra_args`).
- `src/control/initialize.rs:49-55` and `:200-206` (servers of the initialize request); `src/control/mod.rs:71-78` (module docs that claim "The TypeScript SDK draws the same lines"), `:907-931` (`check_mcp_servers_applied`, where `Some(_) => Ok(())` accepts `"yes"`).
- `src/transport/command.rs:15-22`, `:130-152`, `:193-202` (`extra_args`); `src/types/options.rs:41` (the `mcp_servers_delivery` field).
- `src/query.rs:65-78` and `src/client.rs:170-189` (the custom transport entry points).
- `parity/differences.toml:57-83` (`[wire.stdio-server-type-key]`, `[wire.mcp-servers-over-initialize-*]`; the reason at `:69`); `crates/parity-driver/src/options.rs:186-190`.
- `tests/mcp_delivery.rs:297` (the too-old refusal), `:192` (initialize request contents).

**Acceptance Criteria:**
- [x] Given a map with one stdio server and `extra_args` holding the key `sdk-url`, when the command line is built, then the server is in the value of `--mcp-config` and `--await-initialize` is absent (`tests/mcp_delivery.rs`)
- [x] Given the same options, when the session opens, then the initialize request carries no `mcpServers` key
- [x] Given an `extra_args` key that starts with `sdk-url=`, when the command line is built, then the server is in `--mcp-config` and `--await-initialize` is absent
- [x] Given `mcp_servers_delivery` set to `McpServersDelivery::Initialize` and `sdk-url` in `extra_args`, when the command line is built, then the server is still in `--mcp-config`, as TS lets `--sdk-url` win
- [x] Given `sdk-url` in `extra_args` and an initialize answer without `mcp_servers_applied`, when `connect` runs, then the session proceeds
- [x] Given servers sent by initialize and an answer whose `mcp_servers_applied` is `"yes"`, when `connect` runs, then it fails with `ErrorKind::Unsupported` and the too-old message that names 2.1.326 and `McpServersDelivery::Argv`
- [x] Given that refusal, then no user message is written to the CLI's stdin
- [x] `ClaudeAgentOptions::mcp_servers_delivery` is an `Option<McpServersDelivery>`, `None` by default and read as `Initialize` for a CLI the SDK starts; the builder setter still takes a `McpServersDelivery`
- [x] Given `query_with_transport` with a map holding one stdio server and the delivery left unset, when the session opens, then the initialize request carries no `mcpServers` key
- [x] Given the same, and an initialize answer without `mcp_servers_applied`, when the query runs, then it yields the result message and no `Unsupported` error
- [x] Given `ClaudeSdkClient::with_transport` with the same map and the delivery left unset, when `connect` runs, then the initialize request carries no `mcpServers` key
- [x] Given a custom transport and the delivery set to `McpServersDelivery::Initialize`, when the session opens, then the initialize request carries the stdio server and an answer without `mcp_servers_applied` is refused as above
- [x] Given a stdio server read from `{"type":"stdio","command":"node"}` and `McpServersDelivery::Argv`, when the command line is built, then the server's object in the `--mcp-config` value starts with `"type": "stdio"`, written with the `json.dumps` separators of US-104
- [x] Given the same server and the default delivery, when the session opens, then its entry in the initialize request starts with `"type":"stdio"`
- [x] Given `McpStdioServerConfig::new("node")` with no `type` in `extra`, when the server is written, then it holds no `type` key, as Python writes a dictionary the caller wrote without one
- [x] The rustdoc of `McpServersDelivery` states that Claude Code does not hand the servers of the initialize request on to the Claude Code processes it starts, such as a background session, and names `Argv` for that case
- [x] The rustdoc of `McpServersDelivery` gives the reason for the `Initialize` default: the servers' `env` and `headers` stay off the command line, which other users of the machine can read (rule R3(c), `sdk.d.ts:2138-2140`)
- [x] The rustdoc of `McpServersDelivery` lists the two exceptions to the initialize delivery: an `sdk-url` key in `extra_args`, which sends the servers on `--mcp-config` whatever the delivery, and a custom transport with the delivery unset, which receives none (a `SubprocessTransport` the application builds is one, and then writes them on `--mcp-config`, changelog 1.11)
- [x] The module docs at `control/mod.rs:71-78` no longer say "The TypeScript SDK draws the same lines"
- [x] The module docs at `control/mod.rs:71-78` list the same two exceptions
- [x] The section "MCP server configurations" of the crate docs (`src/lib.rs:16-28`) lists the same two exceptions
- [x] The paragraph of `docs/migration.md:68-77` on MCP servers given as a map lists the same two exceptions
- [x] `parity/differences.toml` no longer holds `[wire.stdio-server-type-key]`
- [x] The `rust` value of `[wire.mcp-servers-over-initialize-request]` shows `"type":"stdio"` on the `local` server
- [x] The reasons of the three `[wire.mcp-servers-over-initialize-*]` entries cite rule R3(c) and `sdk.d.ts:2138-2140`
- [x] `parity/differences.toml` has a `[behavior]` entry for the servers not handed on to the Claude Code processes the CLI starts: Python hands them on (they are on the command line), the Rust default does not; it cites the CLI 2.1.335 text and rule R3(c), and its `test` names a test that shows the servers off the command line
- [x] Given a case that sets no delivery, the Rust parity driver still uses `McpServersDelivery::Argv`, so the existing cases match Python
- [x] `CHANGELOG.md` has a `### Breaking changes` entry under `## Unreleased` saying that `ClaudeAgentOptions::mcp_servers_delivery` is now `Option<McpServersDelivery>`, with the old and the new code that reads it
- [x] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` saying that a custom transport receives no MCP server unless the delivery is set
- [x] `CHANGELOG.md` has a `### Fixed` entry under `## Unreleased` for the `sdk-url` fallback, the boolean check of `mcp_servers_applied` and the stdio `type` key
- [x] In `parity/behaviors.toml`, rows CT19, TS16, CT18, CT21 and CT23 are `aligned` with `evidence` naming the tests of the first, third, sixth, ninth and thirteenth criteria, and rows TR27, CT14, CT15 and CT22 stay `aligned`

#### US-117: Send the system prompt in the initialize request
**Description:** As a Rust application developer, I want my system prompt and its append text sent in the initialize request, as the TypeScript SDK sends them, so that a long prompt does not exceed the command-line limits of Linux and Windows and the prompt stays off the process list.

**Priority:** P1
**Size:** L
**Dependencies:** Blocked by US-092, US-102
**Dependency notes:** Blocked by US-092, US-102 (it binds option values with the equals form and gives `--system-prompt-file` the form of `--settings`, the equals form when the path starts with `-`; this story then takes `--system-prompt` and `--append-system-prompt` off the command line)
**Rows closed:** TR3 under R3b; CT7 under R3b + R3d (the prompt moves under R3b; `--json-schema` stays on the command line under R3d).

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:525-538`: `--system-prompt ""` when unset, `--system-prompt <text>` for a string or a custom prompt, `--system-prompt-file <path>`, `--append-system-prompt <append>` for a preset.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:738`: `--json-schema` on the command line (kept, CT7).
- `src/claude_agent_sdk/_internal/query.py:374-391`: the initialize request carries `systemPromptSnapshot` and `excludeDynamicSections`, never the prompt text.

**TypeScript reference:**
- TS 0.3.335 `sdk.mjs`: `if(i===void 0)m="";else if(typeof i==="string")m=i` (an unset prompt is `""`; a custom prompt gives its `prompt`, a preset gives `append`).
- TS 0.3.335 `sdk.mjs`: `systemPrompt:typeof this.initConfig?.systemPrompt==="string"` (a string is sent as a one-item list, with `appendSystemPrompt` next to it); the bundle never writes `--system-prompt` or `--append-system-prompt` (no match in `sdk.mjs`).
- `sdk.d.ts:5107-5109`: `jsonSchema`, `systemPrompt?: string[]` and `appendSystemPrompt` in the initialize request; `sdk.d.ts:2642-2652`: the option shapes (no file form, so `SystemPrompt::File` keeps Python's flag, rule R3(d)).
- TS 0.3.335 `sdk.mjs`: `Z.push(it("--json-schema",ie(S)))`: TS also puts the schema on the command line; its copy in the initialize request is a TS difference the ledger records (CT7, rule R3(d)).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/command.rs:51-61` (system prompt flags), `:232-237` (`--json-schema`), `:1-24` (module docs).
- `src/control/initialize.rs:176-208` (the initialize request; `:183-193` already read the preset and custom fields).
- `src/transport/subprocess.rs:36` and `:695-705` (the warning model for a CLI too old for verbatim prompts); `src/lib.rs:356` (`MINIMUM_CLI_VERSION` is 2.0.0).
- Parity cases `parity/cases/system-prompt-custom.json`, `system-prompt-preset.json`, `system-prompt-file.json`; every other case sends `--system-prompt ""` today.

**Acceptance Criteria:**
- [x] Given `SystemPrompt::Text("be brief")`, when the session opens, then the command line holds no `--system-prompt` and the initialize request holds `"systemPrompt":["be brief"]` (for a CLI the session starts; a `SubprocessTransport` the application builds keeps Python's flags and another custom transport receives no prompt, changelog 1.11)
- [x] Given no system prompt, when the session opens, then the command line holds no `--system-prompt` and the initialize request holds `"systemPrompt":[""]`
- [x] Given `SystemPrompt::Custom` with the prompt `p` and `snapshot` set, when the session opens, then the initialize request holds `"systemPrompt":["p"]` and `systemPromptSnapshot`
- [x] Given a preset with the append text `a`, when the session opens, then the command line holds no `--append-system-prompt` and the initialize request holds `"appendSystemPrompt":"a"` and no `systemPrompt` key
- [x] Given a preset without append text, when the session opens, then the initialize request holds neither `systemPrompt` nor `appendSystemPrompt`
- [x] Given `SystemPrompt::File`, when the session opens, then the command line still holds `--system-prompt-file` with its path, in the form US-102 gives it, and the initialize request holds neither key
- [x] Given an `output_format` with a JSON schema, when the session opens, then `--json-schema` stays on the command line and the initialize request holds no `jsonSchema` key
- [x] Given a 200,000-character text prompt, when `query()` runs against the fake CLI, then it yields the result message, on Linux, macOS and Windows (today the spawn fails on Linux, one argument over 128 KiB, and on Windows, a command line over 32,767 characters) (`tests/system_prompt.rs::a_prompt_too_long_for_the_command_line_runs_a_session_and_arrives_whole`, on the Linux, macOS and Windows `Quality gates` jobs of CI run 47648731466, commit 885c7a8)
- [x] Given the same prompt, then the initialize request carries it whole
- [x] `docs/validation/system-prompt-over-initialize.md` records, with the date and the commands, the first Claude Code version that reads `systemPrompt` and `appendSystemPrompt` from the initialize request, found offline from released CLI builds without an API call (2.1.110 for the list form the crate sends; 2.1.63 declares a string form, changelog 1.11)
- [x] Given that version is newer than `MINIMUM_CLI_VERSION`, a system prompt or append text, and an init message whose `claude_code_version` is older, when the init message arrives, then one warning names both versions, as `transport/subprocess.rs:695-705` does for verbatim prompts (when every supported CLI reads them, the record says so and no warning is added) (an unset prompt, sent as `[""]`, warns too, changelog 1.12)
- [x] A new ignored test in `tests/offline_cli.rs` starts the pinned CLI with a 200,000-character system prompt and reads the initialize answer
- [x] `parity/differences.toml` has `[wire]` entries, with `case = "*"` where every case differs, for `arg --system-prompt`, `arg --append-system-prompt`, `/request/systemPrompt` and `/request/appendSystemPrompt` of the initialize frame, whose reasons cite rule R3(b) (the command-line limits) and TS `systemPrompt:typeof this.initConfig?.systemPrompt==="string"`
- [x] The module docs of `transport/command.rs` list the move among the differences from Python
- [x] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` that says where the system prompt now travels and names the version of the validation record
- [x] In `parity/behaviors.toml`, row TR3 is `aligned` with `evidence` naming the test of the first criterion, and row CT7 with `evidence` naming the tests of the first and seventh criteria

---

### EP-027: Control session lifecycle

A session opens, routes its control traffic, ends, and recovers as the references do. The first prompt and the control calls no longer wait for the initialize answer unless the TypeScript SDK would hold them, or the request registers hooks or a permission callback (rule R0(d)); the last error result survives the frames TypeScript 0.3.335 ignores; control answers, malformed control frames and unread messages are handled as the references handle them; a store conflict, a bad timeout variable and a malformed mirror frame end as in Python; a hook output keeps the key order the application wrote. The guards Rust keeps against a CLI left running or a wait for an answer that can no longer come (rule R0(e)), and the blank deny message (rule R0(c)), stay as they are: US-093 records them, and no story here changes them.

**Definition of Done:**
- Each behavior change of this epic is shown by a test under the fake CLI or the mock transport, named in the `evidence` of its row.
- `parity/differences.toml` gains a `[behavior]` entry for the R0(d) hold (row CT10) and one for each Python difference that rule R3(a) selects; `malformed-stream-close-timeout`, `hook-output-key-order` and `hook-output-key-order-control` are removed; `control-routed-past-unread-messages`, `malformed-control-frames` and `malformed-mirror-frames` are narrowed.
- In `parity/behaviors.toml`, rows CT10, CT29, CT38, CT39, CT47, CT58, CT61, CT63, CT79, CT91, CT93, TY30 and TY32 are `aligned`.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`):
- **Folders:** `src/claude_agent_sdk/_internal/` (`query.py`, `client.py`) and `src/claude_agent_sdk/` (`client.py`, `types.py`).
- `src/claude_agent_sdk/_internal/query.py:538-546`: the error-result reset, whose comment at `:543-545` says it mirrors the TypeScript SDK.

**TypeScript reference** (`@anthropic-ai/claude-agent-sdk@0.3.335`, `/home/arthur/.cache/claude-sdk-rust-audit/upstream/ts-335/package/`):
- `sdk.mjs`: `writePrompt(e){if(this.promptHold!==void 0)` (the prompt hold), `async handleControlRequest(e){if(this.cleanupPerformed)` (answers to the CLI's control requests).
- No TypeScript counterpart for row CT91: `CLAUDE_CODE_STREAM_CLOSE_TIMEOUT` occurs 0 times in `sdk.mjs`, so Python decides it under R2 (sole reference).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/client.rs:226-262` (`open`), `src/query.rs:111-123` (`start`), `src/control/mod.rs:560-716` (the reader and `route`), `:809-896` (`prepare`, `open`, `initialize`), `:972-1015` (`send_control_request`), `src/control/handlers.rs` (control requests from the CLI).
- Tests: `crates/claude-agent-rust-sdk/tests/client.rs`, `tests/control_protocol.rs`.

#### US-118: Order the initialize handshake as the references do
**Description:** As a Rust application developer, I want the first prompt, my control calls and my message stream to work while the initialize handshake runs, as in the TypeScript SDK and Python, unless my hooks or permission callback are not registered yet, so that a session starts as fast as theirs, a call made early is not refused, and no tool runs unguarded.

**Priority:** P1
**Size:** L
**Dependencies:** Blocked by US-092
**Rows closed:** CT10 under R0(d) (the prompt is held when hooks or a permission callback are registered; otherwise TypeScript, under R3a); CT38 and CT39 under R2.

**Python reference:**
- `src/claude_agent_sdk/_internal/client.py:175-198`: `initialize()` is awaited, then the prompt is written; the comments at `:177` and `:181-183` say this matches the TypeScript SDK, so rule R3(a) sends CT10 to TypeScript, except where R0(d) holds the prompt.
- `src/claude_agent_sdk/client.py:207` (`self._query` is set before the handshake), `:243-244` (`start()`, then `initialize()`), `:261-270` (`receive_messages` reads once `_query` is set), `:308-312` (`interrupt` needs only `_query`): a control call and a read during the handshake work (CT38, CT39).

**TypeScript reference:**
- TS 0.3.335 `sdk.mjs`: `afterInitialize(e){if(this.initializeHasBeenWritten)` (prompt and control calls go right after the initialize frame) and `writePrompt(e){if(this.promptHold!==void 0)` (the hold).
- TS 0.3.335 `sdk.mjs`: `this.hasHookSetToBlock()||this.sendsLaunchFields()` and `sendsLaunchFields(){return` (the hold applies with a hook set to block, or managed settings, settings, `disallowedTools` or MCP servers in the request; not for other hooks or a permission callback, the TS difference that R0(d) records).
- TS 0.3.335 `sdk.mjs`: `Let=new Set(["interrupt","cancel_async_message","update_queued_message"])` (control calls that wait behind the hold).
- TS 0.3.335 `sdk.mjs`: `[Symbol.asyncIterator](){return this.sdkMessages}` (messages readable at once).
- TS 0.3.335 `sdk.mjs`: `this.initialization=this.initialize({first:!0}),this.initialization.catch(()=>{})` (an unheld prompt runs even when initialize fails: the failure R0(d) stops).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/query.rs:111-123` and `src/client.rs:241-252` (the prompt waits for `session.open()`, which waits for the answer).
- `src/client.rs:280-282` and `:392-397` (`NotConnected` during the handshake), `:363-390` (`receive_messages` reads the connection slot, empty until `open` ends), `:595-619` (`disconnect` closes the connecting session).
- `src/control/mod.rs:849-896` (`open` and `initialize`), `src/control/initialize.rs:41-90` (`can_use_tool`, `hook_callbacks`, `blocks_on_failure`, `initialize_mcp_servers`).
- `tests/client.rs:504` (`disconnect_during_a_connect_closes_the_session_being_opened_at_once`) and `parity/differences.toml` `[behavior.disconnect-during-connect]`: the CT77 guard, kept under rule R0(e) and recorded by US-093.

**Acceptance Criteria:**
- [x] Given `query()` with a text prompt, no hook, no permission callback and no MCP server in the initialize request, when the fake CLI answers initialize only after it reads the user frame, then the query yields the result (the prompt is written right after the initialize request)
- [x] Given the same options and `ClaudeSdkClient::connect_with_prompt`, when the fake CLI answers initialize only after it reads the user frame, then `connect_with_prompt` returns `Ok`
- [x] Given a stdio server sent in the initialize request, when the session opens, then the user frame is written only after the initialize answer
- [x] Given a hook matcher whose `on_failure` blocks, when the session opens, then the user frame is written only after the initialize answer
- [x] Given a hook matcher without `on_failure`, when the session opens, then the user frame is written only after the initialize answer (rule R0(d))
- [x] Given a `can_use_tool` callback, when the session opens, then the user frame is written only after the initialize answer (rule R0(d))
- [x] Given a `can_use_tool` callback and an error answer to initialize, when `query()` runs, then no user frame is written and the stream yields the `ErrorKind::Control` error with the CLI's text
- [x] Given a held prompt and an initialize answer that lacks `hook_on_failure_supported` while a hook is set to block, when the session opens, then no user frame is written
- [x] Given an unheld prompt and an error answer to initialize, when `query()` runs, then the stream yields the `ErrorKind::Control` error with the CLI's text, no message after it, and the CLI is closed
- [x] Given a `ClaudeSdkClient` whose `connect` waits for the initialize answer and no held prompt, when `interrupt()` is called meanwhile, then it does not fail with `NotConnected`, and its frame is written after the initialize request
- [x] Given that call and a CLI that answers both requests, then `interrupt()` returns `Ok`
- [x] Given a held prompt, when `interrupt()` is called during the handshake, then its frame is written only after the initialize answer, as TS's `Let` set waits behind the hold
- [x] Given `receive_messages()` first polled while `connect` waits for the initialize answer, when the CLI writes a message before it answers, then the stream yields that message instead of `NotConnected`
- [x] Given `receive_messages()` polled during a `connect` that then fails, then the stream ends
- [x] `parity/differences.toml` has a `[behavior]` entry for the prompt written before the initialize answer (Python waits; rule R3(a)), whose `test` is the test of the first criterion
- [x] `parity/differences.toml` has a `[behavior]` entry for the R0(d) hold, whose reason names the failure it stops (a turn whose tool calls run before the hooks and the permission callback are registered, or after initialize failed) and states that TypeScript 0.3.335 writes the prompt at once in that case, with `test` naming the test of the sixth criterion
- [x] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` saying that the first prompt and the control calls no longer wait for the initialize answer, except when the request registers hooks, blocking or not, or a permission callback, or sends MCP servers in the initialize request, and that `receive_messages()` and `interrupt()` work while `connect` waits
- [x] In `parity/behaviors.toml`, row CT10 is `aligned` with `rule = "R0"` and `evidence` naming the test of the sixth criterion, and rows CT38 and CT39 are `aligned` with `evidence` naming the tests of the tenth and thirteenth criteria

#### US-119: Reset the last error result as TS 0.3.335 does
**Description:** As a Rust application developer, I want an error result followed by a failing exit to end with that error result's text whenever TypeScript 0.3.335 keeps it, so that I see why the run failed instead of a bare exit code.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092
**Rows closed:** CT61, TY30 and TY32 under R3a.

**Python reference:**
- `src/claude_agent_sdk/_internal/query.py:534-546`: every frame but `session_state_changed` forgets the error result; the comment at `:543-545` says "Mirrors the TypeScript SDK's reset logic", so rule R3(a) selects the TS list.
- `src/claude_agent_sdk/_internal/query.py:566-578`: a process error after a kept error result becomes the error-result text, also said to mirror TypeScript.

**TypeScript reference:**
- TS 0.3.335 `sdk.mjs`: `e.subtype==="session_writes_lost"||String(e.subtype).startsWith("ui_")` (with `("op"in e)` and `plugin_install`, frames that keep the error result).
- TS 0.3.335 `sdk.mjs`: `if(e.type==="system"&&(e.subtype==="post_turn_summary"||e.subtype==="task_summary"` (with `session_metadata`), `if(e.type==="active_goal"){this.inputStream.enqueue(e);continue}`, `if(e.type==="autocompact_state"){this.inputStream.enqueue(e);continue}`: frames enqueued before the bookkeeping.
- TS 0.3.335 `sdk.mjs`: `this.modelLessTurnEnded=e.subtype==="success"&&!e.is_error&&e.num_turns===0`, `this.errorTextBeforeModelLessTurns=this.lastErrorResultText`, and the reset `if(this.lastErrorResultText=void 0,this.lastStartupFailureReason=void 0` (a `system` `init` clears only the model-less mark; a non-system frame or `compact_boundary` clears the kept text).
- TS 0.3.335 `sdk.mjs`: `Claude Code returned an error result: ${t}`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/control/mod.rs:659-716` (`route`: `:685` `keep_alive`, `:686-694` system frames, `:695-710` result, `:711-713` other frames), `:610-612` (`exit_error` with the last error result).
- `parity/differences.toml` `[behavior.keep-alive-keeps-error-result]` (already aligned, rows CT60 and TY31).

**Acceptance Criteria:**
- [x] Given an error result, then a `system` frame `session_writes_lost`, then exit code 1, when the query runs, then its last item is `ErrorKind::ResultError` with the error result's text (today `ErrorKind::Process`)
- [x] Given an error result, then a `system` frame `plugin_install`, then exit code 1, then the last item is `ErrorKind::ResultError`
- [x] Given an error result, then a `system` frame whose subtype starts with `ui_` and that holds an `op` key, then exit code 1, then the last item is `ErrorKind::ResultError`
- [x] Given an error result, then a `system` frame `post_turn_summary`, `task_summary` or `session_metadata`, then exit code 1, then the last item is `ErrorKind::ResultError` for each of the three
- [x] Given an error result, then an `active_goal` or an `autocompact_state` frame, then exit code 1, then the last item is `ErrorKind::ResultError` for each of the two
- [x] Given an error result, then a `system` frame `ui_panel` without an `op` key, then exit code 1, then the last item is `ErrorKind::Process`
- [x] Given an error result with text E, then a success result with `num_turns: 0` and `result: ""`, then exit code 1, then the last item is `ErrorKind::ResultError` carrying E
- [x] Given the same model-less turn followed by an `assistant` frame, then exit code 1, then the last item is `ErrorKind::Process`
- [x] Given the same model-less turn followed by a `system` frame `compact_boundary`, then exit code 1, then the last item is `ErrorKind::Process`
- [x] Given an error result, then a success result with `num_turns: 0` and `result: "done"`, then exit code 1, then the last item is `ErrorKind::Process`
- [x] The module docs of `src/control/mod.rs` describe the bookkeeping as the TypeScript 0.3.335 list, and `parity/differences.toml` has a `[behavior]` entry for the Python difference (rule R3(a)) whose `test` is the test of the first criterion
- [x] `CHANGELOG.md` has a `### Fixed` entry under `## Unreleased` saying that an error result followed by a failing exit ends with the error result's text across the frames TypeScript 0.3.335 lets through
- [x] In `parity/behaviors.toml`, rows CT61, TY30 and TY32 are `aligned` with `evidence` naming the tests of the first and seventh criteria

#### US-120: Route control traffic as the references do
**Description:** As a Rust application developer, I want control answers, malformed control frames and unread messages handled as the references handle them, so that a control call behaves the same whichever SDK I port from.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092
**Rows closed:** CT29, CT58 and CT63 under R3b.

**Python reference:**
- `src/claude_agent_sdk/_internal/query.py:801-802`: a `response` that is not a dictionary becomes `{}` (CT29).
- `src/claude_agent_sdk/_internal/query.py:433` and `:633-635`: a request without `request_id` ends the reader; no answer (CT58).
- `src/claude_agent_sdk/_internal/query.py:259-261`: the reader stops at 100 unread messages (CT63).

**TypeScript reference:**
- TS 0.3.335 `sdk.mjs`: `if(h.subtype==="success")p(h)` (the answer is returned as sent; rule R3(b) for CT29).
- TS 0.3.335 `sdk.mjs`: `subtype:"error",request_id:e.request_id,error:ht(r)` (a request it cannot read is answered with an error, under an undefined id when `request_id` is missing).
- TS 0.3.335 `sdk.mjs`: `inputStream=new Mf` (an unbounded queue; the reader never stops, rule R3(b) for CT63).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/control/mod.rs:371-397` (`complete_request`, `:391-394` turns a non-object into `{}`), `:172-175` (`HELD_FRAMES_BUDGET`, 16 MiB), `:560-607` (the reader loop).
- `src/control/handlers.rs:43-47` (a request without `request_id` is ignored).
- Tests: `tests/control_protocol.rs:432` (`a_control_response_whose_response_is_not_an_object_is_ignored_and_the_session_goes_on`), `:602` (`interrupt_is_answered_while_unread_messages_wait_for_the_application`).
- `parity/differences.toml`: `[behavior.control-routed-past-unread-messages]`, `[behavior.malformed-control-frames]`.
- `src/control/mod.rs:1003-1015` (one timeout over write and wait) and `:616-628`, `:1100` (`fail_pending`), with `tests/control_protocol.rs:1755`, `:315`, `:459` and `[behavior.control-timeout-covers-write]`, `[behavior.pending-requests-fail-at-end]`: the CT26 and CT30 guards, kept under rule R0(e) and recorded by US-093.

**Acceptance Criteria:**
- [x] Given an initialize answer whose `response` is the string `"ok"`, when `connect` returns, then `server_info()` returns `Some("ok")` (today `{}`)
- [x] Given a control request without `request_id`, then the CLI receives one `control_response` of subtype `error` with no `request_id` key (departure, changelog 1.14: TypeScript 0.3.335 runs such a request and answers it under an undefined id, success included; the crate answers the error this criterion asks for, without running a handler)
- [x] Given that frame, then the session goes on and a later `interrupt()` is answered
- [x] Given an application that reads no message while the CLI writes 32 MiB of messages and then a `can_use_tool` request, then the request is answered (the 16 MiB budget is gone)
- [x] `[behavior.control-routed-past-unread-messages]` says the reader never stops, as TypeScript's, and `[behavior.malformed-control-frames]` no longer covers the two frames this story changes
- [x] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` saying that `server_info()` returns an initialize answer that is not an object as sent, that a control request without `request_id` gets an error answer, and that the reader no longer stops after 16 MiB of unread messages
- [x] In `parity/behaviors.toml`, rows CT29, CT58 and CT63 are `aligned` with `evidence` naming the tests of the first, second and fourth criteria

#### US-121: End resume conflicts, the timeout variable and mirror frames as Python does
**Description:** As a Rust application developer porting from Python, I want a store conflict, a malformed timeout variable and a malformed mirror frame to end as they do in Python, so that the port changes no outcome I relied on.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092
**Rows closed:** CT79 and CT93 under R2; CT91 under R2 (sole reference).

**Python reference:**
- `src/claude_agent_sdk/_internal/client.py:44`, `:51-53`, `:81` and `src/claude_agent_sdk/types.py:2383-2406`: the store is loaded, then `_configure_can_use_tool` raises the conflict (CT79); `src/claude_agent_sdk/client.py:125-139` and `:154` for the client.
- `src/claude_agent_sdk/client.py:178-181` and `src/claude_agent_sdk/_internal/client.py:132-135`: `int()` of `CLAUDE_CODE_STREAM_CLOSE_TIMEOUT` raises, so the connect fails (CT91).
- `src/claude_agent_sdk/_internal/query.py:482-488`: with a batcher, a mirror frame without `filePath` or `entries` raises `KeyError`, which ends the reader and the session (CT93).

**TypeScript reference:**
- TS 0.3.335 `sdk.mjs`: `deferSpawn:!0` and `canUseTool callback cannot be used with permissionPromptToolName` (the store is loaded before the conflict fails the spawn, CT79).
- TS 0.3.335 `sdk.mjs`: `this.transcriptMirrorBatcher?.enqueue(e.filePath,e.entries)` (a frame without `entries` throws in the reader and ends the query, CT93).
- No TypeScript counterpart for CT91: `CLAUDE_CODE_STREAM_CLOSE_TIMEOUT` occurs 0 times in `sdk.mjs`, so Python decides it under R2 (sole reference).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/types/options.rs:716-730` (`build()` refuses the conflict), `:457` (`check_can_use_tool`); `src/control/mod.rs:809-847` (`prepare`: `for_session` at `:814`, before the store is read).
- `src/control/initialize.rs:93-114` (`initialize_timeout` falls back to 60 s with a warning).
- `src/control/mod.rs:399-412` (`mirror` logs and ignores a malformed frame).
- `parity/differences.toml`: `[behavior.malformed-stream-close-timeout]`, `[behavior.malformed-mirror-frames]`.
- `src/client.rs:228-230` and `:256-258`, `src/query.rs:203`, with `tests/client.rs:100`, `:465` and `[behavior.reconnect-closes-previous]`: the CT76 and CT78 guards (a second `connect` closes the first session; a failed open closes the transport), kept under rule R0(e) and recorded by US-093.

**Acceptance Criteria:**
- [x] Given `can_use_tool` and `permission_prompt_tool_name` together, when `build()` runs, then it returns `Ok`
- [x] Given those options, a session store holding session S and `resume(S)`, when `connect` runs, then the store's `load` is called once for S and `connect` then fails with `ErrorKind::Config` naming both options
- [x] Given that failure, then the temporary config directory of the resume is removed
- [x] Given the same conflict without a store, when `connect` runs, then it fails with the same error and no CLI process is started
- [x] Given `CLAUDE_CODE_STREAM_CLOSE_TIMEOUT=abc`, when `connect` runs, then it fails with `ErrorKind::Config` naming the variable and its value, and no user message is written
- [x] Given the same variable, when `query()` runs, then its first item is that error
- [x] Given `CLAUDE_CODE_STREAM_CLOSE_TIMEOUT=120_000`, then the initialize timeout is 120 s (unchanged)
- [x] Given a session store and a `transcript_mirror` frame without `filePath`, then the message stream yields an `ErrorKind::MessageParse` error carrying the frame and ends
- [x] Given a session store and a `transcript_mirror` frame without `entries`, then the message stream yields the same kind of error and ends
- [x] Given no session store and a `transcript_mirror` frame without `filePath`, then the frame is ignored and the session goes on, as Python ignores mirror frames without a batcher
- [x] `parity/differences.toml` no longer holds `[behavior.malformed-stream-close-timeout]`, and `[behavior.malformed-mirror-frames]` covers only a frame whose keys are present with another JSON type, which this story leaves as it is
- [x] The rustdoc of `ClaudeAgentOptionsBuilder::build` no longer lists `can_use_tool` with `permission_prompt_tool_name` among its errors
- [x] The rustdoc of `ClaudeSdkClient::connect` lists, among its errors, `can_use_tool` with `permission_prompt_tool_name` (`ErrorKind::Config`, raised after the session store's `load`)
- [x] The rustdoc of `ClaudeSdkClient::connect` lists, among its errors, a `CLAUDE_CODE_STREAM_CLOSE_TIMEOUT` that is not an integer (`ErrorKind::Config`)
- [x] The doc comment of `initialize_timeout` no longer describes a fallback to 60 s for a malformed value
- [x] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` saying that `build()` no longer refuses `can_use_tool` with `permission_prompt_tool_name` (the connect does, after the session store's `load`), that a `CLAUDE_CODE_STREAM_CLOSE_TIMEOUT` that is not an integer fails the connect instead of falling back to 60 s, and that a mirror frame without `filePath` or `entries` ends the stream when a session store is set
- [x] In `parity/behaviors.toml`, rows CT79, CT91 and CT93 are `aligned` with `evidence` naming the tests of the second, fifth and eighth criteria

#### US-122: Keep the hook output key order the application wrote
**Description:** As a Rust application developer, I want a hook callback to be able to answer with a JSON object sent in the order I wrote its keys, as Python and TypeScript send theirs, so that my hook answer reaches the CLI as I built it.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092
**Rows closed:** CT47 under R2.

**Python reference:**
- `src/claude_agent_sdk/_internal/query.py:143-159`: the hook output dictionary is copied key by key in the callback's order (only `async_` and `continue_` renamed); `:703-709`: sent as the response.

**TypeScript reference:**
- TS 0.3.335 `sdk.mjs`: `return o(t,n,{signal:r})` (the hook output object is returned to the CLI as the callback built it).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/types/hook.rs:1347-1381` (`HookOutput`, `try_to_wire`); `src/control/handlers.rs:277-300` (`hook_callback`).
- `parity/differences.toml:93-107` (`[wire.hook-output-key-order]`, `[wire.hook-output-key-order-control]`); parity case `hook-callback.json`.
- `src/control/handlers.rs:229-252` (the blank deny), with `tests/control_protocol.rs:1329` and `[wire.blank-deny-message]`: the CT45, TY47 and D24 guard, kept under rule R0(c) and recorded by US-093.

**Acceptance Criteria:**
- [x] `HookOutput` has a new variant `Raw(IndexMap<String, Value>)`
- [x] `HookOutput` stays `#[non_exhaustive]`
- [x] Given a hook callback that returns `HookOutput::Raw` with keys `decision`, `reason`, `systemMessage`, `hookSpecificOutput` in this order, then the `response` of the CLI's `control_response` holds them in this order
- [x] Given the same callback and the crate built without the `preserve-order` feature, then the `response` holds the keys in the same order
- [x] Given `HookOutput::Raw` holding `continue` and `stopReason`, then both keys reach the CLI under those names, in the order written
- [x] Given `HookOutput::Raw` whose `hookSpecificOutput` is a string, then it is sent as given and the CLI's validation decides
- [x] Given a hook callback that returns an error instead of an output, when the CLI sends the hook request, then the CLI receives the same error answer as today, and no raw variant is involved
- [x] Given a typed `SyncHookOutput`, then its fields are still written in declaration order
- [x] The rustdoc of `SyncHookOutput` names `HookOutput::Raw` for an application that needs its own key order
- [x] The Rust parity driver answers hook callbacks with `HookOutput::Raw` built from the case's canned output
- [x] `parity/differences.toml` no longer holds `[wire.hook-output-key-order]` or `[wire.hook-output-key-order-control]`
- [x] `CHANGELOG.md` has a `### Added` entry under `## Unreleased` for `HookOutput::Raw`, saying that it sends the keys in the order the callback wrote them
- [x] In `parity/behaviors.toml`, row CT47 is `aligned` with `evidence` naming the test of the third criterion

---

### EP-028: Message, response and permission fidelity

What the CLI sends reaches the application as sent, and what the application returns reaches the CLI as returned. A frame the typed parser cannot read is delivered with its raw JSON instead of ending the stream; a status answer or a message keeps a missing field missing and a number as written; a permission suggestion keeps every key and value, and an update the callback returns is sent as given. This applies the repository invariant "unknown wire data is kept, never dropped or rejected" to the last places that still drop or reject it.

One representation serves every story of the epic. A number kept as sent is a `serde_json::Number`, in an `Option` when its key can be absent (`None` when it is), as US-139 does for `SdkSessionInfo::created_at`. A value the typed field cannot hold, `null` included, stays in the struct's `extra` map under its wire key (the `raw` object for `RateLimitInfo`); the field then reads `None`, and serialization writes the value back from there. A required message field keeps the rule of US-123: a frame without it, or with a value it cannot hold, is `Message::Unreadable`.

**Definition of Done:**
- No frame of a known type ends the message stream because of a missing field or a value of an unexpected JSON type.
- Serializing a parsed message, an `mcp_status` answer or a `get_context_usage` answer gives back the JSON the CLI sent.
- A permission suggestion read from the CLI and returned by the callback reaches the CLI with every key and value it came with.
- `parity/differences.toml` no longer holds `[behavior.strict-required-fields]`, `[behavior.user-content-type]`, `[behavior.integer-fields-coerced]`, `[behavior.typed-responses-fill-missing-fields]` or `[behavior.status-response-numbers-and-nulls]`.
- In `parity/behaviors.toml`, rows TY18, TY20, TY21, TY22, TY23, TY24, TY25, TY39, TY40, TY42, TY43, CT37, CT43, CT57 and CT92 are `aligned`.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`):
- **Folders:** `src/claude_agent_sdk/_internal/` (`message_parser.py`, `query.py`) and `src/claude_agent_sdk/` (`types.py`, `client.py`).
- Python hands most values over as sent (dataclass fields and dictionaries take any JSON value) but raises on a missing key (`MessageParseError`) and drops what `PermissionUpdate.from_dict` does not model.

**TypeScript reference** (`@anthropic-ai/claude-agent-sdk@0.3.335`, `/home/arthur/.cache/claude-sdk-rust-audit/upstream/ts-335/package/`):
- `sdk.mjs`: `async*readSdkMessages(){try{for await(let e of this.inputStream)` (messages are delivered without parsing), `signal:t,suggestions:e.request.permission_suggestions` (suggestions passed raw), `return{...o,toolUseID:e.request.tool_use_id}` (the decision sent as returned).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/message_parser.rs` (module docs `:9-36` list the differences this epic removes), `src/types/status.rs`, `src/types/permission.rs`, `src/control/handlers.rs:152-276`.
- Tests: `crates/claude-agent-rust-sdk/tests/message_parser.rs`, `tests/types.rs`, `tests/client.rs`, `tests/control_protocol.rs`.

#### US-123: Deliver unreadable frames raw
**Description:** As a Rust application developer, I want a frame the crate cannot read delivered with its raw JSON while the stream goes on, as the TypeScript SDK delivers every frame, so that a newer CLI that changes a field does not end my session.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092
**Rows closed:** TY21, TY22 and TY24 under R3b; TY23 and TY25 under R2.

**Python reference:**
- `src/claude_agent_sdk/_internal/message_parser.py:91-93`: a falsy `type` raises `MessageParseError` (TY22).
- `src/claude_agent_sdk/_internal/message_parser.py:223-226`: a missing key of an assistant message raises `MessageParseError` (TY21; the other families raise the same way).
- `src/claude_agent_sdk/_internal/message_parser.py:102` and `:363-364`: a user `message` or a `rate_limit_info` that is not an object raises a bare `TypeError` (TY24).
- `src/claude_agent_sdk/_internal/message_parser.py:314-318` and `:139-145`: a required scalar of another JSON type, and user content that is neither text nor a list, are handed over as sent (TY23, TY25, rule R2).

**TypeScript reference:**
- TS 0.3.335 `sdk.mjs`: `async*readSdkMessages(){try{for await(let e of this.inputStream)`: every frame reaches the application as sent and the query goes on (rule R3(b) for TY21, TY22 and TY24).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/message_parser.rs:61-73` (`parse_message` turns a parse failure into `ErrorKind::MessageParse`), `:92-96` (missing `type`), `:189-218` (`required*`), `:453-467` (`parse_user`, `:459-463` the content check).
- `src/types/message.rs:12-39` (`Message`, `#[non_exhaustive]`, with `Unknown(Value)`).
- `src/client.rs:378-381` and `src/query.rs:210-215` (a parse error ends the stream).
- `tests/message_parser.rs:1596` and `:1614`; `parity/differences.toml` `[behavior.strict-required-fields]`, `[behavior.user-content-type]`.

**Acceptance Criteria:**
- [ ] `Message` has a new variant `Unreadable(UnreadableMessage)`
- [ ] `UnreadableMessage` is `#[non_exhaustive]`
- [ ] `UnreadableMessage::data()` returns the frame as sent
- [ ] `UnreadableMessage::reason()` returns the reason the parser gave
- [ ] Serializing a `Message::Unreadable` gives the frame as sent
- [ ] Given an assistant frame without `message.model`, when `query()` runs, then it yields `Message::Unreadable` whose `data()` equals the frame, then the next messages up to the result
- [ ] Given an assistant frame whose `thinking` block lacks `signature`, then the application receives `Message::Unreadable` and the stream goes on
- [ ] Given a `rate_limit_event` frame without `rate_limit_info.status`, then the application receives `Message::Unreadable` and the stream goes on
- [ ] Given a result frame without `subtype`, then the application receives `Message::Unreadable`, and `receive_response()` ends after it because its `type` is `result`
- [ ] Given a frame without `type`, or with `"type": ""`, then the application receives `Message::Unknown` holding the frame and the stream goes on
- [ ] Given a result frame whose `duration_ms` is `"10"`, then the application receives `Message::Unreadable` and the stream goes on
- [ ] Given a user frame whose `message` is the string `"hello"`, then the application receives `Message::Unreadable` and the stream goes on
- [ ] Given a user frame whose content is `5`, then the application receives `Message::Unreadable` and the stream goes on
- [ ] Given a `ClaudeSdkClient`, when `receive_messages()` reads one of these frames, then it yields it and then the next message
- [ ] Given a JSON value that is not an object, such as `5`, then `parse_message` still fails with `ErrorKind::MessageParse`
- [ ] The rustdoc of `parse_message` lists that failure as its only error
- [ ] The module docs of `message_parser.rs` describe `Message::Unreadable`
- [ ] The module docs of `message_parser.rs` no longer say a required field of the wrong JSON type is an error
- [ ] `parity/differences.toml` no longer holds `[behavior.strict-required-fields]` or `[behavior.user-content-type]`
- [ ] `parity/differences.toml` has a `[behavior]` entry for the Python difference on TY21, TY22 and TY24 (Python ends the stream with `MessageParseError` or `TypeError`; rule R3(b)) whose `test` is the test of the sixth criterion
- [ ] `CHANGELOG.md` has a `### Added` entry under `## Unreleased` for `Message::Unreadable` and `UnreadableMessage`
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` saying that a frame of a known type the crate cannot read reaches the application as `Message::Unreadable` instead of ending the stream with `ErrorKind::MessageParse`
- [ ] In `parity/behaviors.toml`, rows TY21, TY22, TY23, TY24 and TY25 are `aligned` with `evidence` naming the tests of the sixth, tenth, eleventh, twelfth and thirteenth criteria

#### US-124: Status responses without invented values
**Description:** As a Rust application developer, I want `mcp_status()` and `context_usage()` to keep a missing field missing and a number as the CLI wrote it, as Python and TypeScript return these answers, so that I never read a `0` or an empty string the CLI did not send.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-120
**Dependency notes:** Blocked by US-092, US-120 (a `response` that is not an object reaches the typed methods)
**Rows closed:** CT37 and CT92 under R2.

**Python reference:**
- `src/claude_agent_sdk/client.py:471-502` and `:504-538`: `get_mcp_status()` and `get_context_usage()` return the dictionary the CLI sent; `src/claude_agent_sdk/types.py:1075-1090`: the `ContextUsageResponse` `TypedDict`, which validates nothing.

**TypeScript reference:**
- TS 0.3.335 `sdk.mjs`: `async getMcpStatus(){return(await this.request({subtype:"mcp_status"})).response}` and `mcpServerStatus(){return(await this.getMcpStatus()).mcpServers}` (CT37, CT92).
- TS 0.3.335 `sdk.mjs`: `async getContextUsage(e){return(await this.request({subtype:` (the answer as sent).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/client.rs:491-519` and `:630-637` (`typed` fails the call on a value no field can hold).
- `src/types/status.rs:1-18` (module docs of the coercion), `:217-245` (`McpServerStatus`), `:248-259` (`McpStatusResponse`), `:286-347` (`ContextUsageResponse`), `:353`, `:374`, `:379` (the `count`, `number` and `text` readers).
- Tests: `tests/types.rs:1674`, `:1746`; `tests/client.rs:635`; `parity/differences.toml` `[behavior.typed-responses-fill-missing-fields]`, `[behavior.status-response-numbers-and-nulls]`.

**Acceptance Criteria:**
- [ ] Given a `get_context_usage` answer without `totalTokens`, when `context_usage()` runs, then it returns `Ok` and `total_tokens` is `None`, not `0`
- [ ] Given the same answer, then serializing the returned value gives an object without `totalTokens`
- [ ] Given an `mcp_status` answer whose server entry lacks `status`, when `mcp_status()` runs, then it returns `Ok`, the entry's `status` is `None`, and serializing the value gives the entry without `status`
- [ ] Given a `get_context_usage` answer with `"percentage": 12.5`, `"totalTokens": 1.7`, `"maxTokens": -3` and `"model": null`, then serializing the returned value gives the four values unchanged
- [ ] Given the same answer, then `total_tokens` is the number `1.7` and `max_tokens` the number `-3`
- [ ] Given the same answer, then `model` is `None` and `extra` holds `"model": null`
- [ ] Given a `get_context_usage` answer whose `totalTokens` is `{"a": 1}`, when `context_usage()` runs, then it returns `Ok` (today `ErrorKind::MessageParse`)
- [ ] Given the same answer, then `total_tokens` is `None`, `extra` holds `"totalTokens": {"a": 1}`, and serializing the value gives it back
- [ ] Given an `mcp_status` answer whose `response` is `[]`, when `mcp_status()` runs, then it fails with `ErrorKind::MessageParse` carrying the answer in `Error::data()`
- [ ] `ContextUsageResponse`: `total_tokens`, `max_tokens` and `raw_max_tokens` (`u64`), `percentage` (`f64`) and `auto_compact_threshold` (`Option<u64>`) become `Option<serde_json::Number>`; `model` (`String`) becomes `Option<String>`; `is_auto_compact_enabled` (`bool`) becomes `Option<bool>`; `categories` becomes `Option<Vec<ContextUsageCategory>>`; `memory_files`, `mcp_tools` and `agents` become `Option<Vec<Value>>`; `grid_rows` becomes `Option<Vec<Vec<Value>>>`
- [ ] `ContextUsageCategory`: `tokens` (`u64`) becomes `Option<serde_json::Number>`; `name` and `color` (`String`) become `Option<String>`
- [ ] `McpStatusResponse`: `mcp_servers` becomes `Option<Vec<McpServerStatus>>`
- [ ] `McpServerStatus`: `name` (`String`) becomes `Option<String>`; `status` becomes `Option<McpServerConnectionStatus>`
- [ ] `McpServerInfo`: `name` and `version` (`String`) become `Option<String>`
- [ ] `McpToolInfo`: `name` (`String`) becomes `Option<String>`
- [ ] Each of these six types stays `#[non_exhaustive]`
- [ ] Each of these six types keeps its `extra` map, which also holds the values its typed fields cannot hold
- [ ] `CHANGELOG.md` has a `### Breaking changes` entry under `## Unreleased` that lists each field above with its old and new type, and shows how to read a number (`as_u64()`, `as_i64()`, `as_f64()`)
- [ ] The module docs of `types/status.rs` describe the representation and no longer describe truncation, zero for a negative count, `null` read as 0 or the empty string, or empty values for a missing field
- [ ] `parity/differences.toml` no longer holds `[behavior.typed-responses-fill-missing-fields]` or `[behavior.status-response-numbers-and-nulls]`
- [ ] In `parity/behaviors.toml`, rows CT37 and CT92 are `aligned` with `evidence` naming the tests of the first and fourth criteria

#### US-125: Message counters without invented values
**Description:** As a Rust application developer, I want a message to keep an integer field as the CLI wrote it and every `modelUsage` entry whole, as Python and TypeScript deliver messages, so that I never read a truncated count, a `0` for a negative or missing one, or lose a model's usage.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-123, US-124
**Dependency notes:** Blocked by US-092, US-123 (the same parser; a value of another JSON type in a required message field goes to `Message::Unreadable` there), US-124 (it lands the representation of the epic first, on the smaller serde-derived types)
**Rows closed:** TY18 and TY20 under R2.

**Python reference:**
- `src/claude_agent_sdk/_internal/message_parser.py:314-318`: `duration_ms` and the other counters are passed as sent (TY20); `:249`: the `task_progress` `usage` as sent; `:368` and `:372`: `resetsAt` and `overageResetsAt` as sent; `:325`: `model_usage=data.get("modelUsage")`, the dictionary as sent (TY18).

**TypeScript reference:**
- TS 0.3.335 `sdk.mjs`: `async*readSdkMessages(){try{for await(let e of this.inputStream)` (messages as sent: TY18, TY20).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/message_parser.rs:24-36` (module docs; `:30-36` describe the coercion and the skipped entry), `:151-161` (`as_unsigned`, `as_signed`), `:201-204` (`required_unsigned`, every required integer field of a message), `:507-508` (`parse_task_usage`), `:611-640` (`parse_model_usage`, `None` for a non-object entry), `:655-670` (`parse_result`, `:662` drops that entry), `:684`, `:737`, `:743` (signed fields).
- `src/types/message.rs:896-931` (`ModelUsage`, counters `u64` with defaults).
- Tests: `tests/message_parser.rs:1628` (`integer_fields_accept_any_json_number`); `parity/differences.toml` `[behavior.integer-fields-coerced]`.

**Acceptance Criteria:**
- [ ] Given a result frame whose `modelUsage` holds `"m": 5`, then `model_usage` is `None`, `extra` holds `modelUsage` as sent, and serializing the message gives `"m": 5` back (today the entry is dropped)
- [ ] Given a `modelUsage` entry without `outputTokens`, then the parsed entry's `output_tokens` is `None` and serializing the message gives the entry without `outputTokens`
- [ ] Given a result frame with `"duration_ms": 1.7` and `"duration_api_ms": -3`, then serializing the parsed message gives `1.7` and `-3`
- [ ] Given that frame, then `duration_ms` is the number `1.7` and `duration_api_ms` the number `-3`
- [ ] Given a result frame with `"total_cost_usd": 0`, then serializing the parsed message gives `0` (today `0.0`)
- [ ] Given a `task_progress` frame whose `usage.total_tokens` is `-2`, then serializing the parsed message gives `-2` (today `0`)
- [ ] Given a `rate_limit_event` frame whose `rate_limit_info.resetsAt` is `1.5`, then `resets_at` is the number `1.5` (today `1`)
- [ ] `ResultMessage`: `duration_ms`, `duration_api_ms` and `num_turns` (`u64`) become `serde_json::Number`, required as before (a frame without them is `Message::Unreadable` since US-123); `total_cost_usd` (`Option<f64>`) and `api_error_status` (`Option<i64>`) become `Option<serde_json::Number>`
- [ ] `ResultMessage::new` takes `impl Into<serde_json::Number>` for `duration_ms`, `duration_api_ms` and `num_turns`, so a call with `u64` values still compiles
- [ ] `ModelUsage`: `input_tokens`, `output_tokens`, `cache_read_input_tokens`, `cache_creation_input_tokens`, `web_search_requests`, `context_window` and `max_output_tokens` (`u64`) and `cost_usd` (`f64`) become `Option<serde_json::Number>`
- [ ] `TaskUsage`: `total_tokens`, `tool_uses` and `duration_ms` (`u64`) become `Option<serde_json::Number>`
- [ ] `TaskUsage` gains an `extra: Map<String, Value>` field and is no longer `Copy`
- [ ] `RateLimitInfo`: `resets_at` and `overage_resets_at` (`Option<i64>`) and `utilization` (`Option<f64>`) become `Option<serde_json::Number>`
- [ ] Each of these four types stays `#[non_exhaustive]`
- [ ] `ResultMessage` and `ModelUsage` keep their `extra` map and `RateLimitInfo` its `raw` object, which also hold the values the typed fields cannot hold
- [ ] `CHANGELOG.md` has a `### Breaking changes` entry under `## Unreleased` that lists each field above with its old and new type, the new `ResultMessage::new` parameters and `TaskUsage` losing `Copy`
- [ ] The module docs of `message_parser.rs` no longer describe truncation, saturation to zero for a negative count, or a skipped `modelUsage` entry
- [ ] `parity/differences.toml` no longer holds `[behavior.integer-fields-coerced]`
- [ ] In `parity/behaviors.toml`, rows TY18 and TY20 are `aligned` with `evidence` naming the tests of the first and third criteria

#### US-126: Keep every permission field
**Description:** As a Rust application developer, I want my permission callback to receive every suggestion the CLI sends, whole, and the CLI to receive every update my callback returns, as given, so that a suggestion is never widened to a whole-tool rule and a newer kind of update is never dropped.

**Priority:** P1
**Size:** L
**Dependencies:** Blocked by US-092
**Rows closed:** TY39, TY42 and TY43 under R3b; TY40 and CT57 under R2; CT43 under R3d + R3b (the `updatedInput` fallback under R3d, the `updatedPermissions` half under R3b).

**Python reference:**
- `src/claude_agent_sdk/types.py:237-255` (`PermissionUpdate.from_dict`): `:242-245` reads only `toolName` and `ruleContent` of a rule, so other keys are dropped (TY39), and keeps `ruleContent` and `directories` as sent (`:244`, `:253`, rule R2 for TY40); `r["toolName"]` and `data["type"]` (`:243`, `:249`) raise on a missing key (TY42).
- `src/claude_agent_sdk/_internal/query.py:118-140`: the updates of an allow are sent all or none, with a warning (TY43, CT43); `:671-685`: `updatedInput` falls back to the original input (kept, rule R3(d)).
- `src/claude_agent_sdk/_internal/query.py:534`: `if message.get("is_error")`, a truthy test; `:664-668`: `tool_name` passed to the callback as sent (CT57).

**TypeScript reference:**
- TS 0.3.335 `sdk.mjs`: `signal:t,suggestions:e.request.permission_suggestions` (the callback gets the suggestions raw; rule R3(b) for TY39 and TY42).
- TS 0.3.335 `sdk.mjs`: `return{...o,toolUseID:e.request.tool_use_id}` (the decision, its updates included, sent as returned; rule R3(b) for TY43 and the `updatedPermissions` half of CT43).
- TS 0.3.335 `sdk.mjs`: `let t=e.is_error?e.subtype==="success"` (a truthy test, CT57).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/types/permission.rs:88-98` (`PermissionRuleValue`, no `extra`), `:111-136` (`PermissionUpdate`), `:200-288` (`to_wire` fails on an unknown kind or a missing `behavior`), `:296-350` (`from_wire`: `:310-320` refuses a rule without `toolName` and drops a non-string `ruleContent`, `:327-335` drops a non-string directory).
- `src/control/handlers.rs:152-186` (the request keys, `:176-178` refuses a non-string `tool_name`, `:179-186` reads the suggestions), `:213-228` (allow), `:259-276` (all or none).
- `src/control/mod.rs:707-708` (`is_error` must be `true`).
- Parity cases `parity/cases/permission-allow-unsendable-suggestion.json`, `permission-allow-suggestions.json`; `parity/differences.toml` `[behavior.permission-update-unmodeled-keys]`, `[behavior.malformed-control-request-body]`.

**Acceptance Criteria:**
- [ ] `PermissionRuleValue` has a field `extra: Map<String, Value>` that holds the keys of a rule it does not model, and the values its typed fields cannot hold
- [ ] `PermissionRuleValue` stays `#[non_exhaustive]`
- [ ] `PermissionRuleValue::tool_name` becomes `Option<String>`, `None` for a rule without `toolName`; `PermissionRuleValue::new` still takes a tool name
- [ ] `PermissionUpdate::kind` becomes `Option<PermissionUpdateKind>`, `None` for a suggestion without `type`; `PermissionUpdate::new` still takes a kind
- [ ] Given a suggestion whose rule holds `"note": "x"`, then the callback reads it in the rule's `extra`, and when the callback returns the suggestion as an update, the CLI receives the rule with `"note": "x"` after the modeled keys
- [ ] Given a suggestion with `"ruleContent": 5`, then the rule's `rule_content` is `None` and its `extra` holds `"ruleContent": 5`
- [ ] Given that suggestion returned as an update, then the CLI receives `"ruleContent": 5` (today the rule becomes a whole-tool rule)
- [ ] Given a suggestion with `"directories": ["/a", 5]`, then `directories` is `None`, `PermissionUpdate::extra` holds `"directories": ["/a", 5]`, and when the callback returns it as an update, the CLI receives `["/a", 5]`
- [ ] Given a suggestion whose rule lacks `toolName`, then the callback is called with it and the rule's `tool_name` is `None` (today the request gets an error answer and the callback is not called)
- [ ] Given a suggestion without `type`, then the callback is called with a `PermissionUpdate` whose `kind` is `None`, and when it returns the suggestion as an update, the CLI receives it without `type`, as it came
- [ ] Given a suggestion whose `type` is `5`, then `kind` is `None`, `PermissionUpdate::extra` holds `"type": 5`, and the CLI receives `"type": 5` back
- [ ] Given an allow whose updated permissions hold an update of kind `futureKind`, then the CLI receives `updatedPermissions` with that update as given (today every update is dropped with a warning)
- [ ] Given an allow with a rule update that has no `behavior`, then the CLI receives that update without `behavior`
- [ ] Given an allow without an updated input, then `updatedInput` is still the original input
- [ ] Given an error result whose `is_error` is `1`, then exit code 1, then the last item of the stream is `ErrorKind::ResultError` (today `ErrorKind::Process`)
- [ ] Given a `can_use_tool` request whose `tool_name` is `5`, then the callback is called with the tool name `"5"`, the JSON text of the value, and keeps its `&str` parameter (`handlers.rs:176-178`; today the request gets an error answer)
- [ ] Given a `can_use_tool` request whose `tool_name` is `null`, then the callback is called with the tool name `"null"`
- [ ] A new parity case `permission-suggestion-raw-fields` sends a suggestion with an unmodeled rule key, `"ruleContent": 5` and a non-string directory, and its callback returns the suggestions as updates
- [ ] `parity/differences.toml` has `[wire]` entries, whose reasons cite rule R3(b) and TS `return{...o,toolUseID:e.request.tool_use_id}`, for the unmodeled rule key of the new case and for the update of `permission-allow-unsendable-suggestion`, and none for `ruleContent` or the directory, which Python sends as given
- [ ] `[behavior.malformed-control-request-body]` no longer covers a suggestion without `toolName`
- [ ] `parity/differences.toml` has a `[behavior]` entry that records Python's error answer for a suggestion without `toolName` (rule R3(b)), with the test of the ninth criterion
- [ ] `parity/differences.toml` has a `[behavior]` entry for a non-string `tool_name`: Python passes the value as sent, Rust its JSON text, a difference of type only (rule R4), with the test of the sixteenth criterion
- [ ] `CHANGELOG.md` has a `### Breaking changes` entry under `## Unreleased` saying that `PermissionRuleValue::tool_name` is now `Option<String>` and `PermissionUpdate::kind` is now `Option<PermissionUpdateKind>`, with the old and the new code that reads them
- [ ] `CHANGELOG.md` has a `### Added` entry under `## Unreleased` for `PermissionRuleValue::extra`
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` saying that suggestions reach the callback whole, that updates reach the CLI as returned, that a truthy `is_error` keeps the error result, and that a non-string `tool_name` reaches the callback as its JSON text
- [ ] In `parity/behaviors.toml`, rows TY39, TY40, TY42, TY43, CT43 and CT57 are `aligned` with `evidence` naming the tests of the fifth, seventh, ninth, twelfth, twelfth and fifteenth criteria

---

### EP-029: In-process MCP server

The in-process MCP servers (the native server that `create_sdk_mcp_server` builds, and the `rmcp` bridge of `McpServerConfig::sdk_rmcp`) answer the CLI as the parity rule selects. Tool results reach the CLI with every block and key the handler returned, as from a TypeScript server. Schema patterns mean what they mean in Python's `re`. Argument validation picks the dialect and the reported violation as Python's `jsonschema` does. Tool methods are served before `initialize`, and unserved methods are refused as both references refuse them. Messages a server starts reach the CLI. Duplicate tool names and non-object schemas are handled as Python handles them. The epic closes 16 rows (MC13, MC14, MC16, MC18, MC22, MC30 to MC35, MC46, MC47, MC49, MC51, MC77), keeps MC15 and MC17 aligned, leaves MC37 untouched, and builds the outgoing path that MC67 needs; MC67 closes in US-168.

**Definition of Done:**
- In `parity/behaviors.toml`, every row this epic closes is `aligned`, and MC15 and MC17 are still `aligned`, with `evidence` naming a test this epic adds or keeps; MC37 is untouched.
- Every change that moves the wire away from Python has a `parity/differences.toml` entry whose reason cites its rule clause; `[behavior.duplicate-tool-names]` and `[behavior.raw-tool-schema-type]` are removed or rewritten to match what the code does.
- The `//!` docs of `src/mcp/server.rs` and `src/mcp/rmcp_bridge.rs`, and the tool section of `docs/migration.md`, state what the servers now do.
- If US-133 ends `BLOCKED` for MC13 (the pinned CLI lists a duplicated name twice), MC13 is recorded under R0(c): `[behavior.duplicate-tool-names]` keeps today's build error, with the validation record as the failure it stops, and the row is `aligned` with `rule = "R0"`, so the Definition of Done counts it as aligned under R0.
- If US-129 ends `BLOCKED` on conditionals (the pinned fancy-regex does not match them as Python does), MC14 stays `gap` with no difference entry in its place, and the epic is not done.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`):
- **Folders:** `src/claude_agent_sdk/` (`__init__.py`: `tool`, `create_sdk_mcp_server`) and `src/claude_agent_sdk/_internal/` (`_mcp_compat.py`, `sdk_mcp_bridge.py`).
- **Packages Python installs:** requests before `initialize`, the order of parameter checks, the `re` dialect and the reported violation come from `mcp` 2.3.0 and `jsonschema` 4.26, read in `~/.venvs/parity-mcp2/lib/python3.15/site-packages/` (`mcp/server/runner.py`, `mcp_types/methods.py`, `jsonschema/validators.py`, `jsonschema/exceptions.py`, `jsonschema/_keywords.py`).

**TypeScript reference** (package `@anthropic-ai/claude-agent-sdk@0.3.335`):
- `sdk.d.ts:678` (`createSdkMcpServer`), `sdk.d.ts:6094` and `sdk.d.ts:10976` (a handler returns the MCP `CallToolResult`).
- `sdk.mjs` `this._requestHandlers.get(e.method)??this.fallbackRequestHandler`: the bundled `McpServer` of `@modelcontextprotocol/sdk` dispatches every request without a handshake gate.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/mcp/`: `tool.rs` (tools, content, validation), `server.rs` (native dispatcher), `surface.rs` (result shaping), `rmcp_bridge.rs`, `bridge.rs`.
- Tests: `crates/claude-agent-rust-sdk/tests/sdk_mcp.rs`, `tests/sdk_mcp_rmcp.rs` (feature `rmcp`), `tests/offline_cli.rs`; parity case `parity/cases/mcp-tool-content.json`.

#### US-127: Pass tool content and result keys through
**Description:** As a Rust developer serving tools in process, I want every block and result key my handler returns to reach the CLI as written so that Claude Code can show resource links, embedded resources, audio and structured content, as it does for a TypeScript server.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-095
**Dependency notes:** Blocked by US-092 (the ledger) and US-095 (the `typescript` field of `parity/differences.toml`)

**Rows and rule:** MC30 to MC35 under R3(b): Python rewrites or drops blocks and keys the program supplied, TypeScript forwards them. MC37 (a block of an unknown type) is untouched: `ToolContent` is closed, so no public API produces such a block.

**Python reference:**
- `src/claude_agent_sdk/__init__.py:477-513` (`_convert_tool_content`): text and image pass (`:487-492`); a `resource_link` becomes the text block `name\nuri\ndescription` (`:493-501`); a text resource becomes its text (`:502-505`); a binary resource and any other type are dropped with a warning (`:506-513`).
- `src/claude_agent_sdk/__init__.py:634-639`: only `content` and `is_error` of the handler's result are read, so `structuredContent` and `_meta` are lost.
- Tests the change departs from: `tests/test_sdk_mcp_integration.py:1170` (`test_resource_link_content_converted_to_text`), `:1199` (`test_embedded_resource_text_content_converted`), `:1223` (`test_binary_embedded_resource_skipped_with_warning`).

**TypeScript reference:**
- `sdk.d.ts:6094`: the handler returns `Promise<CallToolResult>`, which the server sends as returned.
- `claude-agent-sdk-typescript/CHANGELOG.md:647`: the CLI turns the `resource_link` blocks of an MCP result into `tool_use_result.resourceLinks`.
- `claude-agent-sdk-typescript/CHANGELOG.md:419`: the CLI reads `structuredContent` of MCP tool results.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/mcp/tool.rs:98-155` (`ResourceContents`, `ToolContent`), `:231-267` (`ToolContent::to_wire`, the flattening), `:295-300` (`ToolResult`), `:338-345` (`ToolResult::to_wire`).
- `crates/claude-agent-rust-sdk/src/mcp/surface.rs:173-181` (`CALL_TOOL_RESULT` drops the keys it does not model) and `:263-285` (`shape`: a block of an unknown type passes untouched).
- `crates/claude-agent-rust-sdk/tests/sdk_mcp.rs:1083` (`tool_results_convert_each_content_type`, today's Python behavior); `tests/sdk_mcp_rmcp.rs:116` (an `rmcp` result with an audio block and `structuredContent`).
- `parity/cases/mcp-tool-content.json:222` (a `resource_link`) and `:239` (a `blob`); `parity/tests.toml:485-500`; `crates/parity-driver/src/options.rs:507-516`.

**Acceptance Criteria:**
- [ ] Given a handler that returns `ToolContent::resource_link_parts(Some("Report".into()), Some("file:///r.pdf".into()), Some("Quarterly".into()))`, when the CLI calls the tool, then the result's content holds `{"type":"resource_link","name":"Report","uri":"file:///r.pdf","description":"Quarterly"}` (test in `tests/sdk_mcp.rs`)
- [ ] Given a resource link built without a name or without a URI, when the CLI calls the tool, then the block is sent as the text block it is today (`Resource link` when every part is missing), since TypeScript fails the call on such a link and Python keeps it as text
- [ ] Given `ToolContent::text_resource("file:///n.txt", "notes").with_mime_type("text/plain")`, when the CLI calls the tool, then the content holds `{"type":"resource","resource":{"uri":"file:///n.txt","mimeType":"text/plain","text":"notes"}}`
- [ ] Given `ToolContent::blob_resource("file:///a.zip", "YmluYXJ5")`, when the CLI calls the tool, then the content holds `{"type":"resource","resource":{"uri":"file:///a.zip","blob":"YmluYXJ5"}}` and no warning is logged
- [ ] `ToolContent` has a new `#[non_exhaustive]` variant `Audio { data, mime_type }` built with `ToolContent::audio(data, mime_type)`; given a handler that returns one, the content holds `{"type":"audio","data":...,"mimeType":...}`
- [ ] Given a block of any variant built with `.with_annotations(json!({"audience":["user"],"priority":0.5}))` and `.with_meta(json!({"k":1}))`, when the CLI calls the tool, then the block carries `annotations` and `_meta` with those values
- [ ] `ToolResult` has a public `structured_content: Option<Value>` set with `with_structured_content`; given a handler that returns `ToolResult::text("4").with_structured_content(json!({"n":4}))`, when the CLI calls the tool, then the result holds `"structuredContent":{"n":4}`
- [ ] `ToolResult` has a public `meta: Option<Map<String, Value>>` set with `with_meta`; given a handler that sets `{"trace":"t"}`, when the CLI calls the tool, then the result holds `"_meta":{"trace":"t"}`
- [ ] `ToolResult` has a public `extra: Map<String, Value>` filled with `with_extra(key, value)`; given a handler that calls `with_extra("x-trace", json!("t"))`, when the CLI calls the tool, then the result holds `"x-trace":"t"` after the keys MCP models (`src/mcp/surface.rs` keeps the extra keys of a call result instead of dropping them)
- [ ] Given a handler that sets none of the new fields, when the CLI calls the tool, then the result is `{"content":[...],"isError":false}` exactly as before this story
- [ ] The rustdoc of `ToolContent` and `ToolResult` and the tool section of `docs/migration.md` say that blocks and keys reach the CLI as returned, unlike Python, which flattens links and text resources to text and drops the rest
- [ ] `parity/differences.toml` has a `[wire]` entry for each location of the case `mcp-tool-content` where the result now differs from Python (the `resource_link` block and the `resource` blocks), each with category `deliberate`, a `typescript` value equal to the Rust value, and a reason citing R3(b) and `claude-agent-sdk-typescript/CHANGELOG.md:647`
- [ ] In `parity/tests.toml`, `test_resource_link_content_converted_to_text`, `test_embedded_resource_text_content_converted`, `test_binary_embedded_resource_skipped_with_warning` and `test_mixed_content_types_with_resource_link` name the new Rust tests, each with a `note` naming those `[wire]` entries
- [ ] In `parity/behaviors.toml`, rows MC30, MC31, MC32, MC33, MC34 and MC35 are `aligned` with `evidence` naming the test that shows each; MC37 is not changed

#### US-128: Match Python `re` semantics in schema patterns
**Description:** As a Rust developer whose tool schema carries a `pattern`, I want the pattern to accept and refuse what the Python SDK accepts and refuses so that a schema written for one SDK validates the same arguments in the other.

**Priority:** P1
**Size:** L
**Dependencies:** Blocked by US-092, US-095
**Dependency notes:** Blocked by US-092 (the ledger) and US-095 (the `typescript` field of `parity/differences.toml`)

**Rows and rule:** MC14, except `\N{NAME}` and conditionals, which US-129 serves and where MC14 closes, under R3(d) (Python's `re` semantics: Unicode `\w` and `\d`, and `$` that also matches before a final newline; TypeScript and the `jsonschema` crate read ASCII and anchor `$` at the end, and US-092 records the TypeScript difference). MC16 under R3(b) (Python honors `\A` and `\Z`; Rust fails every call on `\Z`). MC15 and MC17 stay aligned under R3(b): `\p{..}` keeps working although Python refuses it, and `(?i)` and `(?P<x>...)` keep working although TypeScript refuses them.

**Approach (translation, not a new engine):** translate each `pattern` value and each `patternProperties` key from Python `re` syntax into a form the `jsonschema` crate builds and fancy-regex (its engine) matches with Python's meaning, in a copy of the schema used only to validate; the schema listed to the CLI stays as written. The translator reads the pattern with Python's grammar and tracks the flags in force at each point: global flags at the start of the pattern, and scoped groups `(?flags-flags:...)`. A probe of this PRD built a validator under jsonschema 0.61.2 for every output form below and checked that it matches as stated. The table is closed: a construct it does not list keeps its meaning in both dialects and passes unchanged.

Flags (Python has seven: `a`, `i`, `L`, `m`, `s`, `u`, `x`):
- `i`: passes through, global or scoped; the crate honors `(?i)`, `(?i:...)` and `(?-i:...)` (MC17).
- `a`: within its reach, `\w`, `\d`, `\s` and `\b` take their ASCII forms (`[A-Za-z0-9_]`, `[0-9]`, `[ \t\n\r\f\x0B]`, lookarounds on the ASCII word class). With `i` also in force, each ASCII letter and letter range is written with both cases and `i` is dropped, since Python then folds ASCII letters only: `(?ai)k` refuses the Kelvin sign U+212A, which `(?i)k` accepts.
- `u`: dropped, since Unicode is Python's default for text.
- `m`: within its reach, `^` becomes `(?<![^\n])` and `$` becomes `(?![^\n])`.
- `s`: within its reach, `.` becomes `[\s\S]`; the crate ignores `(?s)` and `(?s:...)`, so the flag is never passed on.
- `x`: within its reach, whitespace outside bracket expressions and escapes, and `#` comments to the end of the line, are removed; whitespace inside a bracket expression stays, as in Python.
- `L`, and every flag group Python refuses (a global group after the start, `a` with `u` or `L`, `a`, `u` or `L` after `-`): refused, as Python refuses them.

Escapes and bracket expressions:
- `\w` becomes `[\p{L}\p{N}_]` and `\W` `[^\p{L}\p{N}_]`, the class of Python's `str.isalnum()` plus `_` (letters and every number category, not combining marks); `\d` becomes `\p{Nd}` and `\D` `\P{Nd}`.
- `\s` becomes `[\t\n\x0B\f\r\x1C-\x20\x85\xA0\u{1680}\u{2000}-\u{200A}\u{2028}\u{2029}\u{202F}\u{205F}\u{3000}]`, the class of Python's `str.isspace()`, and `\S` its complement; `\b` and `\B` become lookarounds on the `\w` class.
- Inside a bracket expression, a negated shorthand (`[\W\d]`) becomes an alternation (`(?:[^\p{L}\p{N}_]|\p{Nd})`), and `[`, `&&`, `--` and `~~` are escaped, since Python reads them literally and the crate reads nested classes and set operations.
- `\0`, octal escapes, `\a`, `\U0001F600` and `[\b]` (a backspace in Python) become `\u{...}` escapes, which the crate builds where it refuses the originals.
- `\p{..}` and `\P{..}` pass through (Python refuses them, MC15).

Anchors and `.`:
- `\A` and `^` without `m` pass through (start of text in both); `\Z` becomes `\z`; `$` without `m` becomes `(?=\n?\z)`, Python's end of text or before a final newline; `.` without `s` passes through (`[^\n]` in both).

Groups, backreferences and quantifiers:
- `(?P<name>...)` passes through; `(?P=name)` and numbered backreferences become numbered backreferences, renumbered for any group the translation adds, since the crate refuses named backreferences.
- `(?#...)` comments are removed.
- An atomic group `(?>X)` becomes a lookahead that captures `X` followed by a backreference to that capture (`(?=(X))\3` when the new group is number 3), since the crate refuses atomic groups.
- Possessive quantifiers (`*+`, `++`, `?+`, `{m,n}+`) pass through and stay possessive.
- `{,n}` becomes `{0,n}`, and a `{` that opens no quantifier becomes `\{`.
- A variable-width lookbehind passes through (Python refuses it; kept under R3(b), as `\p{..}`).
- `\N{NAME}` and conditionals pass unchanged here, so the build check keeps failing every call on them, as today, until US-129 serves them.

A refused construct makes every call an error result naming the construct and the pattern as written, as an unreadable pattern does today; the handler never runs. Only what Python itself refuses is refused: `(?L)`, misplaced global flags and incompatible flag groups.

Why not another engine: (1) jsonschema 0.61.2 checks each `pattern` when it builds a validator (`src/compiler.rs:1269-1270`) and only crate code can turn that check off (`src/options.rs:394`, `without_schema_validation` is `pub(crate)`), so overriding the `pattern` keyword with `with_keyword` (`src/compiler.rs:1779`) still fails to build; the probe shows `\Z`, `(?#...)`, `(?>...)`, conditionals, named backreferences, `\0`, `[\b]`, `(?a)` and `{,n}` all fail that check; every one of them but conditionals has a rewrite the check accepts, and US-129 takes conditionals around the check; (2) no Rust crate implements Python's `re`, and PCRE2 would add a C dependency while still differing from Python (in PCRE `\Z` also matches before a final newline, and `\w` with Unicode properties includes combining marks); (3) the differences between the two dialects are the closed set above, so a translation keeps today's engine (fancy-regex, the crate default, `src/options.rs:702-706`) and today's handling of `\p{..}`, `(?i)` and `(?P<x>...)` untouched.

**Python reference:**
- `src/claude_agent_sdk/__init__.py:630`: `jsonschema.validate(instance=arguments, schema=schemas[tool_name])`.
- `jsonschema` 4.26 `_keywords.py:218` (`pattern`) and `:22` (`patternProperties`): `re.search` with Python `re` on `str`, so `\w`, `\d`, `\s` are Unicode and `$` also matches before a final newline.
- `jsonschema` 4.26 `_format.py:416-419` (`is_regex`): `check_schema` compiles each pattern with `re.compile`, so `^\p{L}+$` raises `SchemaError` on every call (MC15), which `src/claude_agent_sdk/__init__.py:640-641` turns into an error result.
- Probe of this PRD (Python 3.15, jsonschema 4.26): `^\w+$` refuses `a` plus a combining mark and accepts `½`; `^abc$` accepts `abc\n`; `\Aabc\Z` refuses `abc\n`; `(?a:\w)` refuses `é`; `(?ai)^k$` refuses U+212A; `(?x)^[ ]$` accepts a space; `(?L)a`, `a(?i)b`, `(?au)a` and `(?<=a+)b` are refused; `(?>...)` and `a++` are accepted.

**TypeScript reference:**
- `sdk.mjs` `let o=Ui(e.inputSchema)??e.inputSchema,s=await G_(o,t);`: arguments are parsed by the zod schema, whose `.regex()` is a JavaScript `RegExp` (ASCII `\w` and `\d`, MC14); `z.fromJSONSchema` reads `\A` and `\Z` as the letters A and Z (MC16) and throws "Invalid group" on `(?P<x>a)` (MC17), per the audit probe `~/.cache/claude-sdk-rust-audit/ts/mcp/tsprobe/regex_dialect.mjs`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/mcp/tool.rs:376-392` (`Validator`, `compile`), `:651-660` (`SdkMcpTool::call`: an unbuildable schema makes every call an error result).
- jsonschema 0.61.2 in `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/jsonschema-0.61.2/`: `src/compiler.rs:1269-1270`, `:1478-1515` (`validate_schema`), `:1779-1787` (custom keywords override built-in ones), `src/options.rs:394`, `:702-733` (`with_pattern_options`); fancy-regex 0.20.2 `docs/syntax.md` (its own `\Z` and `\N` differ from Python's).
- `crates/claude-agent-rust-sdk/tests/sdk_mcp.rs:1614` (module `schema_validation`).

**Acceptance Criteria:**
- [ ] Given a raw tool whose argument `s` has `"pattern":"^\\w+$"`, when the CLI calls it with `{"s":"José"}`, then the handler runs (test in the `schema_validation` module of `tests/sdk_mcp.rs`)
- [ ] Given `"pattern":"^\\d+$"`, when called with `{"s":"١٢"}` (Arabic-Indic digits), then the handler runs
- [ ] Given `"pattern":"^\\w+$"`, when called with `{"s":"½"}`, then the handler runs, as Python counts every number category in `\w`
- [ ] Given `"pattern":"^\\w+$"`, when called with `{"s":"a\u0301"}` (a combining mark), then the call is an error result and the handler does not run, as in Python
- [ ] Given `"pattern":"\\Aabc\\Z"`, when called with `{"s":"abc"}`, then the handler runs
- [ ] Given `"pattern":"\\Aabc\\Z"`, when called with `{"s":"abc\n"}`, then the call is an error result
- [ ] Given `"pattern":"^abc$"`, when called with `{"s":"abc\n"}`, then the handler runs, as Python's `$` matches before a final newline
- [ ] Given `"patternProperties":{"^\\w+$":{}}` with `"additionalProperties":false`, when called with `{"José":1}`, then the handler runs
- [ ] Given `"pattern":"(?a)^\\w+$"`, when called with `{"s":"é"}`, then the call is an error result; called with `{"s":"abc"}`, the handler runs
- [ ] Given `"pattern":"(?ai)^k$"`, when called with `{"s":"\u212A"}` (Kelvin sign), then the call is an error result; called with `{"s":"K"}`, the handler runs
- [ ] Given `"pattern":"(?u)^\\w$"`, when called with `{"s":"é"}`, then the handler runs
- [ ] Given `"pattern":"(?x)^a b$"` called with `{"s":"ab"}`, and `"pattern":"(?x)^[ ]$"` called with `{"s":" "}`, then the handler runs both times
- [ ] Given `"pattern":"^(?s:.)$"`, when called with `{"s":"\n"}`, then the handler runs; given `"pattern":"^.$"`, the same call is an error result
- [ ] Given `"pattern":"(?m)a$"` called with `{"s":"a\nb"}`, and `"pattern":"(?m)^b"` called with the same, then the handler runs both times
- [ ] Given `"pattern":"(?L)a"`, `"a(?i)b"` or `"(?au)a"`, when the CLI calls the tool, then every call is an error result naming the refused flag group and the handler never runs
- [ ] Given `"pattern":"^(?P<n>a)(?P=n)$"`, when called with `{"s":"aa"}`, then the handler runs; called with `{"s":"ab"}`, the call is an error result
- [ ] Given `"pattern":"^(?>a+)a$"`, when called with `{"s":"aaa"}`, then the call is an error result (the atomic group gives nothing back); given `"pattern":"^(?>a+)b$"` and `{"s":"aab"}`, the handler runs
- [ ] Given `"pattern":"^[a&&b]$"`, when called with `{"s":"&"}`, then the handler runs, as Python reads `&&` literally
- [ ] Given `"pattern":"(?#note)^a{,2}$"`, when called with `{"s":"aa"}`, then the handler runs
- [ ] Given `"pattern":"^\\U0001F600$"`, when called with `{"s":"😀"}`, then the handler runs
- [ ] A unit test of the translator builds a jsonschema 0.61 validator for every output form of the table
- [ ] Given `"pattern":"^\\p{L}+$"`, when called with `{"s":"José"}`, then the handler runs (MC15 stays aligned)
- [ ] Given `"pattern":"(?i)^[a-z]+$"` called with `{"s":"ABC"}`, and `"pattern":"(?P<x>a)"` called with `{"s":"abc"}`, then the handler runs both times (MC17 stays aligned)
- [ ] Given a property `p` with `"const":{"pattern":"^\\d$"}`, when called with `{"p":{"pattern":"^\\d$"}}`, then the handler runs, and when called with `{"p":{"pattern":"^\\p{Nd}$"}}`, the call is an error result (a `pattern` key inside a value is data and is not translated)
- [ ] Given `"properties":{"pattern":{"const":"\\d"}}`, when called with `{"pattern":"\\d"}`, then the handler runs (an argument named `pattern` is not a regular expression)
- [ ] Given `"pattern":"^\\w+$"` and `{"s":"a b"}`, when the call fails validation, then the error text names `^\w+$` as written, not its translation
- [ ] Given the same tool, when the CLI sends `tools/list`, then the listed `inputSchema` holds `^\w+$` as written
- [ ] Given `"pattern":"(unclosed"`, which neither dialect reads, when the CLI calls the tool, then every call is an error result naming the pattern and the handler never runs, as today
- [ ] The rustdoc of `SdkMcpTool::raw` and the tool section of `docs/migration.md` state that patterns follow Python's `re`, and also accept `\p{..}` and variable-width lookbehind, which Python refuses
- [ ] `parity/differences.toml` has a `[behavior]` entry for `\p{..}` and variable-width lookbehind (Python fails every call, Rust serves it) with a reason citing R3(b) and `test` naming the test of the `\p{L}` criterion
- [ ] `CHANGELOG.md` has, under `## Unreleased`, a `### Changed` entry saying that a tool schema's `pattern` values and `patternProperties` keys now follow Python's `re` (Unicode `\w`, `\d` and `\s`, `$` before a final newline, `\Z`, flag groups), so a pattern written for the `jsonschema` crate's dialect may accept or refuse different arguments
- [ ] In `parity/behaviors.toml`, row MC16 is `aligned` with `evidence` naming the test of the `\A` criterion; MC14 stays `gap` with `story` US-129 and a `target` that names the `$` rule and its criterion; MC15 and MC17 keep `aligned` with `evidence` naming the tests of their criteria above

#### US-129: Serve `\N{NAME}` escapes and conditionals in schema patterns
**Description:** As a Rust developer whose tool schema pattern names a character with `\N{NAME}` or branches with a conditional `(?(1)yes|no)`, I want the tool to validate its arguments as under the Python SDK so that such a schema does not fail every call.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-128
**Dependency notes:** Blocked by US-128 (the translator this story extends)

**Rows and rule:** MC14, its last part, under R3(d) as in US-128: Python's `re` reads `\N{NAME}` as the code point named and serves conditionals; TypeScript's zod refuses a conditional when it builds the schema ("Invalid group") and reads `\N{LATIN SMALL LETTER A}` as the literal text `N{LATIN SMALL LETTER A}` (probe of this PRD, zod 4.6.7 under Node 26.14); Rust fails every call on both today. MC14 closes here.

**Approach:** two more rows of the US-128 table, and a way around the build check for the second.
- `\N{NAME}`, inside or outside a bracket expression, becomes the `\u{...}` escape of the code point it names, since fancy-regex reads `\N` as "any character but a newline". The name is looked up as Python looks it up: in any case, aliases included (`\N{line feed}` is U+000A); an unknown name, or a named sequence of several code points, is refused, as Python refuses both. The table of names is a new dependency of the `jsonschema` feature: the implementer picks the crate (`unicode_names2` is one candidate; none is in `Cargo.lock` today) and checks its current version, its license, its minimum Rust version against 1.88, and that its Unicode version matches Python 3.15's (`unicodedata.unidata_version` is 17.0.0).
- Conditionals `(?(1)yes|no)` keep their form, with the group number renumbered as US-128 renumbers groups; `(?(name)yes|no)` becomes `(?(<name>)yes|no)`, since fancy-regex reads a bare `(?(name)` as a condition that matches the text `name` (probe: under fancy-regex 0.20.2, `^(?<n>a)?(?(n)b|c)$` refuses `ab` and accepts `nb`, while `^(?<n>a)?(?(<n>)b|c)$` and `^(a)?(?(1)b|c)$` accept `ab` and `c` and refuse `b` and `ac`, as Python does). A condition that is not the number or name of a group of the pattern (`(?(a+)...)`, `(?(2)...)` with one group, `(?(DEFINE)...)`) is refused, as Python refuses it. The build check of jsonschema refuses every conditional (see "Why not another engine" in US-128) but ignores a keyword the metaschema does not define, so in the validation copy a `pattern` holding a conditional moves to a custom keyword registered with `with_keyword` (`src/options.rs:487`) under a name no schema uses, which matches the translated pattern with `fancy_regex::Regex` directly; a `patternProperties` object with a conditional key moves, with its sibling `additionalProperties`, to a second custom keyword that matches keys the same way and validates each matched value against its subschema. A failure of either keyword reads as a `pattern` failure: its text has the form jsonschema gives a `pattern` failure (`src/error.rs:1536`, `"ac" does not match "^(a)?(?(1)b|c)$"`), with the pattern as written.

A refused construct makes every call an error result naming the construct and the pattern as written, as US-128 does; the handler never runs. Only what Python itself refuses is refused: an unknown `\N{...}` name, a named sequence, and a conditional whose condition is not a group of the pattern.

**Python reference:**
- `jsonschema` 4.26 `_keywords.py:218` (`pattern`) and `:22` (`patternProperties`): `re.search` with Python `re` on `str`.
- Probe of this PRD (Python 3.15.2, jsonschema 4.26): `\N{LATIN SMALL LETTER A}` and `^(a)?(?(1)b|c)$` are accepted. With `re.compile` alone: `\N{latin small letter a}`, `\N{LINE FEED}` (an alias) and `[\N{LATIN SMALL LETTER A}]` are accepted; `\N{NO SUCH NAME}` ("undefined character name"), the named sequence `\N{LATIN CAPITAL LETTER A WITH MACRON AND GRAVE}` and `(?(a+)b|c)` ("bad character in group name") are refused; `^(?P<n>a)?(?(n)b|c)$` accepts `ab` and `c` and refuses `b`.

**TypeScript reference:**
- `sdk.mjs` `let o=Ui(e.inputSchema)??e.inputSchema,s=await G_(o,t);`: arguments are parsed by the zod schema that `z.fromJSONSchema` builds; under zod 4.6.7 (the package the audit probe `~/.cache/claude-sdk-rust-audit/ts/mcp/tsprobe/regex_dialect.mjs` loads), `^(a)?(?(1)b|c)$` throws "Invalid regular expression: ... Invalid group" and `^\N{LATIN SMALL LETTER A}$` accepts only the text `N{LATIN SMALL LETTER A}`.

**Rust starting point:**
- The translator US-128 adds to `crates/claude-agent-rust-sdk/src/mcp/tool.rs` (today `:376-392`, `Validator` and `compile`).
- jsonschema 0.61.2 in `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/jsonschema-0.61.2/`: `src/compiler.rs:1269-1270` (the build check), `src/options.rs:487` (`with_keyword`), `src/keywords/custom.rs:124` (the `Keyword` trait), `src/error.rs:1172` (`ValidationError::custom`) and `:1536` (the text of a `pattern` failure); fancy-regex 0.20.2 `docs/syntax.md`, lines 80-91 (conditionals, by number and by `<name>`).
- `crates/claude-agent-rust-sdk/tests/sdk_mcp.rs:1614` (module `schema_validation`).

**Acceptance Criteria:**
- [ ] Given `"pattern":"^\\N{LATIN SMALL LETTER A}$"`, when called with `{"s":"a"}`, then the handler runs; called with `{"s":"b"}`, the call is an error result
- [ ] Given `"pattern":"^[\\N{line feed}]$"` (an alias, in lower case, in a bracket expression), when called with `{"s":"\n"}`, then the handler runs, as in Python
- [ ] Given `"pattern":"^\\N{NO SUCH NAME}$"` or `"pattern":"^\\N{LATIN CAPITAL LETTER A WITH MACRON AND GRAVE}$"` (a named sequence), when the CLI calls the tool, then every call is an error result naming the `\N{...}` escape and the handler never runs, as Python refuses both
- [ ] Given `"pattern":"^(a)?(?(1)b|c)$"`, when called with `{"s":"ab"}` and with `{"s":"c"}`, then the handler runs both times
- [ ] Given `"pattern":"^(a)?(?(1)b|c)$"`, when called with `{"s":"ac"}`, then the call is an error result whose text has the form of a `pattern` failure naming the pattern as written (`"ac" does not match "^(a)?(?(1)b|c)$"`), and the handler does not run
- [ ] Given `"pattern":"^(?P<n>a)?(?(n)b|c)$"`, when called with `{"s":"ab"}`, then the handler runs; called with `{"s":"nb"}`, the call is an error result (the bare name names the group, not the text `n`)
- [ ] Given `"patternProperties":{"^(a)?(?(1)b|c)$":{"type":"integer"}}` with `"additionalProperties":false`, when called with `{"ab":1}`, then the handler runs; called with `{"ab":"x"}` or with `{"ac":1}`, the call is an error result
- [ ] Given `"pattern":"^(a)?(?(a+)b|c)$"` or `"pattern":"^(a)?(?(2)b|c)$"`, when the CLI calls the tool, then every call is an error result naming the condition and the handler never runs, as Python refuses a condition that is not a group of the pattern
- [ ] Given the pinned fancy-regex does not build or does not match a conditional as the fourth to seventh criteria state, then those criteria end `BLOCKED`, MC14 stays `gap` with `story` US-129, and no `parity/differences.toml` entry stands in for them
- [ ] A unit test of the translator shows that the validation copy of a schema with a conditional under `pattern` and under a `patternProperties` key builds a jsonschema 0.61 validator
- [ ] Given the tool of the fourth criterion, when the CLI sends `tools/list`, then the listed `inputSchema` holds the `pattern` as written and no custom keyword
- [ ] The rustdoc of `SdkMcpTool::raw` and the tool section of `docs/migration.md` state that `\N{NAME}` escapes and conditionals work as in Python's `re`
- [ ] `CHANGELOG.md` has, under `## Unreleased`, an `### Added` entry saying that tool schema patterns now accept `\N{NAME}` escapes and conditionals as Python's `re` does, where every call of such a tool used to fail
- [ ] In `parity/behaviors.toml`, row MC14 is `aligned`, unless a conditional criterion ended `BLOCKED`, with `evidence` naming the tests of the `\w` (José) criterion of US-128 and of the fourth criterion here

#### US-130: Validate arguments and request parameters as the references do
**Description:** As a Rust developer serving tools in process, I want a schema with an unknown dialect to work, the most relevant violation to be reported, and request parameters to be checked as Python checks them so that a tool and its error texts behave as under the Python SDK.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-128, US-129
**Dependency notes:** Blocked by US-092 (the ledger), US-128 and US-129 (all three change the validation copy of the schema in `src/mcp/tool.rs`)

**Rows and rule:** MC18 under R2 (both references validate a schema whose `$schema` they do not know). MC22 under R3(d) (Python reports one violation chosen by `jsonschema.best_match`; TypeScript reports every zod issue). MC49 under R3(d) (Python checks the parameters of a method MCP defines before it looks the method up). MC51 under R3(b) (Python lists the tools for `"cursor": null`, TypeScript and Rust refuse the request).

**Python reference:**
- `src/claude_agent_sdk/__init__.py:630-632`: `jsonschema.validate`, then `Input validation error: {e.message}`.
- `jsonschema` 4.26 `validators.py:1328-1331` (`check_schema`, then `best_match(validator.iter_errors(instance))`); `validators.py:1400-1410` (`validator_for`: a `$schema` it does not know falls back to the latest draft, 2020-12, with a `DeprecationWarning`).
- `jsonschema` 4.26 `exceptions.py:396-427` (`by_relevance`, the ranking key) and `:440-490` (`best_match`: the error with the highest key, which puts the shallowest instance path first and `anyOf` and `oneOf` below other keywords; then, while that error holds branch errors, the branch error with the lowest key, unless the two lowest tie). The port follows both functions as written.
- `mcp` 2.3.0 `mcp/server/runner.py:189-197`: a spec method's parameters are validated before the handler lookup, so bad parameters give `-32602` even for a method the server does not serve; `mcp_types/methods.py:486-501` (`validate_client_request`).
- `src/claude_agent_sdk/_internal/_mcp_compat.py:123-127`: `tools/list` and `tools/call` handlers of the Python server.
- Probe of this PRD (jsonschema 4.26): `{"a":{},"q":1}` against a nested `required` plus `additionalProperties:false` reports `Additional properties are not allowed ('q' was unexpected)`; `{}` against `required:["r"]` plus an `anyOf` reports `'r' is a required property`; `{"v":{}}` against `anyOf:[{type:string},{type:object,required:[k]}]` reports `'k' is a required property`; a `$schema` of `https://example.com/custom` validates as 2020-12.

**TypeScript reference:**
- `sdk.mjs` `function V_(e){if(e&&typeof e==="object"){if("message"in e&&typeof e.message==="string")return e.message`: the error result carries every zod issue as a JSON array (MC22, not followed).
- `sdk.mjs` `{jsonrpc:"2.0",id:e.id,error:{code:_e.MethodNotFound,message:"Method not found"}}`: an unserved method is `-32601` whatever its parameters (MC49, not followed).
- Audit probe `~/.cache/claude-sdk-rust-audit/ts/mcp/tsprobe/ts_out_nomanifest.json` `[list-cursor-null]`: `-32603` with the zod issue (MC51, not followed); `fromjsonschema.mjs` `call-oas`, `call-custom`: `z.fromJSONSchema` ignores `$schema` and the tool works (MC18).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/mcp/tool.rs:385-392` (`compile`: an unknown `$schema` fails the build, "Unknown meta-schema"), `:654-657` (`validator.validate` reports the first error found).
- `crates/claude-agent-rust-sdk/src/mcp/server.rs:193-227` (`answer`: `tools/list` refuses a non-string cursor at `:197-204`; every other method is `-32601` at `:222-226`).
- jsonschema 0.61.2 `src/error.rs:262-263` and `:322-323` (`AnyOf` and `OneOfNotValid` carry the errors of each branch as `context`), `src/validator.rs:878` (`iter_errors`).

**Acceptance Criteria:**
- [ ] Given a raw schema with `"$schema":"https://spec.openapis.org/oas/3.1/dialect/base"`, when the CLI calls the tool with valid arguments, then the handler runs
- [ ] Given `"$schema":"https://example.com/custom"` with `"required":["n"]`, when called with `{}`, then the call is an error result naming `n` (validated as draft 2020-12)
- [ ] Given `"$schema":"http://json-schema.org/draft-2020-12/schema"` (not the canonical URI) and a property `a` with `"prefixItems":[{"type":"integer"}]` and `"items":false`, when called with `{"a":[1,2]}`, then the call is an error result (read as 2020-12)
- [ ] Given `"$schema":"http://json-schema.org/draft-07/schema#"` and a property `a` with `"items":[{"type":"integer"}]` and `"additionalItems":false`, when called with `{"a":[1,2]}`, then the call is an error result (a known draft keeps its own rules, MC19 stays aligned)
- [ ] Given any of these schemas, when the CLI sends `tools/list`, then the listed schema keeps its `$schema` as written
- [ ] Given `{"properties":{"a":{"type":"object","required":["z"]}},"additionalProperties":false}`, when called with `{"a":{},"q":1}`, then the error result names `q`, not `z` (shallowest path first)
- [ ] Given `{"required":["r"],"anyOf":[{"required":["a"]},{"required":["b","c"]}]}`, when called with `{}`, then the error result names `r` (a keyword other than `anyOf` wins at the same depth)
- [ ] Given `{"properties":{"v":{"anyOf":[{"type":"string"},{"type":"object","required":["k"]}]}}}`, when called with `{"v":{}}`, then the error result names `k` (the branch whose type the value matches)
- [ ] Given an initialized native server, when the CLI sends `resources/read` with no params, `prompts/get` with `{}`, or `logging/setLevel` with `{"level":"loud"}`, then each answer is `-32602` "Invalid request parameters" with `data` `""`
- [ ] Given the same server, when the CLI sends `resources/read` with `{"uri":"file:///x"}`, then the answer is `-32601` "Method not found" with `data` `"resources/read"`
- [ ] Given the same server, when the CLI sends a method MCP does not define (`foo/bar`) with any params, then the answer is `-32601` with `data` `"foo/bar"`
- [ ] Given the same server, when the CLI sends `tools/list` with `{"cursor":null}`, then the tools are listed
- [ ] Given the same server, when the CLI sends `tools/list` with `{"cursor":5}`, then the answer is still `-32602` (MC52 stays aligned)
- [ ] `parity/differences.toml` holds no entry for these four rows, since Rust now equals Python on each
- [ ] In `parity/behaviors.toml`, rows MC18, MC22, MC49 and MC51 are `aligned` with `evidence` naming the test that shows each

#### US-131: Serve tool methods before initialize
**Description:** As a Rust developer serving tools in process, I want a tool request that reaches my server before its handshake to be answered so that the server never refuses a request the CLI sent, as a TypeScript server answers it.

**Priority:** P1
**Size:** S
**Dependencies:** Blocked by US-092, US-095, US-130
**Dependency notes:** Blocked by US-092 (the ledger), US-095 (the `typescript` field) and US-130 (both change the method dispatch of `src/mcp/server.rs`)

**Rows and rule:** MC46 under R3(b) (Python's `mcp` runner refuses a served request before `initialize` with `-32602`; TypeScript serves it). MC47 under R2 (both answer an unserved method before `initialize` with `-32601` "Method not found"; Rust keeps Python's `data`, the method name, as MC48 does after the handshake). The `//!` claim at `src/mcp/server.rs:7-9` is wrong for `mcp` 2.3.0 and is fixed.

**Python reference:**
- `src/claude_agent_sdk/_internal/sdk_mcp_bridge.py:1-9`: every method the server implements is dispatched by `mcp` itself.
- `mcp` 2.3.0 `mcp/server/runner.py:203-210`: a method without a handler is `-32601` "Method not found" with the method as `data`, whatever the handshake state; `:211-213`: a served method before the handshake is `-32602` "Invalid request parameters", `data` `""` (MC46, not followed).

**TypeScript reference:**
- `sdk.mjs` `this._requestHandlers.get(e.method)??this.fallbackRequestHandler`: a request is dispatched to its handler with no handshake gate (MC46).
- `sdk.mjs` `{jsonrpc:"2.0",id:e.id,error:{code:_e.MethodNotFound,message:"Method not found"}}`: an unserved method, before or after the handshake (MC47; TypeScript sends no `data`).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/mcp/server.rs:4-9` (the `//!` claim), `:316-322` (the `initialized` flag), `:359-364` (the gate that answers `-32602`).
- `rmcp` 3.10 reads the first message of a session as the handshake (`src/service/server.rs:571`, `ExpectedInitializeRequest` at `:78-79`), so an `sdk_rmcp` server cannot serve before `initialize`.

**Acceptance Criteria:**
- [ ] Given a native server that has received no `initialize`, when the CLI sends `tools/list`, then the answer lists the tools
- [ ] Given the same server, when the CLI sends `tools/call` for a known tool, then the handler runs and its result is the answer
- [ ] Given the same server, when the CLI sends `tools/call` whose `arguments` is a list, then the answer is `-32602` (the parameter check still applies before the handshake)
- [ ] Given the same server, when the CLI sends `resources/list`, then the answer is `-32601` "Method not found" with `data` `"resources/list"`
- [ ] Given the same server, when the CLI sends `foo/bar`, then the answer is `-32601` with `data` `"foo/bar"`
- [ ] Given a server that has answered `initialize`, when the CLI sends the same requests, then the answers equal those before the handshake
- [ ] The `//!` docs of `src/mcp/server.rs` no longer claim that `mcp` 2.x refuses requests before the handshake with `-32602`, and state the rule this story follows with its reason (R3(b))
- [ ] The `//!` docs of `src/mcp/rmcp_bridge.rs` state that an `sdk_rmcp` server reads the first message as its handshake, so it does not serve before `initialize`
- [ ] `parity/differences.toml` has a `[behavior]` entry for a served request before `initialize` (Python `-32602`, TypeScript and Rust serve it) with a reason citing R3(b) and `test` naming the test of the first criterion
- [ ] In `parity/behaviors.toml`, rows MC46 and MC47 are `aligned` with `evidence` naming the tests of the first and fourth criteria

#### US-132: Carry server-initiated messages to the CLI
**Description:** As a Rust developer who serves an `rmcp` server in process, I want the progress, logging, elicitation, sampling and roots messages my server starts to reach the CLI so that a long tool reports progress and a server can ask the client, as with a TypeScript server.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-095
**Dependency notes:** Blocked by US-092 (the ledger) and US-095 (the `typescript` field)

**Rows and rule:** MC67 under R3(b): Python drops notifications from the server, answers `ping` itself and refuses other requests with `-32601`, and says these are "not forwarded yet"; TypeScript sends each message to the CLI as an `mcp_message` control request. A native server has no way to start a message until US-168 gives its handlers a context (MC68); this story builds the outgoing path both bridges share and proves it with `sdk_rmcp`, and MC67 closes in US-168 (P2), once native handlers can start messages.

**R0(e) guard kept:** today Rust refuses a server request at once so that "the caller in the server fails at once instead of waiting" (`src/mcp/rmcp_bridge.rs:20-22`, shown by `tests/sdk_mcp_rmcp.rs::server_traffic_to_the_client_is_dropped_answered_or_refused`). Forwarding replaces the refusal, but the guard against a wait for an answer that can no longer come stays: a forwarded server request fails with a JSON-RPC error when the CLI refuses its control request, when the session closes or is replaced, or when the CLI exits. TypeScript writes the control request and awaits nothing, so its server's caller waits forever in those cases. Python never waits, because it refuses every request. Notifications have no answer and are not concerned.

**Python reference:**
- `src/claude_agent_sdk/_internal/sdk_mcp_bridge.py:198-215` (`_deliver`: a notification from the server is dropped) and `:217-245` (`_answer_server_request`: `ping` answered locally, any other request refused with `-32601` "... is not supported for SDK servers").
- `src/claude_agent_sdk/types.py:940-942`: "Requests and notifications the server sends to the client (sampling, elicitation, roots, logging, progress) are not forwarded yet", a gap rather than a choice; `src/claude_agent_sdk/__init__.py:583-584` says the same.

**TypeScript reference:**
- `sdk.mjs` `let n={type:"control_request",request_id:Oa(),request:{subtype:"mcp_message",server_name:e,message:t}}`: in `sendMcpServerMessageToCli`, a message from the server that is not the reply to a pending CLI request is written to the CLI as a control request, after the initialize request is written, and no reply is awaited.
- `claude-agent-sdk-typescript/CHANGELOG.md:149`: progress notifications from SDK MCP servers reach the CLI for calls still running.
- `claude-agent-sdk-typescript/CHANGELOG.md:20`: a tool call no longer ends early when the server sends a request of its own with the same id.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/mcp/rmcp_bridge.rs:20-22` (the `//!` saying nothing carries this traffic) and `:368-424` (`deliver`: notifications dropped, `ping` answered, other requests refused).
- `crates/claude-agent-rust-sdk/src/mcp/bridge.rs:22-54` (bridges built per session, with no handle on the control session) and `src/control/mod.rs:972-1010` (`send_control_request`, which awaits a reply).
- `crates/claude-agent-rust-sdk/tests/sdk_mcp_rmcp.rs` (mock transport, feature `rmcp`): `:323` (`server_traffic_to_the_client_is_dropped_answered_or_refused`, the test this story replaces) and `:363` (`closing_the_query_cancels_the_requests_still_running`); `src/mcp/rmcp_bridge.rs:786` (`waiter_on_a_stuck_call_is_failed_once_the_grace_period_is_up`, the closing guard of the bridge).

**Acceptance Criteria:**
- [ ] Given an `sdk_rmcp` server registered as `srv` that sends `notifications/progress` during a call, when the CLI calls the tool, then the CLI receives `{"type":"control_request","request_id":...,"request":{"subtype":"mcp_message","server_name":"srv","message":<the notification>}}` before the call's response (test in `tests/sdk_mcp_rmcp.rs`)
- [ ] Given a server that sends a `roots/list` request, when the CLI answers with an `mcp_message` holding the JSON-RPC response of the same id, then the server's request resolves with that result
- [ ] Given a server that sends `ping`, when it sends it, then the `ping` goes to the CLI as an `mcp_message` control request and is no longer answered by the SDK
- [ ] Given a server request whose JSON-RPC id equals the id of a `tools/call` the CLI has in flight, when both complete, then the tool call gets its own result and the server request gets the CLI's answer
- [ ] Given the CLI answers the control request that carries a server's `roots/list` with an error, when that answer arrives, then the server's request fails at once with a JSON-RPC error that names the refusal (R0(e))
- [ ] Given the same refusal, when the next `tools/call` arrives, then the session goes on and the call is answered
- [ ] Given an `sdk_rmcp` tool that awaits a `roots/list` request it sent and the CLI never answers, when the program closes the session, then the server's `roots/list` future resolves with an error whose message is `SDK MCP server 'srv' session closed` within `SHUTDOWN_GRACE` of the close, and the tool call ends (test with `start_paused` time, R0(e))
- [ ] Given the same pending request, when the program drops the client instead, or the transport reports that the CLI exited, then the server's future resolves with the same error within `SHUTDOWN_GRACE` (R0(e))
- [ ] Given a session that has closed, when the server sends a request afterwards, then nothing is written and the request fails at once; given a notification, nothing is written and no error reaches the program
- [ ] Given a native server, when the CLI calls its tools, then the frames written equal those before this story
- [ ] The `//!` docs of `src/mcp/rmcp_bridge.rs` and the rustdoc of `McpServerConfig::sdk_rmcp` say that messages the server starts reach the CLI as `mcp_message` control requests
- [ ] `parity/differences.toml` has a `[behavior]` entry for messages a server starts (Python drops or refuses them, TypeScript and Rust forward them) with a reason citing R3(b) and `test` naming the test of the first criterion
- [ ] `parity/differences.toml` has a `[behavior]` entry for the R0(e) guard: a forwarded server request whose answer can no longer come fails at once in Rust, while TypeScript's caller waits forever; its reason cites R0(e) and the failure it stops, and its `test` names the test of the refusal criterion
- [ ] `tests/sdk_mcp_rmcp.rs::server_traffic_to_the_client_is_dropped_answered_or_refused` is replaced by the tests of this story; in `parity/tests.toml`, `test_server_initiated_notifications_are_dropped_and_the_call_completes` (`:502`), `test_request_from_server_to_client_is_refused_at_once` (`:508`) and `test_ping_from_server_to_client_is_answered` (`:509`) name the new tests, each with a `note` naming the R3(b) entry above
- [ ] In `parity/behaviors.toml`, row MC67 stays `gap` with `story` set to US-168, and its `reason` says what is left (a native server's handlers cannot start a message until they get a context), names the tests of the first two criteria as proof of the `sdk_rmcp` path, and names the R0(e) guard kept with the test of the refusal criterion

#### US-133: Duplicate tool names and non-object schemas
**Description:** As a Rust developer porting a Python server, I want two tools with the same name and a tool whose schema is not an object to be served as the Python SDK serves them so that a server that works under Python is not refused when it is built.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Rows and rule:** MC13 under R3(b) (Python lists both tools and the last handler serves both; TypeScript throws when the server is built), unless the pinned CLI lists the name twice, so that it would send both to the API: then R0(c) keeps today's build error. The first criteria check what the CLI does. MC77 covers an argument schema that is not a dict (Python `src/claude_agent_sdk/__init__.py:445-456`): both references list `{"type":"object","properties":{}}` for it, so the listing is R2; Python hands the arguments to the handler while TypeScript fails every call, so the call follows Python under R3(b). The Rust counterpart is a raw schema that is not a JSON object (`json!("text")`, `json!(5)`), refused today. A raw JSON object whose `type` is not `object` (`{"type":"string"}`) is not MC77: Python reads such a dict as a parameter table and lists a required property named `type`, which is MC76's recorded difference (`[behavior.full-schema-detection]`); Rust keeps refusing it, as `[behavior.raw-tool-schema-type]` records. A typed tool whose arguments cannot be an object stays a build error (R4, `[behavior.typed-tool-unreadable-arguments]`).

**Python reference:**
- `src/claude_agent_sdk/__init__.py:605-618`: `tools_by_name` keeps the last tool of each name, while `wire_tools` lists every tool.
- `src/claude_agent_sdk/__init__.py:436-456` (`_build_input_schema`): a dict with a string `type` and `properties` is listed as written (`:439-444`), any other dict is read as a parameter table whose keys become required properties (`:445-453`), and any other input that is not a TypedDict is listed as `{"type": "object", "properties": {}}` (`:456`).

**TypeScript reference:**
- `sdk.mjs` `registerTool(e,t,n){if(this._registeredTools[e])throw`: a second tool of the same name throws "Tool d is already registered" (MC13, not followed).
- `sdk.mjs` `EYe={type:"object",properties:{}}`: a tool whose schema does not convert to an object is listed with this schema (MC77, R2); its calls then fail zod's parse with "expected string, received object" (audit probe `~/.cache/claude-sdk-rust-audit/ts/mcp/tsprobe/ts_out3.json` `[str-call]`, not followed).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/mcp/server.rs:114-143` (`SdkMcpServer::new`: `Error::Config` on a second name) and `:84-88` (the `# Errors` rustdoc of `create_sdk_mcp_server`).
- `crates/claude-agent-rust-sdk/src/mcp/tool.rs:693-718` (`object_schema`: `Error::Config` for a schema that is not an object or whose `type` is not `object`).
- `parity/differences.toml:320-328` (`[behavior.duplicate-tool-names]`), `:340-348` (`[behavior.full-schema-detection]`, whose `rust` text cites the next entry), `:540-548` (`[behavior.raw-tool-schema-type]`).
- `crates/claude-agent-rust-sdk/tests/sdk_mcp.rs:508` (`raw_schema_that_is_not_a_json_object_is_a_config_error`, replaced by this story), `:563` (`raw_schema_whose_type_is_not_object_is_a_config_error`, kept) and `:621` (`two_tools_with_the_same_name_are_a_config_error`); `tests/offline_cli.rs:76-103` (`handshake`, the init message of the real CLI offline) and `:155-222` (`RawSession`, which drives the CLI frame by frame below the session layer).

**Acceptance Criteria:**
- [ ] A new ignored test in `tests/offline_cli.rs` drives the CLI through `RawSession`, answers its `mcp_message` requests for an SDK server `srv` whose `tools/list` answer lists two tools named `d`, and reads how many times the pinned CLI lists `mcp__srv__d` (in its init message or its `mcp_status` answer)
- [ ] `docs/validation/duplicate-sdk-tool-names.md` records the date, the CLI version, the command, and the count observed
- [ ] Given the record shows the name listed twice, the story ends `BLOCKED` for MC13: today's build error stays, `[behavior.duplicate-tool-names]` cites R0(c) and the record as the failure it stops, and the MC13 row is `aligned` with `rule = "R0"` and `evidence` naming `tests/sdk_mcp.rs::two_tools_with_the_same_name_are_a_config_error`; the MC77 criteria below still apply
- [ ] Given the record shows the name listed once, when `create_sdk_mcp_server` gets two tools named `d`, then it returns `Ok`, `tools/list` lists both entries in their order, and `tools/call` of `d` runs the second handler
- [ ] Given the MC13 change, `[behavior.duplicate-tool-names]` is removed, the `# Errors` rustdoc of `create_sdk_mcp_server` no longer names duplicate tools, and `tests/sdk_mcp.rs::two_tools_with_the_same_name_are_a_config_error` is replaced by a test of the previous criterion
- [ ] Given `SdkMcpTool::raw("s", "", json!("text"), handler)`, when the tool is built, then it returns `Ok` and `tools/list` lists `{"type":"object","properties":{}}` for it
- [ ] Given that tool, when the CLI calls it with `{"x":1}`, then the handler receives `{"x":1}`
- [ ] Given a raw schema `json!(5)`, `json!(null)` or `json!([])`, when the tool is built, then it is listed as `{"type":"object","properties":{}}`
- [ ] Given a raw schema `{"type":"string"}` or `{"type":["string","null"]}`, when the tool is built, then it is still an `Error::Config` (`tests/sdk_mcp.rs::raw_schema_whose_type_is_not_object_is_a_config_error` keeps passing)
- [ ] Given a raw schema `{"type":"object"}`, one without `type`, or one whose `type` list holds `"object"`, when the tool is built, then it is listed as today (MC76 unchanged)
- [ ] Given `SdkMcpTool::typed::<String>`, when the server is built, then it still returns `Error::Config`
- [ ] `[behavior.raw-tool-schema-type]` is rewritten, not removed: its `python` text adds that `{"type":"string"}` is read as a parameter table with a required property named `type`, its `rust` text says that only a JSON object whose `type` is not `object` is refused while a schema that is not a JSON object is listed as `{"type":"object","properties":{}}`, and its reason and `test` stay; `tests/sdk_mcp.rs::raw_schema_that_is_not_a_json_object_is_a_config_error` is replaced by the test of the listing criterion
- [ ] `parity/differences.toml` gets no entry for MC77, since Rust now equals Python for a schema that is not a JSON object
- [ ] In `parity/behaviors.toml`, row MC77 is `aligned` with `evidence` naming the test of the listing criterion, and MC13 is `aligned` with `evidence` naming the test of the duplicate-name criterion, or `aligned` under R0 as the `BLOCKED` criterion sets it

---

### EP-030: Session listing and reading

`list_sessions`, `get_session_info`, `get_session_messages`, `get_subagent_messages` and `fold_session_summary` read what the pinned CLI writes as the CLI reads it. A listed session gets the first prompt, title, working directory and project directory the CLI would show. A message read back is shown or hidden as the CLI shows it, and keeps the fields the CLI wrote. Timestamps parse as the CLI's `Date.parse` parses them. Edge values (an mtime just under a millisecond, a non-string session id, a missing home directory) come out as both references give them. The epic closes 22 rows: SE14, SE15, SE17, SE20, SE25 to SE28, SE30, SE55, SE56, SE58, SE114, SE115, SE171, SE175 to SE177, SE188, SE203, SE204 and SE206. It also writes the `parity/differences.toml` entry that SE172 to SE174 need.

**Definition of Done:**
- In `parity/behaviors.toml`, every row this epic closes is `aligned` with `evidence` naming a test this epic adds, and SE172, SE173 and SE174 name the timestamp table test of US-139.
- Every reading where Rust now differs from Python has a `[behavior]` entry in `parity/differences.toml` whose reason cites its rule clause (R1 with the CLI evidence, R2, or R3(b)). `[behavior.timestamp-without-zone]` and `[behavior.no-home-directory]` are removed, and `[behavior.summary-created-at-typed]` is rewritten to match the code.
- `docs/validation/` holds the dated record of the CLI runtime's `Date.parse` that US-139 pins.
- Each public type or signature this epic changes has a `### Changed` entry under `## Unreleased` in `CHANGELOG.md` that says what callers must change (the PRD targets 0.4.0).

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`):
- **Folders:** `src/claude_agent_sdk/_internal/sessions.py` (lite reads, listing, messages) and `src/claude_agent_sdk/_internal/session_summary.py` (the store summary fold).

**TypeScript reference** (package `@anthropic-ai/claude-agent-sdk@0.3.335`):
- `sdk.d.ts:1225` (`listSessions`), `sdk.d.ts:957` (`getSessionInfo`), `sdk.d.ts:987` (`getSessionMessages`), `sdk.d.ts:6730-6776` (`SDKSessionInfo`), `sdk.d.ts:7507-7520` (`SessionMessage`).

**CLI evidence:** the rows under R1 follow `cli 2.1.335` (`~/.local/share/claude/versions/2.1.335`); each story quotes the substrings it relies on.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/`: `lite.rs` (head and tail reads), `disk.rs` (listing and reading), `chain.rs` (message chain and visibility), `summary.rs` (store fold), `paths.rs` (config and project directories), `timestamp.rs`, `mod.rs` (`SdkSessionInfo`, `SessionMessage`).
- Tests: `crates/claude-agent-rust-sdk/tests/sessions.rs` (its `read_in_a_process_with_config_dir` at `:958-977` runs a child test process with its own environment, the pattern for every criterion below that sets a variable), `tests/session_store_helpers.rs`.

#### US-134: Read a listed session's first prompt as the CLI does
**Description:** As a Rust developer listing sessions, I want the first prompt, the summary and the tag of a session to be what the CLI shows in `/resume` so that my session picker matches Claude Code.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Rows and rule:** SE14, SE15 and SE17 under R1 (the CLI skips any prompt that opens with a lowercase tag, shows bash mode as `! <command>`, and lists an image-only or document-only session as `Image` or `Document`). SE20 under R3(b) (Python drops a tag line written with spaces, TypeScript reads it; the CLI binary holds no spaced template, so R1 does not settle it).

**Python reference:**
- `src/claude_agent_sdk/_internal/sessions.py:52-57` (`_SKIP_FIRST_PROMPT_PATTERN`, a fixed list of generated prompts) and `:312-330` (first prompt loop: command fallback, skip, 200-character cut).
- `src/claude_agent_sdk/_internal/sessions.py:452-461`: no title, last prompt, summary or first prompt means no entry (`if not summary: return None` at `:460`).
- `src/claude_agent_sdk/_internal/sessions.py:472-478`: the tag line must start with `{"type":"tag"`.
- `src/claude_agent_sdk/_internal/session_summary.py:71` (`_fold_first_prompt`, which applies the same pattern at `:103`); `tests/test_session_summary.py:223` (`test_first_prompt_skip_pattern`).

**TypeScript reference:**
- `sdk.mjs` `pLe=/^(?:\s*<[a-z][\w-]*[\s>]`: a prompt that opens with a lowercase tag name followed by a space or `>` is skipped (SE14).
- `sdk.mjs` `` let p=i?null:/<bash-input>([\s\S]*?)<\/bash-input>/.exec(c);if(p?.[1]!==void 0)return`! ${p[1].trim()}`; ``: bash mode is returned before the skip test and the 200-character cut (SE15).
- `sdk.mjs` `if(r.includes('"type":"image"')||r.includes('"type": "image"'))return"Image";` and `return"Image";if(r.includes('"type":"document"')`: the first user line of the head that is neither a tool result nor meta and holds an image or a document gives the summary (SE17).
- `sdk.mjs` `let S=f||UR(i,"lastPrompt")||UR(i,"summary")||m||MH(c);`: that summary comes last, after the first prompt.
- `sdk.mjs` `` s=n===void 0?void 0:r===void 0?[`"type":"${n}"`]:[`"type":"${n}"`,`"type": "${n}"`] `` with `y=gh(i,"relocated","relocatedCwd")||fc(s,"cwd")||n||void 0,b=or(i,"tag")||void 0;`: the tag is read from a typed line in either spelling (SE20).
- `sdk.mjs` `function EBe(e,t){if(e.firstPromptLocked)return;`: the store fold uses the same classifier (`Os`), so SE14 and SE15 apply to `fold_session_summary` too.

**CLI evidence (R1 rows):**
- `cli 2.1.335` `/^(?:\s*<[a-z][\w-]*[\s>]|\[Request interrupted by user[^\]]*\])/,` (SE14).
- `cli 2.1.335` `` if(p?.[1]!==void 0)return`! ${p[1].trim()}` `` (SE15).
- `cli 2.1.335` `return"Image";if(` (SE17).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/lite.rs:161-178` (`is_generated_prompt`, Python's list), `:189` (`extract_first_prompt_from_head`), `:253-270` (`classify_prompt`), `:289-330` (`parse_session_info_from_lite`: summary at `:312-316`, tag at `:324-328`).
- `crates/claude-agent-rust-sdk/src/sessions/summary.rs:21` (`fold_first_prompt`).
- `crates/claude-agent-rust-sdk/tests/session_store_helpers.rs:974` (`fold_reproduces_the_python_reference`), mapped at `parity/tests.toml:753`.

**Acceptance Criteria:**
- [ ] Given a transcript whose first user prompt is `<note>hi</note> tagged prompt` and whose second is `second prompt`, when `list_sessions` reads it, then `first_prompt` is `second prompt` (test in `tests/sessions.rs`)
- [ ] Given a first prompt `  <bash-stdout>out</bash-stdout>` (leading spaces), when listed, then it is skipped
- [ ] Given a first prompt `<Note>hi</Note> x` (uppercase tag) or `<note/> x` (no space or `>` after the name), when listed, then it is kept as the first prompt
- [ ] Given a first prompt `<bash-input>ls -la</bash-input>`, when listed, then `first_prompt` is `! ls -la`
- [ ] Given a `<bash-input>` command of 300 characters, when listed, then `first_prompt` is `! ` followed by the whole command, not cut at 200
- [ ] Given a transcript whose only user content is an image block, when listed, then the session is listed with `summary` `Image` and `first_prompt` `None`
- [ ] Given a transcript whose only user content is a document block, when listed, then `summary` is `Document`
- [ ] Given a transcript whose only image sits in an `isMeta` user entry or inside a `tool_result`, when listed, then the session is not listed, as today
- [ ] Given a tail line `{"type": "tag", "tag": "spaced", "sessionId": "<id>"}`, when listed, then `tag` is `spaced`
- [ ] Given a tail whose only `"tag":` key sits in a tool input, when listed, then `tag` is `None`, as today
- [ ] Given store entries whose first prompt is `<note>hi</note>` and whose second is `second`, when `fold_session_summary` folds them, then the folded first prompt is `second`; given `<bash-input>ls</bash-input>`, it is `! ls`
- [ ] `parity/tests.toml` keeps `TestFoldSessionSummary::test_first_prompt_skip_pattern` on a passing test; if its case now differs from Python, the entry gets a `note` naming the `[behavior]` entry below
- [ ] The rustdoc of `SdkSessionInfo::first_prompt` and `SdkSessionInfo::summary` states the skip rule, bash mode, and the `Image` and `Document` summaries
- [ ] `parity/differences.toml` has a `[behavior]` entry for each of SE14, SE15, SE17 (reason R1, citing the CLI substring above) and SE20 (reason R3(b)), each with a `typescript` value equal to the Rust value and `test` naming its criterion's test
- [ ] In `parity/behaviors.toml`, rows SE14, SE15, SE17 and SE20 are `aligned` with `evidence` naming the tests of the first, fourth, sixth and ninth criteria

#### US-135: Read the working directory and title the CLI wrote
**Description:** As a Rust developer listing sessions, I want the working directory and the title of a session read from the `relocated` entries and the title sidecar the CLI writes so that a listing shows the directory and title `/resume` shows.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Rows and rule:** SE25, SE114 and SE26, all under R1: the CLI writes `relocated` entries and the `custom-title.json` sidecar, and reads them back. Python reads neither.

**Python reference:**
- `src/claude_agent_sdk/_internal/sessions.py:468` (cwd from the head only, SE25) and `:443-449` (titles from the transcript only, SE26).
- `src/claude_agent_sdk/_internal/session_summary.py:169-172`: the fold sets `cwd` once and never reads `relocated` (SE114).

**TypeScript reference:**
- `sdk.mjs` `y=gh(i,"relocated","relocatedCwd")||fc(s,"cwd")||n||void 0`: the `relocatedCwd` of the last `relocated` line of the tail, in the compact spelling, then the head `cwd` (SE25).
- `sdk.mjs` `if(a.type==="relocated"){let c=a.relocatedCwd;if(typeof c==="string"&&c)i.cwd=c}`: the fold overwrites `cwd` with a non-empty `relocatedCwd` (SE114).
- `sdk.mjs` `function t$e(e,t){return XHe(JHe(e),t,"custom-title.json")}` with `QHe=W(()=>k({customTitle:E()}))` and `hasTitleInTail:!p&&or(s.tail,"custom-title")!==void 0`: the sidecar `<project dir>/<session id>/custom-title.json` is read when the tail holds no title; `let f=or(i,"custom-title")||r||or(s,"custom-title")||or(i,"ai-title")||or(s,"ai-title")||void 0` puts it between the tail and head titles (SE26).

**CLI evidence (R1 rows):**
- `cli 2.1.335` `let F={type:"relocated",sessionId:r,relocatedCwd:R}` and `B9(o,"relocated","relocatedCwd")||jje(n,"cwd")` (SE25, SE114).
- `cli 2.1.335` `custom-title.json")` (SE26).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/lite.rs:307-323` (titles and cwd of `parse_session_info_from_lite`).
- `crates/claude-agent-rust-sdk/src/sessions/disk.rs:22` (`read_sessions_from_dir`, which knows the project directory the sidecar sits in) and `:204` (`get_session_info`).
- `crates/claude-agent-rust-sdk/src/sessions/summary.rs:78` (`fold_session_summary`; `cwd` set once in the fold loop).

**Acceptance Criteria:**
- [ ] Given a transcript whose head `cwd` is `/w/a-b` and whose tail holds `{"type":"relocated","sessionId":"<id>","relocatedCwd":"/w/a-b/sub"}`, when `list_sessions` and `get_session_info` read it, then `cwd` is `/w/a-b/sub` (test in `tests/sessions.rs`)
- [ ] Given two `relocated` lines in the tail, when listed, then the last one's `relocatedCwd` wins
- [ ] Given a `relocated` line with an empty `relocatedCwd`, or written as `{"type": "relocated", ...}`, when listed, then `cwd` is the head `cwd`
- [ ] Given store entries with `cwd` `/w/a` followed by `{"type":"relocated","relocatedCwd":"/w/x"}`, when `fold_session_summary` folds them, then `cwd` is `/w/x`; given an empty `relocatedCwd`, it stays `/w/a`
- [ ] Given `<project dir>/<id>/custom-title.json` holding `{"customTitle":"Sidecar title"}` and no title in the transcript, when listed and when read by `get_session_info`, then `custom_title` and `summary` are `Sidecar title`
- [ ] Given that sidecar and a `custom-title` entry `Tail title` in the tail, when listed, then `custom_title` is `Tail title`
- [ ] Given that sidecar and a `custom-title` entry `Head title` only in the head, when listed, then `custom_title` is `Sidecar title`
- [ ] Given a sidecar that is not JSON, whose `customTitle` is not a string, or whose title is blank, when listed, then the sidecar is ignored and no error is returned
- [ ] The rustdoc of `SdkSessionInfo::cwd` and `SdkSessionInfo::custom_title` states the `relocated` and sidecar rules
- [ ] `parity/differences.toml` has a `[behavior]` entry for each of SE25, SE114 and SE26 (Python ignores what the CLI wrote), each with reason R1 citing the CLI substring above, a `typescript` value equal to the Rust value, and `test` naming its criterion's test
- [ ] In `parity/behaviors.toml`, rows SE25, SE114 and SE26 are `aligned` with `evidence` naming the tests of the first, fourth and fifth criteria

#### US-136: List the sessions and project directories the CLI lists
**Description:** As a Rust developer listing sessions, I want sessions marked `continued-in`, sessions filed under a colliding project name, and the project directory override handled as the CLI handles them so that a listing holds the sessions `/resume` holds, found where the CLI wrote them.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Rows and rule:** SE27, SE28 and SE206, all under R1: the CLI writes `continued-in` entries, filters sessions whose recorded directory collides with the listed one, and writes under `CLAUDE_CODE_PROJECT_DIR_NAME`. Python does none of these.

**Python reference:**
- `src/claude_agent_sdk/_internal/sessions.py:579` (`_list_sessions_for_project`: every transcript of the directory is listed, SE27 and SE28).
- `src/claude_agent_sdk/_internal/sessions.py:122-127`: the project directory comes from the config directory and the sanitized path only (SE206).

**TypeScript reference:**
- `sdk.mjs` `function aG(e){let t=Er(e);if(!t.includes(sG))return;` and `function u$e(e){let t=c$e().safeParse(e);if(t.success)return t.data.isApiErrorMessage!==!0&&typeof t.data.message?.stop_reason==="string";`: the last `continued-in` line of the tail counts unless a later assistant line with a string `stop_reason` (not an API error) or a later user line that yields a prompt follows it; `if(i.continuedIn!==void 0&&await lG(e.filePath,i.continuedIn,n))return null;` with `var jp='"parentUuid":'` hides the session when the target transcript sits in the same directory and holds a `"parentUuid":` entry (SE27).
- `sdk.mjs` `if(d!==void 0&&e.projectPath!==void 0&&!BH(d,e.ownWorktrees,HR())&&await $H(d,e.projectPath,HR(),UU,Bp(n)))return null;` with `function AH(e,t,n){let r=Ze(e),o=Ze(t),s=(i)=>n?i.toLowerCase():i;if(s(Ha(r))!==s(Ha(o)))return!1;return dh(r,n)!==dh(o,n)}`: in a one-project listing, a session whose recorded cwd is outside the project's worktrees, resolves to an existing directory, sanitizes to the same name and is another path, is left out; case is folded on Windows and macOS (SE28).
- `sdk.mjs` `ww=wU(()=>Sd()||hg()?Cw(OU()):void 0,Vre)` with `Wre=/^[A-Za-z0-9_-]{1,64}$/,Gre=/^(?:con|prn|aux|nul|com[0-9]|lpt[0-9])$/i;` and `function Mr(e){return ww()??$a(e)}`: when `CLAUDE_CONFIG_DIR` is set, a valid `CLAUDE_CODE_PROJECT_DIR_NAME` names the project directory of every path; `let s=$R(e);if(s!==void 0){let p=io(n,s);` makes readers also look under the sanitized name (SE206).

**CLI evidence (R1 rows):**
- `cli 2.1.335` `function mJl(e,t){return{type:"continued-in"` and `var j='"type":"continued-in"'` (SE27).
- `cli 2.1.335` `Session ${e.sessionId} filtered from /resume: recorded cwd is a different directory with the same project slug` (SE28).
- `cli 2.1.335` `var Mgt=_(()=>D0e()||N0e()?jll(p()):void 0,C);` and `T=/^(?:con|prn|aux|nul|com[0-9]|lpt[0-9])$/i;function jll(e)` (SE206).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/disk.rs:22` (`read_sessions_from_dir`), `:75-103` (`list_sessions_for_project`, with the worktree paths), `:204` (`get_session_info`).
- `crates/claude-agent-rust-sdk/src/sessions/paths.rs:114-122` (`projects_dir`), `:213-246` (`find_project_dirs_in`), `:356` (`worktree_paths`).
- `crates/claude-agent-rust-sdk/tests/sessions.rs:494-598` (worktree listing tests), `:942-977` (child test process with its own environment).

**Acceptance Criteria:**
- [ ] Given session A whose tail ends with `{"type":"continued-in","continuedInSessionId":"<B>"}` and a transcript `<B>.jsonl` in the same directory holding a `"parentUuid":` entry, when `list_sessions` lists the project, then A is absent, and `get_session_info(A)` still returns it (test in `tests/sessions.rs`)
- [ ] Given the same A where `<B>.jsonl` is missing or holds no `"parentUuid":`, when listed, then A is listed
- [ ] Given the same A with a later user prompt, or a later assistant message whose `stop_reason` is a string, after the `continued-in` line, when listed, then A is listed
- [ ] Given a `continuedInSessionId` that is not a UUID, when listed, then A is listed
- [ ] Given existing directories `/w/a-b` and `/w/a/b`, and a session filed under the project name of both whose cwd is `/w/a/b`, when `list_sessions` lists `/w/a-b`, then the session is absent
- [ ] Given the same session, when listing every project or calling `get_session_info`, then it is present
- [ ] Given a recorded cwd that does not exist on disk, or one inside a worktree of the listed project, when the project is listed, then the session is listed
- [ ] Given recorded and listed paths that differ only in case, when listed on Windows or macOS, then they count as the same path (test gated with `cfg`)
- [ ] Given `CLAUDE_CONFIG_DIR` set and `CLAUDE_CODE_PROJECT_DIR_NAME=shared_dir`, with a transcript under `projects/shared_dir/`, when a child test process lists `/any/path` and reads that session's info and messages, then the session is found each time
- [ ] Given the same variables and a transcript under the sanitized name of `/any/path`, when listed, then it is listed too
- [ ] Given `CLAUDE_CODE_PROJECT_DIR_NAME` set to `con`, `a/b` or 65 characters, or set while `CLAUDE_CONFIG_DIR` is not, when listed, then the variable is ignored
- [ ] The rustdoc of `list_sessions` and `get_session_info` states the `continued-in`, colliding-name and directory-override rules
- [ ] `parity/differences.toml` has a `[behavior]` entry for each of SE27, SE28 and SE206 (Python ignores what the CLI wrote), each with reason R1 citing the CLI substring above, a `typescript` value equal to the Rust value, and `test` naming its criterion's test
- [ ] In `parity/behaviors.toml`, rows SE27, SE28 and SE206 are `aligned` with `evidence` naming the tests of the first, fifth and ninth criteria

#### US-137: Show and annotate messages as the CLI does
**Description:** As a Rust developer reading a past session, I want `get_session_messages` to show the messages the CLI transcript shows, with the fields the CLI wrote, so that a replay or an audit of a session matches what the user saw.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Rows and rule:** SE55 under R1 (meta entries from channels and observers are CLI messages). SE56 under R1 (an assistant entry that closes a quiet turn with no text is a marker the CLI writes). SE203 under R3(b) (TypeScript keeps the timestamp, flags and `toolDenialUnanswered` the CLI wrote; Python drops them). `tool_result_meta` and `names_plan_file` stay out: TypeScript computes them from the entry's content, which reaches the application unchanged, and US-092 records them as one `excluded` `[features]` row.

**Python reference:**
- `src/claude_agent_sdk/_internal/sessions.py:1248-1261` (`_is_visible_message`: every `isMeta` entry hidden at `:1253`, no quiet-turn rule).
- `src/claude_agent_sdk/_internal/sessions.py:1264-1281` (`_to_session_message`: type, uuid, session id, message and the two parent ids only).

**TypeScript reference:**
- `sdk.mjs` `function HW(e,t){if(e.type==="user"||e.type==="assistant");` with `if(e.isMeta&&!VT(e.origin??void 0))return!1` and `function PUe(e,{udsInboxEnabled:t}){if(e?.kind==="channel")return!0;`: a meta entry is shown when its origin kind is `channel`, `observer`, `observer-activity`, `slack-ping`, `voice-call` or `peer` (SE55).
- `sdk.mjs` `function Uj(e){let{type:t,closesQuietTurn:n,message:r}=e;`, `return o===""||o===FN}` and `var FN="No response requested.";`: an assistant entry with `closesQuietTurn: true` whose content is an array of exactly one text block holding `""` or `No response requested.` is hidden (SE56).
- `sdk.mjs` `return{type:e.type,uuid:e.uuid,session_id:e.sessionId,message:e.message,` through `dLocalCommand:!0,...e.noCommandRan===!0&&{noCommandRan:!0}},timestamp:e.timestamp,...r&&{origin:r}}}`: the message carries `interruptedByShutdown`, `isCompactSummary`, `is_meta`, `isQueuedCommand`, `resultEndsInWaitingNote`, `isCompletedLocalCommand`, `noCommandRan`, `timestamp` and `origin` (SE203), next to the two computed fields left out.
- `sdk.mjs` `function PR(e){if(e?.kind!=="task-notification")return e;` with `nLe=/^[A-Za-z0-9_.:-]{1,128}$/`: a `task-notification` origin keeps `kind`, `subkind`, `fireReason` and `producer` when present, `runId` when it matches that pattern, and `taskKind` only when it is `mcp-task`; any other origin is kept as written.
- `sdk.mjs` `o=n$(e.toolDenialUnanswered)` with `...o!==void 0&&{toolDenialUnanswered:o}`, `function n$(e){return qLe.find((t)=>t===e)}` and `var qLe=["stream-closed"]`: the CLI's `toolDenialUnanswered` is kept only when it is a known value, today `stream-closed` (SE203).
- `claude-agent-sdk-typescript/CHANGELOG.md:449`: `getSessionMessages()` returns the messages from other agents, sessions and channels that the CLI transcript shows.

**CLI evidence (R1 rows):**
- `cli 2.1.335` `if(e?.kind==="channel")return!0;if(e?.kind==="observer")return!0;` (SE55).
- `cli 2.1.335` `function Fx(e){let{type:n,closesQuietTurn:r,message:a}=e;` and `var sP="No response requested."` (SE56).
- `cli 2.1.335` `toolDenialUnanswered:hco(Ds)`: the CLI writes `stream-closed` on an entry whose tool denial came from a permission stream that closed before answering (SE203; R3(b), cited to show the CLI writes the key).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/chain.rs:414-419` (`is_visible_message`), `:421-438` (`to_session_message`).
- `crates/claude-agent-rust-sdk/src/sessions/mod.rs:170-191` (`SessionMessage`, `#[non_exhaustive]`, no field for extra keys).
- `crates/claude-agent-rust-sdk/src/sessions/disk.rs:261` (`get_session_messages`), `:376` (`get_subagent_messages`).

**Acceptance Criteria:**
- [ ] Given a user entry with `"isMeta":true` and `"origin":{"kind":"channel"}`, when `get_session_messages` reads the transcript, then the entry is returned (test in `tests/sessions.rs`); the same holds for the kinds `observer`, `observer-activity`, `slack-ping`, `voice-call` and `peer`
- [ ] Given a meta entry with no origin, or with the origin kind `task-notification`, when read, then it is hidden
- [ ] Given a sidechain or team entry with a `channel` origin, when read, then it is hidden
- [ ] Given an assistant entry with `"closesQuietTurn":true` and content `[{"type":"text","text":"No response requested."}]`, or the same with text `""`, when read, then it is hidden
- [ ] Given `closesQuietTurn` with two blocks, with other text, with string content, or with `closesQuietTurn` missing, when read, then the entry is returned
- [ ] `SessionMessage` has a public `extra: Map<String, Value>`, flattened in its serde form, so an unknown key deserialized into it is kept
- [ ] Given an entry with `timestamp` and an origin of kind `channel`, when read, then `extra` holds `timestamp` and `origin` as written
- [ ] Given an origin of kind `task-notification` with `subkind`, `fireReason`, `producer`, `runId` `"run-1"`, `taskKind` `"mcp-task"` and a key `other`, when read, then `extra.origin` holds `kind` and those five keys and not `other`; given a `runId` with a space or a `taskKind` other than `mcp-task`, that key is left out
- [ ] Given an entry with `isCompactSummary`, `isQueuedCommand`, `interruptedByShutdown`, `resultEndsInWaitingNote` or `isCompletedLocalCommand` (with `noCommandRan`) set to `true`, when read, then `extra` holds that key with `true`, and `is_meta: true` for a compact summary or a shown meta entry
- [ ] Given those flags set to anything other than `true` (`"yes"`, `1`), when read, then `extra` holds none of them
- [ ] Given an entry with `"toolDenialUnanswered":"stream-closed"`, when read, then `extra` holds `toolDenialUnanswered` with `stream-closed`
- [ ] Given an entry whose `toolDenialUnanswered` is another string (`"timeout"`) or not a string (`true`), when read, then `extra` holds no `toolDenialUnanswered`, as TypeScript's `n$` drops it
- [ ] Given a subagent transcript with the same entries, when `get_subagent_messages` reads it, then the same visibility rules and `extra` keys apply
- [ ] The rustdoc of `get_session_messages` and `SessionMessage` names the visibility rules and the keys of `extra`
- [ ] `parity/differences.toml` has a `[behavior]` entry for each of SE55 and SE56 (reason R1 with the CLI substring above) and SE203 (reason R3(b)), each with a `typescript` value equal to the Rust value and `test` naming its criterion's test
- [ ] In `parity/behaviors.toml`, rows SE55, SE56 and SE203 are `aligned` with `evidence` naming the tests of the first, fourth and ninth criteria

#### US-138: Return queued prompts and voice-call turns as user messages
**Description:** As a Rust developer reading a past session, I want a prompt the user queued while Claude worked, and a voice-call turn, to come back as user messages where Claude read them so that the conversation I read back holds every prompt the CLI delivered.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-094, US-137
**Dependency notes:** Blocked by US-092 (the ledger), US-094 (the pinned TypeScript package, used to record expected outputs) and US-137 (the visibility rules and the `extra` field the new messages carry)

**Rows and rule:** SE204 under R1: the CLI writes queued prompts as `queued_command` attachments and voice-call turns as `voice_call_talk` system entries, and its transcript view shows both as user prompts.

**Python reference:**
- No counterpart: `src/claude_agent_sdk/_internal/sessions.py:1248-1261` reads only `user` and `assistant` entries.

**TypeScript reference:**
- `sdk.mjs` `function qd(e){if(!K(e)||e.type!=="system"||e.subtype!=="voice_call_talk")return e;`: a `voice_call_talk` entry with string content and a `voice-call` origin becomes a user message (its `blocks` when they are an array, else its content), or a `queued_command` attachment when it has a `fold` with a `command`.
- `sdk.mjs` `function Rk(e,{keepMeta:t,trailingIds:n,delivered:r}){` with `function PHe(e,t){let n=[],r;for(let o=e.length-1;o>=0;o--){` and `function NHe(e,t,n,r){if(!t||e.type!=="attachment"||!Ne(e.attachment))return e;`: a `queued_command` attachment becomes a user message when a reply follows it before the next prompt, when a delivery marker names it, or when it trails the chain; a meta one needs a shown origin unless meta is kept.
- `sdk.mjs` `c=c_(Rk(i,{keepMeta:!0}).filter((d)=>d.type==="user"||d.type==="assistant"))`: subagent messages keep meta queued commands.
- `claude-agent-sdk-typescript/CHANGELOG.md:533` and `:524` (a queued message comes back where Claude read it), `:437` (a queued message when the process stopped before the reply, or when another prompt followed with no reply between), `:152` (a queued prompt right after a compaction summary).

**CLI evidence (R1 row):**
- `cli 2.1.335` `function Zcr(e){if(!k(e)||e.type!=="system"||e.subtype!=="voice_call_talk")return e;` and `attachment:{...l,type:"queued_command",prompt:u,origin:d}}}`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/chain.rs:414-438` (only `user` and `assistant` entries become messages).
- `crates/claude-agent-rust-sdk/src/sessions/disk.rs:261` (`get_session_messages`), `:376` (`get_subagent_messages`).

**Acceptance Criteria:**
- [ ] Given a `system` entry with subtype `voice_call_talk`, string `content`, a `voice-call` origin and no `fold`, when `get_session_messages` reads the transcript, then a user message with that content is returned at its place (test in `tests/sessions.rs`)
- [ ] Given a `voice_call_talk` entry whose origin is not `voice-call`, or whose content is not a string, when read, then nothing is returned for it
- [ ] Given a `voice_call_talk` entry with a `fold` holding a `command`, when read, then it is treated as the `queued_command` attachment it folds into
- [ ] Given a `queued_command` attachment followed by an assistant reply, when read, then a user message holding its prompt is returned where the reply read it
- [ ] Given a `queued_command` attachment with `isMeta` and no shown origin, when `get_session_messages` reads it, then nothing is returned for it; when `get_subagent_messages` reads the same entry in a subagent transcript, then it is returned
- [ ] Given an attachment of another type, when read, then nothing is returned for it, as today
- [ ] Given fixture transcripts covering `claude-agent-sdk-typescript/CHANGELOG.md:152`, `:437`, `:524` and `:533`, when `get_session_messages` and `get_subagent_messages` read them, then the result equals the output of `getSessionMessages` and `getSubagentMessages` from the pinned TypeScript package, recorded next to the fixtures with the command that produced it
- [ ] The rustdoc of `get_session_messages` states that queued prompts and voice-call turns come back as user messages
- [ ] `parity/differences.toml` has a `[behavior]` entry for SE204 (Python returns neither) with reason R1 citing the CLI substrings above, a `typescript` value equal to the Rust value, and `test` naming the fixture test
- [ ] In `parity/behaviors.toml`, row SE204 is `aligned` with `evidence` naming the fixture test

#### US-139: Parse timestamps as the CLI does
**Description:** As a Rust developer listing sessions, I want `created_at` to be the instant the CLI reads from a transcript, and a stored `created_at` to keep its value, so that sessions sort and display the same in my program and in Claude Code.

**Priority:** P1
**Size:** L
**Dependencies:** Blocked by US-092

**Rows and rule:** SE171 under R2 (a date-time without a zone is local time for Python, TypeScript and the CLI's `Date.parse`). SE176 under R2 (`T24:00:00` is the next midnight). SE175 and SE177 under R1 (`Date.parse` refuses `,5` fractions and `-05` offsets, and rolls `2025-02-29` over to March 1). SE115 under R3(b) (Python passes a stored float through). SE172, SE173 and SE174 are already aligned under R1; this story writes their `parity/differences.toml` entry, which no other story owns.

**The record comes first.** The pinned CLI runs on Bun's JavaScriptCore (`cli 2.1.335` `Bun v1.4.6 (669df7a60)`), and the audit probed V8. The story first writes a dated record of `Date.parse` under Bun 1.4.6 for the 22 audit cases (`~/.cache/claude-sdk-rust-audit/ts/sessions/probe/ts_cases_plus.txt`) and the nine cases of the criteria below, with `TZ=Europe/Paris` and `TZ=UTC`. Every case below is pinned to that record; a case the record contradicts follows the record (R1), and a case the record cannot settle is written as an assumption in the ledger `reason`. Probe of this PRD: Bun 1.4.4 (JavaScriptCore) and Node 26.14 (V8) agree on all 31 cases in both zones, so the frame's assumption A4 holds on that evidence.

**Approach for local time:** read the zone offset of the machine at the given local time, as Python's `datetime.timestamp()` and `Date.parse` do: either through the operating system (`mktime` through `libc` in `src/process/sys.rs`, the only module allowed `unsafe`, and the Windows time-zone API), or through a new dependency such as `jiff`. The story names the choice and its reason in the `//!` docs of `src/sessions/timestamp.rs`. In a gap or an overlap, all three references give the same instant (criteria below).

**Python reference:**
- `src/claude_agent_sdk/_internal/sessions.py:484-498` (the lite `created_at`: `datetime.fromisoformat(...).timestamp()`, local time without a zone).
- `src/claude_agent_sdk/_internal/session_summary.py:39-47` (`_iso_to_epoch_ms`, the same parse in the store fold) and `:231` (`created_at=data.get("created_at")`, a stored value passed through).
- `tests/test_sessions.py:1843` (`test_created_at_none_on_invalid_format`) and `:1864` (`test_created_at_without_z_suffix`), mapped at `parity/tests.toml:864-865`.

**TypeScript reference:**
- `sdk.mjs` `let C=Date.parse(g);if(!Number.isNaN(C))h=C` (listing) and `function yBe(e){if(typeof e!=="string")return;let t=Date.parse(e);return Number.isNaN(t)?void 0:t}` (store fold).
- `sdk.mjs` `function SBe(e){return typeof e==="number"?e:void 0}`: a stored `created_at` that is a number passes through, float included (SE115).
- `sdk.d.ts:6770` (`createdAt?: number`).

**CLI evidence (R1 rows):**
- `cli 2.1.335` `p=jje(n,"timestamp"),w;if(p){let y=Date.parse(p);if(!Number.isNaN(y))w=y}` (the CLI reads `createdAt` with `Date.parse`).
- `cli 2.1.335` `Bun v1.4.6 (669df7a60)` (its runtime).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/timestamp.rs:7-67` (`parse_iso_millis`: UTC without a zone, accepts `,` fractions and `±HH`, refuses `24:00` and days past the month end at `:89`), tests at `:161`, `:186`, `:198`.
- `crates/claude-agent-rust-sdk/src/sessions/lite.rs:329-330` and `src/sessions/summary.rs:94-102` (both callers), `src/sessions/summary.rs:173` and `:177-190` (`created_at_millis` cuts a float).
- `crates/claude-agent-rust-sdk/src/sessions/mod.rs:108-134` (`SdkSessionInfo`, which derives `Eq`; `created_at: Option<i64>` at `:133`).
- `parity/differences.toml:520-528` (`[behavior.timestamp-without-zone]`), `:910-918` (`[behavior.summary-created-at-typed]`).

**Acceptance Criteria:**
- [ ] `docs/validation/date-parse-cli-runtime.md` records the date, the Bun version and revision, the command, and the value of `Date.parse` for each case in both zones
- [ ] Given the Bun 1.4.6 runtime cannot be obtained, the record uses the closest Bun release and says so, and the ledger `reason` of SE175 and SE177 names that version as the assumption
- [ ] A table-driven unit test in `src/sessions/timestamp.rs` checks the parser against every case of the record, with the zone offset injected
- [ ] Given `TZ=Europe/Paris` and a transcript whose first timestamp is `2025-01-01T00:00:00`, when a child test process lists it, then `created_at` is `1735686000000`, and with `TZ=UTC` it is `1735689600000` (test gated to Unix)
- [ ] Given `TZ=Europe/Paris`, when the timestamps are `2025-07-01T00:00:00`, `2025-03-30T02:30:00` (in the spring gap) and `2025-10-26T02:30:00` (in the autumn overlap), then `created_at` is `1751320800000`, `1743298200000` and `1761438600000`
- [ ] Given `2025-01-01` (a date alone), when listed in any zone, then `created_at` is `1735689600000` (SE172 stays aligned)
- [ ] Given `2025-01-01T24:00:00Z`, when listed, then `created_at` is `1735776000000`; given `2025-01-01T24:30:00Z`, it is `None`
- [ ] Given `2025-02-29T00:00:00Z` and `2025-04-31T00:00:00Z`, when listed, then `created_at` is `1740787200000` and `1746057600000`; given `2025-02-32T00:00:00Z` or `2025-13-01T00:00:00Z`, it is `None`
- [ ] Given `2025-01-01T00:00:00,5Z` or `2025-01-01T00:00:00-05`, when listed, then `created_at` is `None`
- [ ] Given store entries with those timestamps, when `fold_session_summary` folds them, then the folded `created_at` equals the listing's
- [ ] `SdkSessionInfo::created_at` becomes `Option<serde_json::Number>`, which keeps `Eq` and writes an integer as an integer; given a store summary whose `created_at` is `1735689600000.5`, when its info is read, then `created_at` is that float, and given `1735689600000`, it is that integer
- [ ] Given a store summary whose `created_at` is a string, when its info is read, then `created_at` is `None` (a string cannot fill the field, R4)
- [ ] `CHANGELOG.md` has, under `## Unreleased`, a `### Changed` entry saying that `SdkSessionInfo::created_at` is now `Option<serde_json::Number>`, so callers read it with `as_i64()` or `as_f64()` instead of using an `i64`, and that a timestamp without a zone is now read in the machine's local time
- [ ] `[behavior.timestamp-without-zone]` is removed; `[behavior.summary-created-at-typed]` is rewritten to cover strings only, with its `test` naming the test of the string criterion
- [ ] `parity/differences.toml` has a `[behavior]` entry for the cases where the CLI's `Date.parse` and Python's `fromisoformat` disagree (a date alone, lowercase `t` and `z`, `+05:30:15`, basic and week forms, `T12`, `,5` fractions, `-05`, day rollover), with reason R1 citing the CLI substring and the record, a `typescript` value equal to the Rust value, and `test` naming the table test
- [ ] In `parity/behaviors.toml`, rows SE171, SE175, SE176, SE177 and SE115 are `aligned`, and SE172, SE173 and SE174 keep `aligned`, each with `evidence` naming the table test or the child-process test, and the `reason` of any case the record left unsettled names the assumption

#### US-140: Edge values: mtime rounding, non-string ids, no home directory
**Description:** As a Rust developer reading sessions, I want edge values to come out as both references give them so that the same transcript and the same machine give the same results in every SDK.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-094, US-137
**Dependency notes:** Blocked by US-092 (the ledger), US-094 (the pinned TypeScript package, for the SE188 probe) and US-137 (the story that adds the `extra` field of `SessionMessage`)

**Rows and rule:** SE30 and SE58 under R2: both references round an mtime from its floating-point value and return a non-string session id as written. SE188 has one target whatever the probe finds: fail when neither `CLAUDE_CONFIG_DIR` nor the home directory is known, as Python does (`src/claude_agent_sdk/_internal/sessions.py:127`). The TypeScript side is inferred from Node's contract, not probed (frame assumption A7), so the story probes it first, and the probe decides only the rule label: R2 if TypeScript throws, R3(d) if it does not, with what TypeScript does recorded in the row's `typescript` field and `reason`.

**Python reference:**
- `src/claude_agent_sdk/_internal/sessions.py:362`: `mtime = int(stat.st_mtime * 1000)`, from the float of seconds, so `1764000180.242999937` s gives `1764000180243` (SE30).
- `src/claude_agent_sdk/_internal/sessions.py:1277`: `session_id=entry.get("sessionId", "")`, the value as written (SE58).
- `src/claude_agent_sdk/_internal/sessions.py:127`: `Path.home()` raises `RuntimeError` when the home directory cannot be found (SE188).

**TypeScript reference:**
- `sdk.mjs` `mtime:f.mtime.getTime(),projectPath:n,ownWorktrees:s}`: the `Date` Node builds from the float `mtimeMs` (SE30).
- `sdk.mjs` `return{type:e.type,uuid:e.uuid,session_id:e.sessionId,message:e.message,` (SE58).
- `sdk.mjs` `Bt=wU(()=>(Sd()??Kre(jre(),".claude")).normalize("NFC"),Sd);` with `import{homedir as jre}from"os"`: Node's `os.homedir()` throws when neither `HOME` nor the user database gives a directory (SE188; inferred from Node's documented behavior, not probed).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/lite.rs:52-58` (`as_millis` truncates).
- `crates/claude-agent-rust-sdk/src/sessions/chain.rs:433` (a non-string id becomes `""`).
- `crates/claude-agent-rust-sdk/src/sessions/paths.rs:85-102` (`config_home_dir` is `None`), `src/sessions/disk.rs:143`, `:204`, `:261`, `:352`, `:376` (the five reading functions return values, not `Result`), `src/sessions/mutations.rs:184`, `:212`, `:239`, `:500` (mutations fail with `SessionNotFound`).
- `parity/differences.toml:760-768` (`[behavior.no-home-directory]`, whose reason is the API shape, which R4 leaves out of the score).

**Acceptance Criteria:**
- [ ] A probe script runs `listSessions()` of the pinned TypeScript package under Node with `HOME` and `CLAUDE_CONFIG_DIR` unset, as a user id with no entry in the user database (on Linux, `unshare --user --map-user=<an unused id>`), and `docs/validation/ts-no-home-directory.md` records the date, the Node and package versions, the command, and whether the call threw and with what error
- [ ] Given the record shows that TypeScript does not throw, row SE188 of `parity/behaviors.toml` has `rule = "R3d"`, a `typescript` field stating what TypeScript returns, and a `reason` citing the record; the SE188 criteria below apply unchanged
- [ ] Given the record shows that TypeScript throws, row SE188 has `rule = "R2"` and a `reason` citing the record
- [ ] Given a modification time of `1764000180` s and `242999937` ns, when the conversion in `src/sessions/lite.rs` runs, then it gives `1764000180243`; given `999999999` ns, `1764000181000`; given `242000000` ns, `1764000180242` (unit test)
- [ ] Given a transcript whose mtime is set to `1764000180.242999937` s, when `list_sessions` reads it on Linux, then `last_modified` is `1764000180243` (test gated to Linux, whose file systems keep nanoseconds)
- [ ] Given an entry whose `sessionId` is `5`, when `get_session_messages` reads it, then `session_id` is `""` and `extra["sessionId"]` is `5`
- [ ] Given an entry whose `sessionId` is a string, when read, then `extra` holds no `sessionId`
- [ ] Whatever the record shows, `list_sessions`, `get_session_info`, `get_session_messages`, `list_subagents` and `get_subagent_messages` return `Result`
- [ ] Given neither `CLAUDE_CONFIG_DIR` nor a home directory, when each of the five functions runs with a valid session id, then it returns an error whose `kind()` is `ErrorKind::Io` (unit test with the home injected, since no test process can lose its user database entry)
- [ ] Given the same environment, when the error is returned, then its `io_kind()` is `Some(std::io::ErrorKind::NotFound)`
- [ ] Given the same environment, when the error is returned, then its message names the home directory and `CLAUDE_CONFIG_DIR`
- [ ] Given the same environment, when `rename_session`, `tag_session`, `delete_session` or `fork_session` runs, then it fails with that error, not `SessionNotFound`
- [ ] Given `CLAUDE_CONFIG_DIR` set to a directory that does not exist, when the reading functions run, then they return `Ok` with nothing found, as today (`tests/sessions.rs::a_config_dir_that_does_not_exist_gives_empty_results`)
- [ ] Given an id that is not a UUID, when `get_session_messages` runs without a home directory, then it returns `Ok` and an empty list, as Python checks the id first
- [ ] The examples, `README.md`, `docs/migration.md` and the rustdoc of the five functions use the new signatures
- [ ] `CHANGELOG.md` has, under `## Unreleased`, a `### Changed` entry saying that `list_sessions`, `get_session_info`, `get_session_messages`, `list_subagents` and `get_subagent_messages` now return `Result`, so callers add `?` or handle the error (`ErrorKind::Io` when no home directory and no `CLAUDE_CONFIG_DIR` are found), and that the mutations then fail with that error instead of `SessionNotFound`
- [ ] `[behavior.no-home-directory]` is removed from `parity/differences.toml`
- [ ] In `parity/behaviors.toml`, rows SE30 and SE58 are `aligned` with `evidence` naming the tests of the fourth and sixth criteria, and SE188 is `aligned`, under the rule the second or third criterion set, with `evidence` naming the test of the ninth criterion

---

### EP-031: Session writes and stores

Every file the crate writes for a session, and every entry it hands to a `SessionStore`, matches what the rule selects: the CLI 2.1.335 format for forks and deletes (R1) with the fields Python clears on forked entries (R3(b)), the TypeScript SDK 0.3.335 where Python says it mirrors it (import and resume, R3(a)), and the behavior both references share for the transcript mirror (R2). The two mirror and store guards that both references lack stay as they are (US-093 records them under R0). The conformance suite the crate ships for store adapters gains four checks of the TypeScript suite that it lacks; the fifth, an empty append on a key never written, fails on every reference in-memory store and stays out.

**Definition of Done:**
- A fork written by `fork_session` carries the fields and state entries the CLI 2.1.335 writes, clears the fields Python clears, maps every uuid the CLI reads back, ends where the CLI reads the cut (compaction boundaries and summaries, `source_uuid` ids), and accepts the message ids TypeScript accepts.
- `delete_session` leaves the tombstones the CLI reads, removes the set-aside session directories TypeScript removes, and leaves a linked `<id>/` in place as Python does.
- `import_session_to_store`, the resume from a store, and the transcript mirror append what the references append, non-object entries included, and size their batches as the selected reference does; an import skips a sidecar it cannot read instead of failing.
- `SessionStoreEntry` holds any JSON value, and `run_session_store_conformance` holds the checks of `claude-agent-sdk-typescript/examples/session-stores/shared/conformance.ts:71`, `:79`, `:135-140` and `:194-201`, which `InMemorySessionStore` passes.
- In `parity/behaviors.toml`, rows SE77, SE81, SE82, SE83, SE84, SE102, SE104, SE105, SE106, SE107, SE135, SE137, SE138, SE139, SE142, SE143, SE144, SE145, SE151, SE155, SE160, SE205, SE209, SE210, SE211, SE213, SE214 and CT94 are `aligned`.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`):
- **Folders:** `src/claude_agent_sdk/_internal/` (`session_mutations.py`, `session_import.py`, `session_resume.py`, `transcript_mirror_batcher.py`, `session_store.py`, `sessions.py`, `query.py`, `client.py`) and `src/claude_agent_sdk/testing/` (`session_store_conformance.py`).
- `src/claude_agent_sdk/_internal/session_import.py:8` ("Mirrors the TypeScript SDK's ``importSessionToStore``") and `src/claude_agent_sdk/_internal/session_resume.py:11` ("Mirrors the behavior of the TypeScript SDK"): the two R3(a) anchors of this epic.

**TypeScript reference** (`@anthropic-ai/claude-agent-sdk@0.3.335`, `/home/arthur/.cache/claude-sdk-rust-audit/upstream/ts-335/package/`):
- `sdk.mjs`: `forkSession`, `deleteSession`, `importSessionToStore`, the resume materializer and `TranscriptMirrorBatcher`, cited per story by unique substring.
- `claude-agent-sdk-typescript/examples/session-stores/shared/conformance.ts:68-213`: the conformance suite the TypeScript example adapters run.
- `claude-agent-sdk-typescript/CHANGELOG.md:1342-1343`: `sessionStore`, `importSessionToStore` and `deleteSession` were added together.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/mutations.rs` (fork and delete), `src/sessions/store.rs` (import), `src/resume.rs` (resume), `src/mirror.rs` and `src/control/mod.rs` (mirror), `src/session_store.rs` and `src/session_store/memory.rs` (store types), `src/testing/conformance.rs` (suite).
- Tests: `crates/claude-agent-rust-sdk/tests/session_mutations.rs`, `tests/session_store_helpers.rs`, `tests/session_resume.rs`, `tests/transcript_mirror.rs`, `tests/session_store.rs`.

#### US-141: Copy forked entries as the CLI and Python write them
**Description:** As a Rust application developer who forks sessions, I want each forked entry to carry the request id, the parent links and every other uuid the CLI reads back, to clear the fields Python clears, and the cut to accept any message id the transcript holds, so that the CLI resumes the fork as it resumes a fork made by Claude Code.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Rows and rule:** SE81 and SE82 under R1 (the CLI's own fork writes `requestSessionId` and copies the entry as is). SE214 under R1: a fork remaps every uuid the CLI reads back (the preserved uuids of `compactMetadata`, and the attachment `source_uuid`, `rowUuid` and `nameOnlyAnnouncements`) and drops `runningTurnSends`, as TypeScript does. SE83 under R3(b): `session_mutations.py` does not say it mirrors TypeScript, so R3(a) does not apply, and TypeScript clears seven fields the CLI wrote that Python keeps; Rust already clears Python's four, and US-092 records the TypeScript difference. SE84 under R3(b) (Python rejects an id the program supplied, TypeScript handles it).

**Python reference:**
- `src/claude_agent_sdk/_internal/session_mutations.py:295-296`: `up_to_message_id` must be a UUID (SE84).
- `src/claude_agent_sdk/_internal/session_mutations.py:423-438`: `logicalParentUuid` is always written, as `None` when absent (SE82), and `forkedFrom` is written with no `requestSessionId` (SE81).
- `src/claude_agent_sdk/_internal/session_mutations.py:437` and `:444-445`: `isSidechain` is set to `False`, and only `teamName`, `agentName`, `slug` and `sourceToolAssistantUUID` are removed (SE83).
- `src/claude_agent_sdk/_internal/session_mutations.py:429-430`: `**original` copies `compactMetadata` and `attachment` as they are, so their uuids still name the source entries and `runningTurnSends` is kept (SE214).

**TypeScript reference:**
- `sdk.mjs` `requestSessionId:vG(h),forkedFrom:`, with `vG` defined at `function vG(e){if(!K(e)||e.type!=="assistant")return;`: on an assistant entry, the first string of `requestSessionId`, `forkedFrom.sessionId` and `sessionId` (SE81).
- `sdk.mjs` `let C=g===a.length-1?p:h.timestamp,w=h.logicalParentUuid==null`: an absent `logicalParentUuid` stays absent, `null` stays `null`, an id outside the copy becomes `null` (SE82).
- `sdk.mjs` `var NG={isSidechain:!1,teamName:void 0,agentName:void 0,sessionKind:void 0`: Python's four fields plus `sessionKind`, `entrypointInherited`, `summarizedTurnPromptUuids`, `droppedPromptUuids`, `sentAsUuid`, `turnAttributionKey` and `askedToGoOn` are cleared (SE83, the TypeScript difference).
- `sdk.mjs` `forkSession: upToMessageId not found in session`: any id is looked up, UUID or not, and an unknown one fails with `Message <id> not found in session <session id>` (SE84); `claude-agent-sdk-typescript/CHANGELOG.md:522` records the fix.
- `sdk.mjs` `A=oBe(h,i)??rBe(h,i),P=zj(h,l),I=$j(h,i)` with `function zj(e,t){let n=e.compactMetadata;` and `preservedMessages:l(r,["anchorUuid","uuids","allUuids"])`: on a `system` entry, `preservedMessages.anchorUuid`, `uuids` and `allUuids` and `preservedSegment.headUuid`, `anchorUuid` and `tailUuid` are mapped to the uuids of the copies; the map `l=new Map(a.map((g)=>[g.uuid,v_(i,g.uuid)]))` holds only the entries the fork writes, and `let a=(c)=>typeof c==="string"?t.get(c)??c:c` keeps any other uuid as it is (SE214).
- `sdk.mjs` `function $j(e,t){let n=xp(e);return n===void 0?void 0:t.get(n)}` with `h.type==="attachment"?{attachment:Object.assign({},h.attachment,{source_uuid:I})}:Bj(h,I)` (a `source_uuid` that names a kept entry is mapped), `n.type!=="attachment_answer"||typeof n.rowUuid!=="string"` (the `rowUuid` of an `attachment_answer`) and `nameOnlyAnnouncements:r.flatMap((o)=>typeof o==="string"&&t.has(o)?[t.get(o)]:[])` (a `deferred_tools_record` keeps only the uuids it can map); these three use the map of every entry the cut keeps, `progress` included (SE214).
- `sdk.mjs` `let{preservedMessages:r,preservedSegment:o,runningTurnSends:s,...i}=n`: `runningTurnSends` is left out of the copy's `compactMetadata` (SE214).

**CLI evidence:** `cli 2.1.335` `requestSessionId:DQt(s),forkedFrom:{sessionId:h,messageUuid:s.uuid}` (SE81; the entry is spread as is, SE82); `return{preserved:e.preservedMessages,source:"list"}` and `let g=e.preservedSegment;if(!g)return;` (the reader follows these uuids, SE214); `function j2e(e){return v(e,"source_uuid")}`, `m=ct(u?.rowUuid??e.uuid)`, `let{entries:p,nameOnlyAnnouncements:a,strippedReferences:y,toolInputCopies:m}=d.attachment` and `let g=y.compactMetadata?.runningTurnSends?.openerUuid` (the CLI reads the attachment uuids and `runningTurnSends`, SE214).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/mutations.rs`: `:32` (`LEAKED_FIELDS`, Python's four fields), `:333` (`build_fork_entries`), `:354` (the cutoff-not-found error), `:412-420` (`logicalParentUuid`), `:420` (the entry, `compactMetadata` and `attachment` included, is cloned as is), `:435` (`isSidechain`), `:500-507` and `:648-653` (`require_uuid(cutoff, "up_to_message_id")` in `fork_session` and `fork_session_via_store`).
- Tests: `crates/claude-agent-rust-sdk/tests/session_mutations.rs:392` (`fork_writes_a_relinked_copy_with_new_ids`, which checks three of Python's four fields), `:585` (`fork_errors_create_no_file`).

**Acceptance Criteria:**
- [ ] Given a source assistant entry holding `"requestSessionId":"R"`, when `fork_session` copies it, then the copy holds `"requestSessionId":"R"` (`tests/session_mutations.rs`)
- [ ] Given a source assistant entry without `requestSessionId` whose `forkedFrom.sessionId` is `"F"`, when it is copied, then the copy holds `"requestSessionId":"F"`
- [ ] Given a source assistant entry with neither key, when it is copied, then the copy's `requestSessionId` equals the source entry's `sessionId`
- [ ] Given a source user entry, when it is copied, then the copy holds no `requestSessionId` key
- [ ] Given a source entry without a `logicalParentUuid` key, when it is copied, then the copy holds no `logicalParentUuid` key
- [ ] Given a source entry whose `logicalParentUuid` is `null`, when it is copied, then the copy holds `"logicalParentUuid":null`
- [ ] Given a source entry whose `logicalParentUuid` names an entry left out of the copy, when it is copied, then the copy holds `"logicalParentUuid":null`
- [ ] Given a source entry holding `teamName`, `agentName`, `slug`, `sourceToolAssistantUUID`, `sessionKind`, `entrypointInherited`, `summarizedTurnPromptUuids`, `droppedPromptUuids`, `sentAsUuid`, `turnAttributionKey` and `askedToGoOn`, when it is copied, then the copy holds none of the first four keys, holds the last seven with their source values, and holds `"isSidechain":false`
- [ ] Given a source `compact_boundary` entry whose `compactMetadata` holds `"preservedSegment":{"headUuid":"h","anchorUuid":"s","tailUuid":"t"}` and `"preservedMessages":{"anchorUuid":"s","uuids":["h","t"],"allUuids":["h","t"]}`, where `h`, `s` and `t` are entries the fork copies, when it is copied, then each of these values is the uuid of the matching copy and the other `compactMetadata` keys are unchanged
- [ ] Given the same entry whose `preservedSegment.headUuid` names a `progress` entry, which the fork does not write, when it is copied, then the copy keeps that uuid as it is and maps the others
- [ ] Given a source `queued_command` attachment whose `source_uuid` names an entry the fork copies, an `attachment_answer` attachment whose `rowUuid` names one, and a `deferred_tools_record` attachment whose `nameOnlyAnnouncements` holds the uuid of a copied entry and the string `"gone"`, which names no entry, when they are copied, then `source_uuid` and `rowUuid` hold the uuids of the matching copies and `nameOnlyAnnouncements` holds only the uuid of that copy
- [ ] Given a source `system` entry whose `compactMetadata` holds `runningTurnSends` and `"preTokens":100`, when it is copied, then the copy's `compactMetadata` holds `"preTokens":100` and no `runningTurnSends` key
- [ ] Given `up_to_message_id` `"msg-7"`, an id that is not a UUID and that names an entry of the source, when `fork_session` runs, then the fork ends at that entry
- [ ] Given `up_to_message_id` `"msg-404"`, which names no entry, when `fork_session` runs, then it fails with `ErrorKind::Config` and the message `Message msg-404 not found in session <id>`, and no file is created
- [ ] Given the same two ids, when `fork_session_via_store` runs, then it behaves as the two criteria above (`tests/session_store_helpers.rs`)
- [ ] `parity/differences.toml` has a `[behavior]` entry for the fork format (`requestSessionId`, the kept absence of `logicalParentUuid`, the uuids mapped in `compactMetadata` and attachments, the dropped `runningTurnSends`) whose reason cites rule R1 and the CLI 2.1.335 text, with `test` naming the test of the first criterion
- [ ] `parity/differences.toml` has a `[behavior]` entry for a non-UUID `up_to_message_id` (Python rejects it) whose reason cites rule R3(b)
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for `requestSessionId`, `logicalParentUuid`, the uuids mapped in `compactMetadata` and attachments, the dropped `runningTurnSends` and the accepted message ids
- [ ] In `parity/behaviors.toml`, rows SE81, SE82 and SE214 (rule R1) and rows SE83 and SE84 (rule R3(b)) are `aligned`, with `rule` set as named and `evidence` naming the tests of the first, fifth, ninth, eighth and thirteenth criteria

#### US-142: Carry the session state entries into a fork
**Description:** As a Rust application developer who forks sessions, I want the fork to carry the session state entries the CLI writes, merged as the CLI merges them, so that the fork keeps the ownership, organizations, latches and data-flow state of its source.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-141
**Dependency notes:** Blocked by US-092 and US-141 (both change `build_fork_entries`)

**Rows and rule:** SE205 under R1: the CLI writes each of these entry types into its transcripts and reads them back, and its own fork marks `neutralizedByFork`.

**Python reference:**
- No Python counterpart: Python copies transcript entries, the `content-replacement` entry (`src/claude_agent_sdk/_internal/session_mutations.py:449-454`) and the title only.

**TypeScript reference:**
- `sdk.mjs` state entries written by the fork: `if(e.historySuppressed)f.push(YH(d,"fork_inherit"))`, `for(let g of e.hybridOrganizations??[])f.push({type:"hybrid-organization",sessionId:d,organizationUuid:g})`, `if(e.owner?.restricted)f.push({type:"session-owner",sessionId:d,...e.owner})`, `if(e.heldToConnectors)f.push({type:"isolation-latch",side:"connectors",sessionId:d})`, `if(e.atisLatch!==void 0)f.push({type:"atis-latch",sessionId:d,atis:e.atisLatch})`, `if(e.toolsUsed!==void 0)f.push({type:"tools-used",sessionId:d,tools:e.toolsUsed})`, `f.push({type:"data-flow-records",v:1,sessionId:d,records:e.dataFlow.records,snapshot:!0})`, `f.push({type:"derived-from",v:1,sessionId:d,sessions:Wp([...g,Uk(t,"fork")])})`, `if(e.relocatedCwd)f.push({type:"relocated",sessionId:d,relocatedCwd:e.relocatedCwd})`.
- `sdk.mjs` `O=h.type==="system"&&h.subtype==="model_refusal_fallback"?{neutralizedByFork:!0}:void 0`.
- `sdk.mjs` how the source state is read and merged: `function Fk(e,t,n=[])` (data-flow records), `function OG(e){let t={records:[]};` (merge of several sessions), `function wG(e){if(e.v!==Mk||!Array.isArray(e.sessions))` (derived-from), `function kG(e,t){let n=us(t)?.toLowerCase();` (hybrid organizations), `function TG(e){if(typeof e.accountUuid!=="string"` (session owner).

**CLI evidence:** `cli 2.1.335` `neutralizedByFork:!0` and `"fork_inherit"`, and the CLI's own writes of each entry type: `function qpn(e,n,t){return{type:"history-suppression",sessionId:e,cause:n,`, `z.push({type:"hybrid-organization",organizationUuid:it,sessionId:y})`, `z.push({type:"session-owner",...this.currentSessionOwner,sessionId:y})`, `z.push({type:"isolation-latch",side:this.currentSessionIsolationLatch,sessionId:y})`, `await o(_({type:"atis-latch",sessionId:c,atis:M})`, `await o(_({type:"tools-used",sessionId:c,tools:y})`, `z.push({type:"relocated",relocatedCwd:this.currentSessionRelocatedCwd,sessionId:y})`, `y.push({type:"data-flow-records",v:1,sessionId:e,agentId:r,records:F`, `n.push({type:"data-flow-incomplete",v:1,sessionId:e,codes:r.lossCodes})` and `z.push({type:"derived-from",v:1,sessionId:y,sessions:Te.derivedFrom()})`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/mutations.rs`: `:31` (`FORK_TYPES`), `:254` (`partition_fork_entries`, which drops every entry outside `FORK_TYPES`, so no state entry reaches the fork), `:333` (`build_fork_entries`).
- Tests: `crates/claude-agent-rust-sdk/tests/session_mutations.rs:392` (`fork_writes_a_relinked_copy_with_new_ids`).

**Acceptance Criteria:**
- [ ] Given a source `system` entry with `"subtype":"model_refusal_fallback"`, when it is copied, then the copy holds `"neutralizedByFork":true` (`tests/session_mutations.rs`)
- [ ] Given a source holding a `history-suppression` entry, when it is forked, then the fork's first entry is `{"type":"history-suppression","sessionId":<fork id>,"cause":"fork_inherit","ts":<ISO 8601 time>}`
- [ ] Given source `hybrid-organization` entries naming one organization in upper case and once in lower case, when it is forked, then the fork holds one `hybrid-organization` entry with the lower-case UUID and the fork's session id, before the copied transcript
- [ ] Given a source `session-owner` entry with an `accountUuid` and `"restricted":["ldr","other"]`, when it is forked, then the fork holds a `session-owner` entry with the fork's session id, that `accountUuid` and `"restricted":["ldr"]`
- [ ] Given a source `session-owner` entry without a `restricted` value it keeps, when it is forked, then the fork holds no `session-owner` entry
- [ ] Given a source `isolation-latch` entry whose `side` is `"connectors"`, when it is forked, then the fork holds `{"type":"isolation-latch","side":"connectors","sessionId":<fork id>}`; with `side` `"web"`, it holds none
- [ ] Given source `atis-latch`, `tools-used` and `relocated` entries of the source session, when it is forked, then the fork holds one entry of each type, with the fork's session id and the latest source value, after the copied transcript
- [ ] Given a `tools-used` entry whose `sessionId` names another session, when it is forked, then the fork holds no `tools-used` entry
- [ ] Given the fixture `tests/fixtures/fork-state/source.jsonl`, which holds every state entry type above plus `data-flow-records`, `data-flow-incomplete` and `derived-from` entries, when it is forked, then the fork's state entries (every entry whose `type` is not `user`, `assistant`, `attachment`, `system` or `progress`) equal `tests/fixtures/fork-state/expected.jsonl` once ids and times are replaced by placeholders; `expected.jsonl` is what TypeScript 0.3.335 `forkSession` wrote for the same source in an offline run, and the directory's `README.md` names the command
- [ ] Given a source `data-flow-records` entry whose `v` is not `1`, when it is forked, then the fork holds a `data-flow-incomplete` entry whose `codes` holds `12`, as `function Fk(e,t,n=[])` records it
- [ ] Given a source with data-flow records and no `derived-from` entry, when it is forked, then the fork's `derived-from` entry holds `"v":1` and a `sessions` list that ends with `{"type":"claude_code_session","id":<source id>,"via":"fork"}`
- [ ] The rustdoc of `fork_session` lists the state entries a fork carries
- [ ] `parity/differences.toml` has a `[behavior]` entry for the state entries and `neutralizedByFork` (Python writes none) whose reason cites rule R1 and the CLI 2.1.335 text, with `test` naming the test of the first criterion
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for the state entries a fork carries
- [ ] In `parity/behaviors.toml`, row SE205 (rule R1) is `aligned` with `evidence` naming the test of the ninth criterion

#### US-143: Cut a fork where the CLI reads the cut
**Description:** As a Rust application developer who forks sessions, I want the fork to end at the message I name the way the CLI reads the transcript back, so that the fork shows the history up to that message, no more and no less, across a compaction too.

**Priority:** P1
**Size:** L
**Dependencies:** Blocked by US-092, US-138, US-142
**Dependency notes:** Blocked by US-092, US-138 (the message-reading changes, so the cut runs on the chain builder they leave) and US-142 (the fork stories change `build_fork_entries` in turn)

**Rows and rule:** SE211 under R1: the CLI reads a fork's compaction boundary and relinks the messages it preserved, so the cut decides what the resumed fork shows, and the CLI's own lookup of a message id falls back to its `source_uuid`; R3(b) agrees, as Python fails on the id the program sent while Claude was working. Every uuid remap inside an entry is SE214, in US-141.

**Fixture rule:** each fixture in `tests/fixtures/fork-cut/` records, from one offline run of TypeScript 0.3.335 on its transcript, the fork's `kept` list (the `forkedFrom.messageUuid` values `forkSession` wrote, in order) and the `chain` list (the uuids `getSessionMessages` returned). Where Rust's `get_session_messages` returns the `chain` list, the chain builders agree and the Rust fork must give the `kept` list. Where it does not, the difference lies in the chain builder, not in the cut: the fixture keeps both lists as TypeScript wrote them, carries a `diverges` key naming a new row of `parity/behaviors.toml` that records the difference, and is exempt from the `kept` check.

**Python reference:**
- `src/claude_agent_sdk/_internal/session_mutations.py:373-383`: the cut is the first entry whose `uuid` equals the id, with no `source_uuid` lookup and no compaction handling.

**TypeScript reference:**
- `sdk.mjs` `function GT(e,t){let n=e.findIndex((r)=>r.uuid===t);return n!==-1?n:e.findIndex((r)=>xp(r)===t)}`, `function xp(e){return Hj(e,"source_uuid")}` and `function Fj(e){if(e.type==="system"&&e.subtype==="voice_call_talk")`: an id is matched on `uuid` first, then on the `source_uuid` of a `queued_command` attachment or of a `voice_call_talk` entry's `fold.command`; `let _=g.concat(o.slice(S+1)),y=_[GT(_,s)]` looks on the visible chain first, then on the whole transcript; `claude-agent-sdk-typescript/CHANGELOG.md:523`.
- `sdk.mjs` `o=await nBe(tBe(o[b]?.uuid,eBe(o.slice(0,b+1))))`: `function eBe(e){let t=e.findLastIndex((p)=>p.type==="user"||p.type==="assistant")` steps a cut that ends on a compaction boundary back to the last message the boundary follows or preserved; `compactMetadata:{...n.compactMetadata,preservedMessages:void 0,preservedSegment:void 0,postTokens:void 0}` clears the preserved list of a boundary anchored at the cut message; `async function nBe(e){let t=e.at(-1);if(!t)return e;` and `function xG(e,t){let{slice:n,byUuid:r,leftOut:o}=e;` leave out the entries the reader would otherwise bring back; `claude-agent-sdk-typescript/CHANGELOG.md:151` and `:448`.
- `sdk.mjs` `Object(O.pluginRow).name==="state:kept"`: a `state:kept` row that follows the cut on the kept chain is carried into the fork.
- `sdk.d.ts:917` (`forkSession`) and `:987` (`getSessionMessages`): the two calls the fixtures record.

**CLI evidence:** `cli 2.1.335` `function mpa(e,t){let n=e.findIndex((r)=>r.uuid===t);return n!==-1?n:e.findIndex((r)=>j2e(r)===t)}` with `function j2e(e){return v(e,"source_uuid")}` (the CLI's own lookup of a message id), and `return y.reverse(),{preserved:{anchorUuid:g.anchorUuid,uuids:y},source:"walk"}` (the reader relinks preserved messages after a boundary).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/mutations.rs:348-358` (the cut: the first entry whose `uuid` equals the id) and `src/sessions/chain.rs:112` (`build_conversation_chain`, the chain builder the fixture rule compares).
- Tests: `crates/claude-agent-rust-sdk/tests/session_mutations.rs:560` (`fork_cuts_inclusively_and_honors_titles`).

**Acceptance Criteria:**
- [ ] Given an `attachment` entry whose `attachment` is `{"type":"queued_command","source_uuid":"Q"}` and no entry whose `uuid` is `"Q"`, when `fork_session` runs with `up_to_message_id` `"Q"`, then the fork ends at the copy of that attachment entry (`tests/session_mutations.rs`)
- [ ] Given an entry whose `uuid` is `"Q"` and an earlier `queued_command` attachment whose `source_uuid` is `"Q"`, when the session is forked at `"Q"`, then the fork ends at the copy of the entry whose `uuid` is `"Q"`
- [ ] Given a transcript `u1`, `a1`, `u2`, `a2` followed by a `system` entry with `"subtype":"compact_boundary"`, `"logicalParentUuid":"a2"` and no `compactMetadata`, when the session is forked at that boundary, then the fork holds the copies of `u1`, `a1`, `u2` and `a2` only
- [ ] Given a `compact_boundary` entry whose `compactMetadata.preservedSegment` holds `headUuid`, `tailUuid` and `"anchorUuid":"S"`, followed by the compaction summary `S`, when the session is forked at `S`, then the copy of that boundary holds no `preservedMessages`, `preservedSegment` or `postTokens` key in its `compactMetadata` and keeps its other `compactMetadata` keys
- [ ] Given an entry `a1` followed by a `system` entry whose `parentUuid` is `a1`, with `"content":""` and `"pluginRow":{"name":"state:kept"}`, when the session is forked at `a1`, then the fork ends with a copy of that `system` entry whose `parentUuid` is the copy of `a1`
- [ ] Given an id that is only the `source_uuid` of a `queued_command` attachment on a sidechain entry, when `fork_session` runs, then it fails with `ErrorKind::Config` and no file is created
- [ ] Given each fixture of `tests/fixtures/fork-cut/` (cuts at a compaction summary, at a compaction boundary with preserved messages, at a queued command, at a progress row after a rewind, and at a prompt that was run again) with no `diverges` key, when `get_session_messages` reads its transcript, then the uuids returned equal its `chain` list
- [ ] Given each fixture with no `diverges` key, when its transcript is forked at the id the fixture names, then the `forkedFrom.messageUuid` values of the fork's entries, in order, equal its `kept` list
- [ ] Given a fixture with a `diverges` key, when the fixture tests run, then `get_session_messages` does not return its `chain` list, `parity/behaviors.toml` holds the row the key names, and the fixture's `kept` list is not compared
- [ ] The rustdoc of `fork_session` describes the `source_uuid` lookup and the cut at a compaction boundary or summary
- [ ] `parity/differences.toml` has a `[behavior]` entry for the cut (the `source_uuid` lookup, the cut at a compaction boundary or summary, the carried `state:kept` rows; Python cuts at the first matching `uuid`) whose reason cites rule R1 and the CLI 2.1.335 text, with `test` naming the test of the eighth criterion
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for where a fork is cut
- [ ] In `parity/behaviors.toml`, row SE211 (rule R1) is `aligned` with `evidence` naming the test of the eighth criterion

#### US-144: Delete with tombstones and superseded siblings
**Description:** As a Rust application developer who deletes sessions, I want a delete to leave the tombstones the CLI reads and to clear the session directories the CLI set aside, so that a running Claude Code session does not write the deleted transcript back and no stale copy of the session is left on disk.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Rows and rule:** SE209 and SE210 under R1 (the CLI writes and reads both); SE77 under R3(d): Python leaves a linked `<id>/` in place and succeeds, TypeScript fails, and US-092 records the TypeScript difference.

**Python reference:**
- `src/claude_agent_sdk/_internal/session_mutations.py:216-229`: the transcript is unlinked, then `shutil.rmtree(path.parent / session_id, ignore_errors=True)`, which leaves a symbolic link in place (SE77). No tombstone, no set-aside directory is touched.

**TypeScript reference:**
- `sdk.mjs` `async function Ote(e){let t=ri(e),n=await HL(t).catch(()=>t);`, `t=e.flatMap((n)=>[cte(n),Qtt(n)])`, `function Qtt(e){return lte(ML(e))}`, `function lte(e){return ite(ate(),Za(e.toLowerCase()))}` and `async function ent(e){await Jtt(e,"",{flag:"wx",mode:384})`: before the transcript is removed, two empty files named by the SHA-256 hex digest of the lower-cased `<project dir name>/<id>.jsonl` and `<id>.jsonl` are created in `<config dir>/state/deleted-transcripts` (`await Ztt(ate(),{recursive:!0,mode:448}).catch(()=>{})`), and their modification time is refreshed (SE209).
- `sdk.mjs` `if(await dte(c)!==void 0)i.add(hr(l,e))`: a repeat delete that finds a tombstone removes a leftover `<id>/` and succeeds (SE209).
- `sdk.mjs` `for(let g of l.has(f)?m:[])if(c.test(g))p.push(hr(f,g))` (pattern `^<id>(\.superseded-\d+)?$`) and `if(!m||m.some((g)=>d.test(g))){p=[];break}` (pattern `^<id>\..*jsonl`, case-insensitive): directories named `<id>.superseded-<digits>` in the session's project directory are removed, unless a name matching `^<id>\..*jsonl` remains in a project directory, in which case none is removed (SE210).
- `sdk.mjs` `is still on disk after three tries to delete it`: TypeScript fails when `<id>/` is a link it will not follow (SE77); `claude-agent-sdk-typescript/CHANGELOG.md:189`.
- Offline probe of TypeScript 0.3.335 (`deleteSession` on a scratch config directory): tombstones `527238b3...` and `d67e1b70...` for `-tmp-work/<id>.jsonl` and `<id>.jsonl`; `<id>.superseded-456/` removed; `<id>.jsonl.superseded-123` kept, and its presence stops the removal of set-aside directories.

**CLI evidence:** `cli 2.1.335` `function Czo(){return m(ot(),"state","deleted-transcripts")}` and `a file there can stop a running session from saving its transcript` (SE209); `.superseded-${Date.now()}` and `relocateSessionTranscript: existing destination set aside at`, which sets aside an existing transcript or session directory (SE210).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/mutations.rs:239-250` (`delete_session`; `std::fs::remove_dir_all(project_dir.join(session_id))` at `:248`, which removes a link itself) and `:160` (`find_session_file`).
- Tests: `crates/claude-agent-rust-sdk/tests/session_mutations.rs`.

**Acceptance Criteria:**
- [ ] Given a session of project directory `-tmp-work`, when `delete_session` runs, then `<config dir>/state/deleted-transcripts/` holds an empty file named the SHA-256 hex digest of `-tmp-work/<id>.jsonl` in lower case (`tests/session_mutations.rs`)
- [ ] Given the same delete, then that directory also holds an empty file named the SHA-256 hex digest of `<id>.jsonl` in lower case
- [ ] Given the same delete on Unix, then the two files have mode 0600 and a directory the delete created has mode 0700
- [ ] Given a tombstone file that already exists with content, when the delete runs, then its content is unchanged and its modification time is no older than the start of the delete
- [ ] Given `<config dir>/state` is a regular file, when the delete runs, then the transcript and `<id>/` are removed and the call succeeds
- [ ] Given a session deleted once whose `<id>/` directory was created again afterwards, when `delete_session` runs again, then `<id>/` is removed and the call succeeds
- [ ] Given a session id with no transcript and no tombstone, when `delete_session` runs, then it fails with `ErrorKind::SessionNotFound` as today
- [ ] Given `<id>.superseded-1700000000000/` beside the transcript, when the delete runs, then that directory is removed
- [ ] Given `<id>.superseded-old/` beside the transcript, when the delete runs, then that directory is kept
- [ ] Given `<id>.jsonl.superseded-1700000000000` and `<id>.superseded-1700000000001/` beside the transcript, when the delete runs, then both are kept and the call succeeds
- [ ] Given, on Unix, `<id>/` is a symbolic link to a directory outside the project, when the delete runs, then the link and the directory it points to are both still there, and the call succeeds
- [ ] The rustdoc of `delete_session` describes the tombstones, the set-aside directories and the kept link
- [ ] `parity/differences.toml` has a `[behavior]` entry for tombstones and set-aside directories (Python writes no tombstone and leaves set-aside directories) whose reason cites rule R1 and the CLI 2.1.335 text, with `test` naming the test of the first criterion
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for the tombstones, the set-aside directories and the kept link
- [ ] In `parity/behaviors.toml`, rows SE209, SE210 and SE77 are `aligned` with `evidence` naming the tests of the first, eighth and eleventh criteria

#### US-145: Hold any JSON value in a session store entry
**Description:** As a developer who writes a `SessionStore` adapter or reads store entries, I want `SessionStoreEntry` to hold any JSON value, as the Python and TypeScript stores do at run time, so that the import and the mirror can hand the store every entry the CLI wrote, objects or not.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Rows and rule:** no row of its own: the type is API shape (R4). It is what rows SE105 (US-146) and SE160 (US-148) need, since both keep entries that are not objects.

**Python reference:**
- `src/claude_agent_sdk/types.py:1994` (`SessionStoreEntry`, a `TypedDict` with `total=False`), `:2088` (`append`) and `:2110` (`load`): the type names an object, but nothing checks it at run time.
- `src/claude_agent_sdk/_internal/session_import.py:138-139` and `src/claude_agent_sdk/_internal/query.py:485-488`: the import and the mirror pass any parsed JSON value to `append`.

**TypeScript reference:**
- `sdk.d.ts:7682-7687`: `SessionStoreEntry` is an open object type, and the importer and the mirror append parsed values without checking their shape.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/session_store.rs:133` (`pub type SessionStoreEntry = Map<String, Value>`), `:373-377` (`append`), `:394-397` (`load`).
- `crates/claude-agent-rust-sdk/src/session_store/memory.rs:116-138` (`InMemorySessionStore::append`).
- Tests: `crates/claude-agent-rust-sdk/tests/session_store.rs`, `tests/session_store_helpers.rs`.

**Acceptance Criteria:**
- [ ] `SessionStoreEntry` is `serde_json::Value`
- [ ] `SessionStore::append` takes `&[SessionStoreEntry]` and `SessionStore::load` returns `Option<Vec<SessionStoreEntry>>`, with no other change to either signature
- [ ] Given `InMemorySessionStore` and one append of `[1,2]`, `"x"` and `{"type":"user","uuid":"a"}` to a key, when the key is loaded, then the three entries come back unchanged and in that order (`tests/session_store.rs`)
- [ ] Given a store holding a non-object entry among a session's entries, when `get_session_messages_from_store` reads the session, then that entry is skipped and the other messages are returned as before (`tests/session_store_helpers.rs`)
- [ ] `run_session_store_conformance` passes against `InMemorySessionStore`
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` that names the breaking change of `SessionStoreEntry` and how an adapter reads a field (`entry.get("type")` keeps working)
- [ ] `docs/migration.md` states that `SessionStoreEntry` is any JSON value, as the Python and TypeScript stores accept at run time

#### US-146: Import a transcript into a store as TypeScript does
**Description:** As a Rust application developer who moves sessions into a store, I want `import_session_to_store` to keep every line and sidecar the TypeScript importer keeps and to batch as it does, so that an import never fails on one bad line or one unreadable sidecar and the store holds what the CLI wrote.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-145
**Dependency notes:** Blocked by US-092 and US-145 (`SessionStoreEntry` holds any JSON value)

**Rows and rule:** SE102, SE104, SE106 and SE213 under R3(a) (`session_import.py:8` says Python mirrors TypeScript; for SE213, R3(b) agrees, as TypeScript imports the transcript where Python fails); SE105 and SE107 under R2.

**Python reference:**
- `src/claude_agent_sdk/_internal/session_import.py:8`: "Mirrors the TypeScript SDK's ``importSessionToStore``".
- `src/claude_agent_sdk/_internal/session_import.py:138-139`: `batch.append(json.loads(line))` keeps any JSON value (SE105) and fails on invalid JSON (SE104); `nbytes += len(line)` counts code points (SE102).
- `src/claude_agent_sdk/_internal/session_import.py:111-118` and `src/claude_agent_sdk/_internal/sessions.py:1654-1669`: a missing, invalid or non-object sidecar is treated as absent (SE106), and any other read error propagates (SE213).
- `src/claude_agent_sdk/_internal/session_import.py:161`: `entry.name.endswith(".jsonl")`, so a file named `.jsonl` is imported (SE107).

**TypeScript reference:**
- `sdk.mjs` `if(s+=a.length,o.length>=r||s>=Fa)`: the batch limit counts UTF-16 code units of each line (SE102).
- `sdk.mjs` `importSessionToStore: skipping unparseable line in`, logged in the `catch` of `try{o.push(Ge(a))}`: a line that does not parse is skipped with a warning, and any parsed value is appended (SE104, SE105).
- `sdk.mjs` `importSessionToStore: skipping unreadable sidecar ${S}` and `if(_!==void 0)await t.append(h,[{type:"agent_metadata",..._}])`: any parsed sidecar is spread into an `agent_metadata` entry (SE106); a read error other than `ENOENT` (`function Ve(e){return J(e)==="ENOENT"}`) or a parse error is logged, the sidecar is skipped, and the import goes on (SE213).
- `sdk.mjs` `else if(s.isFile()&&s.name.endsWith(".jsonl"))t.push(i)` and `g[g.length-1]=rt(g,g.length-1).replace(/\.jsonl$/,"")` (SE107).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/store.rs:483-534` (`append_file_in_batches`: `bytes += line.len()` at `:513`, a non-object skipped at `:504-510`, invalid JSON returned as `Error::json_decode` at `:511`), `:459-481` (`collect_jsonl_files`, `extension == "jsonl"`), `:598` (`import_session_to_store`).
- `crates/claude-agent-rust-sdk/src/sessions/disk.rs:324-343` (`read_agent_metadata_sidecar_strictly`, which drops a non-object sidecar and returns any read error other than a missing file); `src/sessions/store.rs:651-667` (that error fails the import as `Error::io` at `:652-660`), with the rustdoc at `:584-586`.
- Kept as is under R3(d), and left out of this story (row SE212, aligned at import by US-092): `src/sessions/store.rs:664` sets `"type":"agent_metadata"` after the sidecar's keys, as Python does on purpose (`src/claude_agent_sdk/_internal/session_import.py:115-117`), and `crates/claude-agent-rust-sdk/tests/session_store_helpers.rs:1716` (`a_type_key_in_a_sidecar_cannot_replace_the_agent_metadata_marker`) is the row's evidence.
- `parity/differences.toml`: `[behavior.import-non-object-lines]` (`:660`), `[behavior.import-bare-jsonl-name]` (`:690`), `[behavior.import-size-in-utf8-bytes]` (`:720`).
- Tests: `crates/claude-agent-rust-sdk/tests/session_store_helpers.rs:1501` (`import_skips_a_transcript_line_that_is_not_a_json_object`), `:1524` (`import_leaves_out_a_subagent_file_named_only_jsonl`), `:1602` (`the_import_byte_limit_counts_utf8_bytes`), `:1740` (`an_unreadable_sidecar_fails_the_import`), `:1787` (`a_corrupt_or_non_object_sidecar_is_imported_as_if_it_were_absent`).

**Acceptance Criteria:**
- [ ] Given a transcript whose second of three lines is `[1,2]`, when it is imported, then the store holds three entries and the second is `[1,2]` (`tests/session_store_helpers.rs`)
- [ ] Given a transcript whose second of three lines is `{not json`, when it is imported, then the call succeeds and the store holds the first and third entries
- [ ] Given a transcript whose first line holds 400,000 CJK characters (about 1.2 MB of UTF-8, 400,000 UTF-16 code units) and a second short line, when it is imported with a batch size of 500, then the store receives one append holding both lines
- [ ] Given a transcript whose first line holds 1,048,576 UTF-16 code units and a second short line, when it is imported, then the store receives two appends of one line each
- [ ] Given a subagent sidecar holding `[1,2]`, when the session is imported, then the subagent's last entry is `{"0":1,"1":2,"type":"agent_metadata"}`
- [ ] Given a subagent sidecar holding `null`, when the session is imported, then the subagent's last entry is `{"type":"agent_metadata"}`
- [ ] Given a subagent sidecar that is not valid JSON, when the session is imported, then the subagent's transcript is imported and no `agent_metadata` entry is appended
- [ ] Given a subagent whose `.meta.json` is a directory, when the session is imported, then the call succeeds, the subagent's transcript is imported, and no `agent_metadata` entry is appended
- [ ] Given a subagent file `<id>/subagents/.jsonl`, when the session is imported, then its entries are stored under the subpath `subagents/`
- [ ] The rustdoc of `import_session_to_store` states that a non-object line is kept, that a non-object sidecar is spread into the `agent_metadata` entry, and that a sidecar that cannot be read or parsed is skipped
- [ ] The tests at `tests/session_store_helpers.rs:1501`, `:1524`, `:1602`, `:1740` and `:1787` are replaced by the tests of the criteria above, and `parity/tests.toml` names no removed test
- [ ] `parity/differences.toml` no longer holds `[behavior.import-non-object-lines]`, `[behavior.import-bare-jsonl-name]` or `[behavior.import-size-in-utf8-bytes]`
- [ ] `parity/differences.toml` has a `[behavior]` entry for the import (UTF-16 batch size, skipped unparseable lines, spread non-object sidecars, skipped unreadable sidecars) whose reason cites rule R3(a) and `session_import.py:8` and names the Python behavior it departs from at `session_import.py:111-112`, with `test` naming the test of the second criterion
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for the import: kept non-object lines, skipped unparseable lines, the UTF-16 batch size, spread sidecars, and an unreadable sidecar that no longer fails the import
- [ ] In `parity/behaviors.toml`, rows SE102, SE104, SE106 and SE213 (rule R3(a)) and rows SE105 and SE107 (rule R2) are `aligned`, with `evidence` naming the tests of the third, second, fifth and eighth criteria for the first four and of the first and ninth criteria for the last two

#### US-147: Materialize a resume from a store as TypeScript does
**Description:** As a Rust application developer who resumes sessions from a store, I want the temporary config directory built for the CLI to hold the files, keys and modes the TypeScript SDK gives it, and the store read before options are rejected, so that a resumed session finds its subagents, its OAuth configuration and its settings as it would under TypeScript, with no secret it does not need.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Rows and rule:** SE135 under R2; SE137, SE138, SE139, SE142, SE143, SE144 and SE145 under R3(a) (`session_resume.py:11` says Python mirrors TypeScript).

**Python reference:**
- `src/claude_agent_sdk/_internal/client.py:44`, `:51-52`, `:70-71` and `:81`: the store is loaded into a temporary directory before `_configure_can_use_tool` runs, and the directory is removed on every exit; `src/claude_agent_sdk/types.py:2400-2404` raises on `can_use_tool` with `permission_prompt_tool_name` (SE135).
- `src/claude_agent_sdk/_internal/session_resume.py:11`: "Mirrors the behavior of the TypeScript SDK".
- `src/claude_agent_sdk/_internal/session_resume.py:591-608`: a drive prefix and any `.` or `..` segment are rejected (SE137, SE138); `:532` (`_materialize_subkeys`) names the file from the last segment (SE139).
- `src/claude_agent_sdk/_internal/session_resume.py:392` (two stripped settings keys, SE142), `:446-447` (only `claudeAiOauth.refreshToken` removed, SE143), `:326-329` (four files copied, SE144), `:486-487` (every copy set to 0600, SE145).

**TypeScript reference:**
- `sdk.mjs` `canUseTool callback cannot be used with permissionPromptToolName`, raised after the store is loaded (SE135).
- `sdk.mjs` `let i=zm(n,s+".jsonl");if(!s||xL(s)||s.split`, then `s.split(/[\\/]/).includes("..")||!i.startsWith(n+xtt)`: only an empty or absolute subpath, a `..` segment, or a path that resolves outside the session directory is skipped; the file is the resolved `<subpath>.jsonl` (SE137, SE138, SE139).
- `sdk.mjs` `var Ptt=["enabledPlugins","extraKnownMarketplaces","additionalMarketplaces"]` (SE142).
- `sdk.mjs` `for(let o of[r.claudeAiOauth,r.hybridOauth])` and `if(r.chatHistoryOauth!==void 0)delete r.chatHistoryOauth` (SE143).
- `sdk.mjs` `await Ml(Tt(f,".config.json"),Tt(l,".config.json"))`, `for(let y of fR)if(y)await Ml(Tt(h,` (the `.claude<suffix>.json` files), `C=Tt(f,"state",b);if((await wtt(C)` (the `state/hybrid-settings<suffix>.json` files) and `fR=["","-staging-oauth","-local-oauth","-custom-oauth"]` (SE144); `claude-agent-sdk-typescript/CHANGELOG.md:556`.
- `sdk.mjs` `async function Ml(e,t,n,r){if(r)return ott(r,e,t,n);try{if(n)await Pee(t,n(await rtt(e)),{mode:384});else await ntt(e,t)}`: a file copied without a transform keeps its source mode, a transformed one gets 0600; `await $m(c,{recursive:!0,mode:448})` creates the projects directories with mode 0700 (SE145).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/control/mod.rs:809-820` (`prepare`: `for_session()` at `:814` runs before `materialize_resume_session` at `:816`) and `src/types/options.rs:390-394` (`for_session`: `validate_session_store`, then `check_can_use_tool`).
- `crates/claude-agent-rust-sdk/src/resume.rs`: `:55` (`STRIPPED_SETTINGS`), `:342` (`materialize_resume_session`), `:395-398` (`create_dir`), `:516` (`strip_settings_for_resume`), `:536` (`redact_credentials`), `:563` (`copy_auth_files`), `:694-707` (`is_safe_subpath`: `C:` at `:698`, `.` segments at `:704-706`), `:709-716` (`subkey_transcript_path`, trailing separator).
- Tests: `crates/claude-agent-rust-sdk/tests/session_resume.rs`.

**Acceptance Criteria:**
- [ ] Given a store holding session S, `resume` S, and options with both `can_use_tool` and `permission_prompt_tool_name`, when `query()` runs, then the store's `load` was called for S and the call fails with `ErrorKind::Config` (`tests/session_resume.rs`)
- [ ] Given the same options, when the call has failed, then the temporary config directory that the load created no longer exists
- [ ] Given the same options with `ClaudeSdkClient`, when `connect` runs, then the store's `load` was called for S and `connect` fails with `ErrorKind::Config`
- [ ] Given a store whose `load` fails and the same options, when `query()` runs, then the store error is returned, as the load comes first
- [ ] Given, on Unix, `list_subkeys` returning `C:foo` with one entry, when the resume is materialized, then `<session dir>/C:foo.jsonl` holds that entry
- [ ] Given, on Windows, `list_subkeys` returning `C:foo`, when the resume is materialized, then no file is written outside the session directory and the session still resumes
- [ ] Given `list_subkeys` returning `subagents/./y` with one entry, when the resume is materialized, then `<session dir>/subagents/y.jsonl` holds that entry
- [ ] Given `list_subkeys` returning `subagents/agent-z/` with one entry, when the resume is materialized, then `<session dir>/subagents/agent-z/.jsonl` holds that entry
- [ ] Given `list_subkeys` returning `subagents/../x`, when the resume is materialized, then no file is written outside or inside the session directory for it
- [ ] Given a user `settings.json` holding `additionalMarketplaces` and `model`, when the resume is materialized, then the copy holds `model` and no `additionalMarketplaces`
- [ ] Given credentials holding `claudeAiOauth.refreshToken`, `hybridOauth.refreshToken` and `chatHistoryOauth`, when the resume is materialized, then the copy holds neither refresh token and no `chatHistoryOauth`, and keeps both `accessToken` values
- [ ] Given credentials that are not valid JSON, when the resume is materialized, then they are copied unchanged
- [ ] Given `.config.json` in the caller's config directory, when the resume is materialized, then the temporary directory holds a copy of it
- [ ] Given `.claude-staging-oauth.json`, `.claude-local-oauth.json` and `.claude-custom-oauth.json` beside the caller's `.claude.json`, when the resume is materialized, then the temporary directory holds a copy of each
- [ ] Given `state/hybrid-settings.json` and `state/hybrid-settings-staging-oauth.json` in the caller's config directory, when the resume is materialized, then the temporary directory's `state/` holds a copy of each
- [ ] Given `state/hybrid-settings.json` is a directory, when the resume is materialized, then nothing is copied for it and the resume proceeds
- [ ] Given, on Unix, a caller `.claude.json` of mode 0644, when the resume is materialized, then its copy has mode 0644
- [ ] Given, on Unix, the same resume, then `projects/` and `projects/<project key>/` in the temporary directory have mode 0700, and the copied `settings.json` and `.credentials.json` have mode 0600
- [ ] `parity/differences.toml` has a `[behavior]` entry for the resume materialization (subpath rules, stripped keys, redacted credentials, copied files, modes) whose reason cites rule R3(a) and `session_resume.py:11`, with `test` naming the test of the fifth criterion
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for the order of the checks, the files copied and the secrets removed
- [ ] In `parity/behaviors.toml`, rows SE135, SE137, SE138, SE139, SE142, SE143, SE144 and SE145 are `aligned` with `evidence` naming the tests of the first, fifth, seventh, eighth, tenth, eleventh, thirteenth and seventeenth criteria

#### US-148: Mirror transcripts as the references do
**Description:** As a Rust application developer who mirrors sessions to a store, I want the mirror to keep every entry, size its batches as Python does, and end the run only after the last flush, so that the store holds exactly what the CLI wrote and the session ends as it does under the references.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-145
**Dependency notes:** Blocked by US-092 and US-145 (`SessionStoreEntry` holds any JSON value)

**Rows and rule:** SE155 and CT94 (one behavior seen from the session and the store), SE160 under R2; SE151 under R3(d) (US-092 records the TypeScript difference). Control requests answered during the flush stay as they are under R4 (timing only).

**Python reference:**
- `src/claude_agent_sdk/_internal/query.py:509-516`: on a `result`, the reader awaits the mirror flush (`:514`) before it records the result and decides the end of the run (SE155, CT94).
- `src/claude_agent_sdk/_internal/query.py:485-488`: the entries of a `transcript_mirror` frame are enqueued as they are, objects or not (SE160).
- `src/claude_agent_sdk/_internal/transcript_mirror_batcher.py:81`: `size = len(json.dumps(entries))`, ASCII-escaped with `, ` and `: ` separators (SE151).

**TypeScript reference:**
- `sdk.mjs` `if(e.type==="result"){if(this.transcriptMirrorBatcher)await this.transcriptMirrorBatcher.flush()` and `await this.transcriptMirrorBatcher.flush();let t=e.is_error` (SE155, CT94).
- `sdk.mjs` `this.transcriptMirrorBatcher?.enqueue(e.filePath,e.entries);continue` (SE160).
- `sdk.mjs` `enqueue(e,t){let n=ie(t).length`: compact JSON, UTF-16 code units (SE151, the TypeScript difference).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/control/mod.rs:32-36` (module docs) and `:695-710` (the flush is spawned, then `shared.run.observe_result()` runs at once); `src/control/run_end.rs:168-180` (`observe_result`).
- `crates/claude-agent-rust-sdk/src/mirror.rs:176-191` (non-object entries dropped), `:258-266` (`enqueue`: compact UTF-8 size), `:424` (`the_byte_threshold_counts_the_utf8_bytes_of_the_compact_frame`).
- Guards kept under R0, which this story leaves unchanged (US-093 records rows SE121 and SE159): `crates/claude-agent-rust-sdk/src/sessions/store.rs:333-340` (`is_single_segment`, `[behavior.store-agent-id-segment]`) and `src/session_store.rs:89-92` (real-path matching of mirror frames, `[behavior.mirror-canonical-projects-dir]`).
- `parity/differences.toml`: `[behavior.control-routed-past-unread-messages]` (`:400-408`), `[behavior.mirror-size-in-utf8-bytes]` (`:710`), `[behavior.run-end-before-mirror-flush]` (`:900`), `[behavior.mirror-non-object-entries]` (`:920`).
- Tests: `crates/claude-agent-rust-sdk/tests/transcript_mirror.rs:521` (`the_run_ends_at_the_result_while_the_flush_still_runs_and_the_result_waits_for_it`), `:571` (`a_mirrored_entry_that_is_not_an_object_is_left_out_and_the_others_are_stored`).

**Acceptance Criteria:**
- [ ] Given the mock transport, a one-shot `query()` with a store whose `append` blocks until released, and a `transcript_mirror` frame followed by a `result`, when the result arrives, then the transport's input stays open until the append is released (`tests/transcript_mirror.rs`)
- [ ] Given the same session, when the append is released, then the input is closed and the application receives the result after the store holds the entries
- [ ] Given a store whose `append` fails every attempt, when the result arrives, then the application receives the `mirror_error` message before the result, and the input is closed only after it
- [ ] Given a `can_use_tool` request that arrives while the flush runs, when the callback answers, then the answer is written before the flush ends
- [ ] Given a frame whose entries are `{"type":"user","uuid":"a"}`, `5` and `"x"`, when it is mirrored, then the store receives the three entries in that order
- [ ] Given the batched mirror and one frame of 200,000 CJK characters (about 600 KB of UTF-8, over 1,048,576 characters once ASCII-escaped), when it is enqueued, then a background flush starts before any result (`src/mirror.rs`, replacing the test at `:424`)
- [ ] Given a frame whose compact JSON is under 1,048,576 bytes and whose `json.dumps` form, with `, ` and `: ` separators, is over it, when it is enqueued, then a background flush starts
- [ ] Given a frame whose `json.dumps` form is under 1,048,576 characters, when it is enqueued, then the store receives nothing before the result
- [ ] Given a store whose `append` blocks and a `ClaudeSdkClient` dropped while the flush runs, when the drop is handled, then the CLI process is ended as today and nothing waits on the flush (the guard of R0(e) stays)
- [ ] The module docs at `src/control/mod.rs:32-36` state that the reader awaits the flush before it records the result and decides the end of the run, and that control traffic is still routed during the flush
- [ ] The tests at `tests/transcript_mirror.rs:521` and `:571` are replaced by the tests of the criteria above, and `parity/tests.toml` names no removed test
- [ ] `parity/differences.toml` no longer holds `[behavior.run-end-before-mirror-flush]`, `[behavior.mirror-non-object-entries]` or `[behavior.mirror-size-in-utf8-bytes]`, and the `rust` text of `[behavior.control-routed-past-unread-messages]` names none of them
- [ ] `parity/differences.toml` has a `[behavior]` entry for control requests answered while the reader awaits the mirror flush (Python and TypeScript read them only after the flush) whose reason cites rule R4: only the timing of the answer differs, and the frames sent to the CLI and their order stay the same; its `test` names the test of the fourth criterion
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` for the end of the run after the flush, the kept non-object entries and the batch size
- [ ] In `parity/behaviors.toml`, rows SE155, CT94, SE160 and SE151 are `aligned` with `evidence` naming the tests of the first, first, fifth and sixth criteria

#### US-149: Add four TypeScript session-store conformance checks
**Description:** As a developer who writes a `SessionStore` adapter in Rust, I want the crate's conformance suite to hold the checks of the TypeScript suite that the reference stores pass, so that an adapter that passes in Rust also meets them.

**Priority:** P1
**Size:** S
**Dependencies:** Blocked by US-092

**Rows and rule:** no ledger row. The four checks CF2 to CF5 are conformance-suite coverage, and the Rust store already passes them: nested values (`:71`), a subpath loaded from an empty store (`:79`), a session holding only a subpath left out of `list_sessions` (`:135-140`), and `list_subkeys` with no main transcript (`:194-201`). The fresh-key check of `:90-93` (`append([])` on a key never written creates nothing) is left out: R2 applied to the two implementations keeps "create the entry", which Rust already does; the Python suite checks the no-op only after a first append, so the two suites disagree on a key never written; and the Python, TypeScript and Rust in-memory stores all fail it. This story does not change `InMemorySessionStore`.

**Python reference:**
- `src/claude_agent_sdk/testing/session_store_conformance.py:109-113`: contract 4, "append([]) is a no-op", checked only after a first append.
- `src/claude_agent_sdk/_internal/session_store.py:64-66`: `self._store.setdefault(k, []).extend(entries)` creates an entry for an empty append.

**TypeScript reference:**
- `claude-agent-sdk-typescript/examples/session-stores/shared/conformance.ts:71`, `:79`, `:135-140` and `:194-201`: the four checks taken; `:90-93`: the fresh-key check left out. The suite runs against the Redis, Postgres and S3 example adapters (`claude-agent-sdk-typescript/examples/session-stores/redis/test/conformance.live.test.ts:20`).
- `sdk.mjs` `r=this.store.get(n)??[];r.push(...t),this.store.set(n,r)`: the TypeScript in-memory store also creates an entry for an empty append.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/testing/conformance.rs`: contracts 1 (`:177-185`), 2 (`:187-202`), 8 (`:299-324`), 12 (`:551-592`), and 4 (`:222-229`, which stays as it is); contract numbers follow Python (1 to 14, `:19`).
- `crates/claude-agent-rust-sdk/src/session_store/memory.rs:116-138` (`append`, which creates an entry for an empty append and stays as it is).
- Tests: `crates/claude-agent-rust-sdk/tests/session_store.rs:32` (the suite against `InMemorySessionStore`).

**Acceptance Criteria:**
- [ ] Contract 1 appends an entry holding `{"n":1,"nested":{"x":[1,2]}}`, and a store that drops nested values fails it with `contract == 1` (`tests/session_store.rs`)
- [ ] Contract 2 loads the subpath `subagents/a` from a store where nothing was appended, and a store that answers `Some(vec![])` fails it with `contract == 2`
- [ ] Contract 8 appends only to `subagents/x` of a session and expects `list_sessions` not to list that session, and a store that lists it fails with `contract == 8`
- [ ] Contract 12 appends two subpaths of a session whose main transcript was never written and expects `list_subkeys` to return both, and a store that returns neither fails with `contract == 12`
- [ ] Contract 4 still checks `append([])` only after a first append, and `InMemorySessionStore` still creates an entry when `append` receives `[]` for a key never written
- [ ] `run_session_store_conformance` passes against `InMemorySessionStore`, and contract numbers stay 1 to 14
- [ ] The rustdoc of `run_session_store_conformance` names `conformance.ts` and the four checks taken from it, and states that the fresh-key check of `conformance.ts:90-93` is left out because the Python, TypeScript and Rust in-memory stores all fail it
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased` for the four checks

---

### EP-032: TypeScript-only launch options

Every launch option of TypeScript SDK 0.3.335 that clause R5 keeps reaches the CLI the way TypeScript sends it, behind an opt-in: a flag on the command line, a key of the initialize request, a variable of the environment, a plugin list, a system prompt in sections, or a process the application starts itself. With default options the command line, the environment, and the initialize request stay exactly as they are today, so no Python-parity case moves.

**Definition of Done:**
- Each option of the epic is sent in the form TypeScript 0.3.335 sends it (flag spelling and value form, initialize key, environment variable), shown by a test against the fake CLI or the mock transport.
- With default options, the command line, the environment, and the initialize request equal today's, and every existing parity case still matches Python.
- The pinned CLI accepts the new flags, the new initialize keys, and the `systemPrompt` list of US-154 in offline tests (`tests/offline_cli.rs`, no API call).
- In `parity/behaviors.toml`, the `[features]` entries TS-032, TS-043, TS-044, TS-049, TS-050, TS-057, TS-065, TS-072, TS-073, TS-093, TS-094, TS-096, TS-097 (its `skipMcpDiscovery` part), TS-098, TS-099, TS-100, TS-107, TS-110, TS-111, TS-114 (its list forms), TS-115 and TS-116, and the rows TS1, TS2, TS11, TS12, TS18, TR31 and SE207, are `aligned`.
- `docs/migration.md:233-234` no longer calls the TypeScript-only features out of scope, and a new section lists each option of the epic with its TypeScript name.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`):
- **Folders:** `src/claude_agent_sdk/` (`types.py`) and `src/claude_agent_sdk/_internal/transport/` (`subprocess_cli.py`).
- **No Python counterpart:** none of these options exists in Python. A Python program passes unknown flags through `extra_args` (`src/claude_agent_sdk/types.py:2600`, written by `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:689-704`) and variables through `env`, merged over the inherited environment (`src/claude_agent_sdk/_internal/transport/subprocess_cli.py:764-770`).

**TypeScript reference** (`@anthropic-ai/claude-agent-sdk@0.3.335`, local copy `/home/arthur/.cache/claude-sdk-rust-audit/upstream/ts-335/package/`):
- `sdk.d.ts:1693-2684`: the `Options` type, where each option of this epic is documented.
- `sdk.mjs` `` function it(e,t){return`${e}=${t}`} ``: TypeScript writes a flag with a value in the equals form.
- `sdk.mjs` `function ib(e,t){let n=String(t);if(n.length>1&&n.startsWith("-"))`: the two-argument form, used for `--managed-settings`, falls back to the equals form for a dash-leading value.

**Rust starting point** (paths under `crates/claude-agent-rust-sdk/`):
- `src/transport/command.rs:43-241` (`build_arguments`), `src/transport/environment.rs:231-279` (`build_environment`), `src/control/initialize.rs:176-208` (`initialize_request`).
- The option pattern of `forward_subagent_text` in `src/types/options.rs`: field `:116`, `Debug` `:211` and `:266`, `Default` `:323`, setter `:585-586`.
- `docs/migration.md:233-234`: "The TypeScript-only features (`startup`, `prewarm`, `setMcpServers`, and similar) are out of scope, as they are for the Python SDK."

#### US-150: Launch flags
**Description:** As a Rust application developer, I want the launch options the TypeScript SDK adds (a main-thread agent, a project config root, no session persistence, who answers permission prompts, the bypass switch, managed settings, debug logging) as typed options so that I do not hand-write their flags in `extra_args`.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Python reference:**
- **No Python counterpart** for any of the eight options; a Python program writes these flags through `extra_args` (`src/claude_agent_sdk/types.py:2600`, `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:689-704`).
- `src/claude_agent_sdk/types.py:2866` (`session_store`): with no option that turns persistence off, Python has no check that pairs the two (row SE207).

**TypeScript reference:**
- `sdk.d.ts:1704-1713` (`projectConfigRoot`), `:1714-1732` (`agent`), `:1985-1992` (`persistSession`, default `true`), `:2200-2204` (`allowDangerouslySkipPermissions`), `:2210-2218` (`permissionPrompts`, `'host' | 'none'`), `:2437-2477` (`managedSettings`), `:2515-2527` (`debug`, `debugFile`).
- `sdk.mjs` flag forms:
  - `if(t!==void 0)Z.push(it("--project-config-root",t))`
  - `if(n)Z.push(it("--agent",n))` (an empty name sends nothing)
  - `if(this.options.persistSession===!1)Z.push("--no-session-persistence")`
  - `if(y)Z.push("--allow-dangerously-skip-permissions")`
  - `if(C)Z.push(it("--permission-prompts",C))`
  - `Z.push(...ib("--managed-settings",this.options.managedSettings))`, fed `managedSettings:l&&!Cb?ie(l):void 0` (the object as JSON text)
  - `if(this.options.debugFile)Z.push(it("--debug-file",this.options.debugFile))`, then `else if(this.options.debug)Z.push("--debug")` (the file wins)
- `sdk.mjs` `if(fn&&pn===!1)throw Error("sessionStore cannot be used with persistSession: false` (row SE207).
- `claude-agent-sdk-typescript/CHANGELOG.md:570` (the bypass flag only allows a later switch to `bypassPermissions`), `:637` (`permissionPrompts: 'none'`), `:1321` (`managedSettings`), `:1720` (`debug`, `debugFile`).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/command.rs:193-202` (the `extra_args` loop, where these flags go today), `:243-255` (`Arguments::flag` and `Arguments::pair`).
- `src/types/options.rs:444-455` (`validate_session_store`), run by `build` (`:726-730`) and by `for_session` at connect (`:390-394`).
- `src/types/options.rs:252-255` and `src/types/redact.rs` (`settings` printed redacted, the model for `managed_settings`).
- `src/types/options.rs:21-25`: the rustdoc says every field has the Python default.
- Tests: `tests/command.rs:205` (equals-form flags), `tests/offline_cli.rs:116` (options checked against the pinned CLI).

**Acceptance Criteria:**
- [ ] Given `ClaudeAgentOptions`, when a program sets the new options through the builder, then the setters `agent`, `project_config_root`, `persist_session` (default `true`), `allow_dangerously_skip_permissions`, `permission_prompts`, `managed_settings` (a JSON object, `serde_json::Map`), `debug`, and `debug_file` exist, each documented with the TypeScript option it ports
- [ ] Given the new `PermissionPrompts` enum, when it is declared, then it goes through `wire_enum!`, so `"host"` and `"none"` map to named variants and any other text to `Unknown`
- [ ] Given default options, when the command line is built, then it equals today's: none of the eight flags of this story appears (test in `tests/command.rs`)
- [ ] Given `agent("reviewer")`, when the command line is built, then it holds the single argument `--agent=reviewer`
- [ ] Given `agent("")`, when the command line is built, then it holds no `--agent` argument, as TypeScript sends none for an empty name
- [ ] Given `agent("-x")`, when the command line is built, then `--agent=-x` is one argument, so the dash-leading value cannot be read as a flag of its own
- [ ] Given `project_config_root("/repo/main")`, when the command line is built, then it holds `--project-config-root=/repo/main`
- [ ] Given `persist_session(false)`, when the command line is built, then it holds the bare flag `--no-session-persistence`
- [ ] Given `persist_session(false)` and a `session_store`, when `build()` runs, then it fails with `ErrorKind::Config` whose message names `session_store` and `persist_session`
- [ ] Given the same two fields set directly on the struct, so that `build()` never ran, when `connect` runs, then it fails with the same error before any process starts
- [ ] Given `allow_dangerously_skip_permissions(true)`, when the command line is built, then it holds the bare flag `--allow-dangerously-skip-permissions`
- [ ] Given `permission_prompts(PermissionPrompts::Host)` or the variant for `"none"`, when the command line is built, then it holds `--permission-prompts=host` or `--permission-prompts=none`
- [ ] Given `managed_settings` holding `{"sandbox":{"network":{"allowManagedDomainsOnly":true}}}`, when the command line is built, then `--managed-settings` is followed by that object as compact JSON text in the next argument
- [ ] Given `managed_settings`, when the options are printed with `{:?}`, then the value prints as `<redacted>`
- [ ] Given `debug(true)`, when the command line is built, then it holds the bare flag `--debug`
- [ ] Given `debug_file("/tmp/cli.log")`, when the command line is built, then it holds `--debug-file=/tmp/cli.log`
- [ ] Given both `debug(true)` and `debug_file`, when the command line is built, then it holds `--debug-file=<path>` and no bare `--debug`, as TypeScript sends only the file
- [ ] Given the pinned CLI and every option of this story (an agent defined in `agents`, a temporary directory as project config root, prompts `none`, managed settings `{}`, a debug file in a temporary directory, no persistence, the bypass switch), when a client connects in `tests/offline_cli.rs`, then the handshake succeeds
- [ ] Given that offline session, when the handshake is done, then the debug file exists and is not empty
- [ ] Given `docs/migration.md:233-234`, when this story lands, then the line states that TypeScript-only features that are stable public API and run over stdio are opt-in options and methods, listed in a new section "TypeScript-only options and methods", and that `prewarm` (`@alpha`), the browser SDK, the bridge, and remote sessions stay out of scope
- [ ] Given that new section, when this story lands, then it lists the eight options of this story, each with its TypeScript name
- [ ] Given the rustdoc of `ClaudeAgentOptions` (`src/types/options.rs:21-25`), when this story lands, then it says that the fields only TypeScript has default to sending nothing
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased` naming the eight options
- [ ] In `parity/behaviors.toml`, `[features.TS-049]`, `[features.TS-050]`, `[features.TS-073]`, `[features.TS-094]`, `[features.TS-096]`, `[features.TS-107]`, `[features.TS-110]` and `[features.TS-111]` are `aligned` with `evidence` naming the command-line tests of this story
- [ ] In `parity/behaviors.toml`, row SE207 moves from `excluded` to `aligned`, with `rule = "R5"` and `evidence` naming the test of the `build()` refusal

#### US-151: AskUserQuestion configuration and an empty environment
**Description:** As a Rust application developer, I want to choose the format of AskUserQuestion previews and to start the CLI from an environment I list myself, so that a web host gets HTML previews and a host that curates the environment does not leak every inherited variable to the CLI and its tools.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:764-770`: the environment is `os.environ` without `CLAUDECODE`, then `CLAUDE_CODE_ENTRYPOINT`, then `options.env`, then the SDK version; nothing starts it empty.
- `src/claude_agent_sdk/types.py:2583-2586`: `env` is documented as merged over the parent's environment.
- **No Python counterpart** for `toolConfig`: a Python program sets `CLAUDE_CODE_QUESTION_PREVIEW_FORMAT` in `env`.

**TypeScript reference:**
- `sdk.d.ts:1817-1835`: when `env` is set it replaces the subprocess environment entirely; `PATH` and `HOME` are not inherited.
- `sdk.d.ts:1869-1879` (`toolConfig`) and `:10986-11002` (`ToolConfig`): `askUserQuestion.previewFormat`, `'markdown' | 'html'`, is the only public field.
- `sdk.mjs` `Nt=M?{...M}:{...process.env}`: the base is `env` when given, else the inherited environment.
- `sdk.mjs` `if(!Nt.CLAUDE_CODE_ENTRYPOINT)Nt.CLAUDE_CODE_ENTRYPOINT="sdk-ts"`: the SDK's own variables are still added to a replacing `env`.
- `sdk.mjs` `if(Ye?.askUserQuestion?.previewFormat)Nt.CLAUDE_CODE_QUESTION_PREVIEW_FORMAT=`: set after `env`, so the option wins over an `env` entry.
- `sdk.mjs` `"CLAUDE_CODE_AGENT_PROGRESS_SUMMARIES"]])` with `else if(!M){for(let wo of Object.keys(Nt))if(wo.toUpperCase()===Cn)delete Nt[wo]}`: without `env`, TypeScript deletes inherited `CLAUDE_CODE_QUESTION_EXTENDED`, `CLAUDE_CODE_QUESTION_OPTIONAL_DESCRIPTIONS` and `CLAUDE_CODE_AGENT_PROGRESS_SUMMARIES`. Row TS18 keeps Python's behavior there (R3(d)): nothing is deleted.
- `sdk.mjs` `[Ye?.askUserQuestion?.extendedQuestions,"CLAUDE_CODE_QUESTION_EXTENDED"]`: `extendedQuestions` and `optionalDescriptions` set the other two variables, but `sdk.d.ts` declares neither, so they are not public API and stay out (R5).
- `claude-agent-sdk-typescript/CHANGELOG.md:1345` (`env` replaces `process.env` again), `:1569` (`previewFormat`).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/environment.rs:231-279` (`build_environment`), `:238-246` (inherited variables first, then `options.env`, then the SDK version).
- `src/transport/subprocess.rs:514-525`: `std::env::vars_os()` is passed in, then `env_clear` and `envs`.
- `src/types/options.rs:78-80`: `env` documented as "merged over the inherited environment".
- Tests: `tests/process_env.rs` (variables reported by the fake CLI through `report_env`).

**Acceptance Criteria:**
- [ ] Given `ClaudeAgentOptions`, when a program sets `tool_config`, then `ToolConfig` and `AskUserQuestionConfig` are `#[non_exhaustive]` structs built with `new()` and setters, and `PreviewFormat` goes through `wire_enum!` with `"markdown"` and `"html"`
- [ ] Given `tool_config` with the preview format `html`, when the CLI starts, then its environment holds `CLAUDE_CODE_QUESTION_PREVIEW_FORMAT=html` (test in `tests/process_env.rs`)
- [ ] Given that option and `env_var("CLAUDE_CODE_QUESTION_PREVIEW_FORMAT", "markdown")`, when the CLI starts, then it receives `html`, the option being applied after `env` as TypeScript applies it
- [ ] Given a `ToolConfig` whose AskUserQuestion part sets no preview format, when the CLI starts, then the SDK sets no `CLAUDE_CODE_QUESTION_PREVIEW_FORMAT` and an inherited value reaches the CLI unchanged
- [ ] Given no replacing environment and inherited `CLAUDE_CODE_AGENT_PROGRESS_SUMMARIES=1` and `CLAUDE_CODE_QUESTION_EXTENDED=1` (set in the fake CLI scenario's parent environment, never through a process-wide setter), when the CLI starts, then both reach it unchanged, as Python passes them (R3(d); TypeScript deletes them)
- [ ] Given `ClaudeAgentOptions`, when a program builds options, then `inherit_env` exists with default `true` and a builder setter, and the rustdoc of `env` and `inherit_env` describes both modes and names the TypeScript `env` option
- [ ] Given `crates/fake-claude`, when a scenario asks for it with a new key, then the init frame reports the names of every variable the stand-in received, and every existing key and exit code stays as it is
- [ ] Given `inherit_env(false)`, `env_var("ONLY", "1")` and a `cwd`, when the fake CLI starts on Unix, then the names of its variables are exactly `ONLY`, `CLAUDE_CODE_ENTRYPOINT`, `CLAUDE_AGENT_SDK_VERSION`, `CLAUDE_CODE_SDK_READS_SESSION_STATE` and `PWD`, with no `PATH` (test in `tests/process_env.rs`, `cfg(unix)`)
- [ ] Given the same options and an `env` without `PATH` or `SystemRoot`, when the fake CLI starts on Windows, then the names of its variables are exactly the same five: the SDK adds neither `PATH` nor `SystemRoot` (test in `tests/process_env.rs`, `cfg(windows)`)
- [ ] Given `inherit_env(false)` and a CLI that exits before the handshake, as a CLI that cannot run without `PATH` or `SystemRoot` would (a fake CLI scenario that writes to stderr and exits with code 1), when a client connects, then it fails with `ErrorKind::Process` carrying exit code 1, as such a failure does today
- [ ] Given `inherit_env(false)`, when the CLI starts, then `CLAUDE_CODE_ENTRYPOINT`, `CLAUDE_AGENT_SDK_VERSION` and `CLAUDE_CODE_SDK_READS_SESSION_STATE` are still set as today, as TypeScript adds its own variables to a replacing `env`
- [ ] Given default options, when the CLI starts, then its environment equals today's
- [ ] Given the "TypeScript-only options and methods" section of `docs/migration.md`, when this story lands, then it maps `toolConfig` to `tool_config` and the replacing `env` to `inherit_env(false)`
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased` naming `tool_config` and `inherit_env`
- [ ] In `parity/behaviors.toml`, `[features.TS-065]` and rows TS18 and TR31 are `aligned` with `evidence` naming the environment tests of this story

#### US-152: Configuration sent in the initialize request
**Description:** As a Rust application developer, I want to set tool aliases, plan-mode instructions, the session title, prompt suggestions, subagent progress summaries, and the per-task stop declaration, so that the CLI receives them in the initialize request as the TypeScript SDK sends them.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Python reference:**
- `src/claude_agent_sdk/_internal/query.py:375-391`: the keys Python sends in the initialize request (`subtype`, `hooks`, `agents`, `excludeDynamicSections`, `systemPromptSnapshot`, `skills`, `forwardSubagentText`); none of these six.
- **No Python counterpart** for any of the six options.

**TypeScript reference:**
- `sdk.d.ts:1777-1802` (`toolAliases`), `:1963-1982` (`perTaskStopAffordance`), `:2193-2199` (`planModeInstructions`), `:2254-2270` (`promptSuggestions`), `:2271-2288` (`agentProgressSummaries`), `:2653-2661` (`title`).
- `sdk.mjs`, keys of the initialize request in this order, each sent when the option is defined (JSON drops `undefined` and keeps `false`): `planModeInstructions:this.initConfig?.planModeInstructions`, `toolAliases:this.initConfig?.toolAliases`, `title:this.initConfig?.title`, `promptSuggestions:this.initConfig?.promptSuggestions`, `agentProgressSummaries:this.initConfig?.agentProgressSummaries`, `perTaskStopAffordance:this.initConfig?.perTaskStopAffordance`.
- `claude-agent-sdk-typescript/CHANGELOG.md:705` (`perTaskStopAffordance`), `:1346` (`title`), `:1552` (`agentProgressSummaries`), `:748` (the `prompt_suggestion` messages near a usage limit; `:988` adds the option to the browser SDK only).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/control/initialize.rs:176-208` (`initialize_request`), `:197-199` (`forwardSubagentText`, the pattern).
- `src/types/message.rs:677-696`: `TaskProgressMessage` has no `summary` field; the raw frame is in `data`.
- Tests: `tests/control_protocol.rs:84` (`forward_subagent_text_is_sent_only_when_enabled`), `tests/common/mock.rs:234` (`initialize_request`).

**Acceptance Criteria:**
- [ ] Given `ClaudeAgentOptions`, when a program builds options, then the fields `tool_aliases` (`Option<IndexMap<String, String>>`), `plan_mode_instructions`, `title`, `prompt_suggestions`, `agent_progress_summaries`, and `per_task_stop_affordance` (the last three `Option<bool>`) exist, each with a builder setter
- [ ] Given default options, when a client connects over the mock transport, then the initialize request equals today's: none of the six keys appears (test in `tests/control_protocol.rs`)
- [ ] Given each option set, when a client connects, then the initialize request carries `toolAliases`, `planModeInstructions`, `title`, `promptSuggestions`, `agentProgressSummaries` and `perTaskStopAffordance` with the values given
- [ ] Given `prompt_suggestions(false)`, `agent_progress_summaries(false)` or `per_task_stop_affordance(false)`, when a client connects, then the key is sent with `false`, as TypeScript sends a defined `false`
- [ ] Given tool aliases `{"Bash": "mcp__workspace__bash", "Read": "mcp__workspace__read"}`, when a client connects, then `toolAliases` keeps that key order
- [ ] Given all six options, when a client connects, then, with the default `preserve-order` feature, the six keys come after `forwardSubagentText` and before `mcpServers`, in TypeScript's relative order: `planModeInstructions`, `toolAliases`, `title`, `promptSuggestions`, `agentProgressSummaries`, then `supportedDialogKinds` when US-165 sends it, then `perTaskStopAffordance`, as the TypeScript builder writes them (`sdk.mjs` `supportedDialogKinds:this.initConfig?.supportedDialogKinds,perTaskStopAffordance`)
- [ ] Given a custom transport through `query_with_transport`, when the query starts, then the initialize request carries the keys of the options set
- [ ] Given a CLI that predates the keys and answers the initialize request with `{}`, when a client connects, then the session proceeds, as TypeScript's does
- [ ] Given `agent_progress_summaries(true)` and a `task_progress` frame carrying `summary`, when the application reads it, then the summary is in `TaskProgressMessage::data`
- [ ] Given `prompt_suggestions(true)` and a `prompt_suggestion` frame after the result, when the application reads `receive_messages`, then the frame arrives as `Message::Unknown` with its raw JSON
- [ ] Given the pinned CLI and all six options, when a client connects in `tests/offline_cli.rs`, then the handshake succeeds
- [ ] Given the "TypeScript-only options and methods" section of `docs/migration.md`, when this story lands, then it lists the six options with their TypeScript names
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased` naming the six options
- [ ] In `parity/behaviors.toml`, `[features.TS-057]`, `[features.TS-072]`, `[features.TS-093]`, `[features.TS-099]`, `[features.TS-100]` and `[features.TS-115]` are `aligned` with `evidence` naming the initialize-request tests of this story

#### US-153: Plugin delivery and plugins without MCP discovery
**Description:** As a Rust application developer, I want to load a plugin without its MCP servers and to send my plugins in the initialize request, so that my host can own a plugin's MCP connections and the command line does not grow with the plugin count, which made the CLI fail to start on Windows with many plugins (`claude-agent-sdk-typescript/CHANGELOG.md:620`).

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:681-687`: one `--plugin-dir <path>` per local plugin; another type raises.
- `src/claude_agent_sdk/types.py:1140-1147` (`SdkPluginConfig`: `type` and `path` only) and `:2806` (`plugins`).
- **No Python counterpart** for `skipMcpDiscovery` or for a plugin delivery.

**TypeScript reference:**
- `sdk.d.ts:6409-6423` (`SdkPluginConfig.skipMcpDiscovery`), `:2219-2248` (`plugins`; `pluginDelivery`, `'argv'` by default, `'initialize'` needing CLI 2.1.261, reported by `plugins_applied`), `:5207` (`plugins_applied` in the initialize response).
- `sdk.mjs` `me.skipMcpDiscovery?it("--plugin-dir-no-mcp",me.path):it("--plugin-dir",me.path)`.
- `sdk.mjs` `if(!j&&M&&M.length>0)for(let me of M)`: no plugin flag with initialize delivery, and the type check runs only on that argv path.
- `sdk.mjs` `jL=Hl==="initialize"&&Co!==void 0&&Co.length>0` and `plugins:jL?Co:kb.length>0?kb:void 0`: the list as given, only when it is not empty.
- `sdk.mjs` `if(j||this.options.managedSettingsViaInitialize`: one `--await-initialize` for every initialize delivery.
- `sdk.mjs` `` reported plugins_applied=${String(o.plugins_applied)} ``: a warning; the session goes on.
- `sdk.mjs` `pluginDelivery:Hl="argv"` (the default).
- `sdk.mjs` `workspaceTrust:this.initConfig?.workspaceTrust,plugins:this.initConfig?.plugins` and `disallowedTools:this.initConfig?.disallowedTools,mcpServers:this.initConfig?.mcpServers}`: in the initialize request, `plugins` comes after `perTaskStopAffordance` and the keys after it, and before `mcpServers`.
- `claude-agent-sdk-typescript/CHANGELOG.md:620` (`pluginDelivery: 'initialize'`, which fixes Windows start failures with many plugins), `:1083` (`skipMcpDiscovery`).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/command.rs:184-191` (the plugin loop), `:130-152` (`--await-initialize` for MCP servers).
- `src/types/config.rs:873-910` (`SdkPluginType`, `SdkPluginConfig`), `:738-776` (`McpServersDelivery`, the model for the new enum).
- `src/control/mod.rs:869-897` (`initialize` and its checks), `:907-932` (`check_mcp_servers_applied`, the model for `plugins_applied`), `:941-964` (`initialize_failure`, which appends the MCP hint).
- `crates/fake-claude/src/scenario.rs:26-32` (`auto_reply` answers `mcp_servers_applied`).
- Tests: `tests/command.rs`, `tests/offline_cli.rs:236` (initialize delivery checked against the pinned CLI).

**Acceptance Criteria:**
- [ ] Given `SdkPluginConfig`, when a program calls the new setter `skip_mcp_discovery(true)`, then the field is serialized as `"skipMcpDiscovery": true`, and left out when unset
- [ ] Given `ClaudeAgentOptions`, when a program builds options, then `plugin_delivery` holds a new `#[non_exhaustive]` enum `PluginDelivery { Argv, Initialize }` with `Argv` as the default and a builder setter
- [ ] Given a local plugin with `skip_mcp_discovery(true)`, when the command line is built, then it holds `--plugin-dir-no-mcp=<path>` and no `--plugin-dir` for that plugin
- [ ] Given two plugins with `skip_mcp_discovery(true)`, when the command line is built, then it holds both `--plugin-dir-no-mcp=` arguments, where an `extra_args` entry could hold only one
- [ ] Given a plugin whose `skip_mcp_discovery` is unset or `false`, when the command line is built, then its arguments equal today's `--plugin-dir <path>`
- [ ] Given default options with plugins, when the session starts, then the command line and the initialize request equal today's
- [ ] Given `PluginDelivery::Initialize` and two plugins, when the command line is built, then it holds `--await-initialize` and neither `--plugin-dir` nor `--plugin-dir-no-mcp`
- [ ] Given the same options, when a client connects over the mock transport, then the initialize request holds `"plugins"` with both entries in the order given, in the wire form of `SdkPluginConfig`
- [ ] Given the same options and an HTTP MCP server delivered by initialize, when a client connects, then, with the default `preserve-order` feature, `plugins` comes after the keys of US-152 and before `mcpServers`, where TypeScript writes it
- [ ] Given `PluginDelivery::Initialize` and no plugin, when the session starts, then the command line and the initialize request equal today's (no `--await-initialize`, no `plugins` key)
- [ ] Given plugins by initialize and a stdio MCP server with the default MCP delivery, when the command line is built, then `--await-initialize` appears once
- [ ] Given plugins by initialize and a response with `"plugins_applied": true`, when the client connects, then the session proceeds with no warning
- [ ] Given plugins by initialize and a response with `"plugins_applied": false` or without the key, when the client connects, then the session proceeds and one warning names the number of plugins sent and says the process runs with the plugins it was launched with
- [ ] Given plugins by initialize, no MCP server by initialize, and a CLI that exits with stderr `error: unknown option '--await-initialize'`, when the client connects, then the error keeps kind `ErrorKind::Process` with that stderr and carries no MCP delivery hint, as TypeScript adds it only for MCP servers
- [ ] Given `PluginDelivery::Argv` and a plugin of an unknown type, when the command line is built, then it fails with `ErrorKind::Config` "Unsupported plugin type", as today
- [ ] Given `PluginDelivery::Initialize` and a plugin of an unknown type, when a client connects, then the entry is sent as given, since TypeScript checks the type only on the argv path
- [ ] Given `crates/fake-claude` with `auto_reply`, when an initialize request carries `plugins`, then it answers `plugins_applied`, `true` when the process was started with `--await-initialize` and `false` otherwise, and every existing answer stays as it is
- [ ] Given the pinned CLI and a fixture plugin directory sent by `PluginDelivery::Initialize`, when a client connects in `tests/offline_cli.rs`, then the response carries `"plugins_applied": true`
- [ ] Given that offline session, when the init message arrives, then its `plugins` list names the fixture plugin
- [ ] Given the "TypeScript-only options and methods" section of `docs/migration.md`, when this story lands, then it lists `skipMcpDiscovery` and `pluginDelivery` with their Rust names and the minimum CLI version 2.1.261 for initialize delivery
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased` naming `skip_mcp_discovery` and `plugin_delivery`
- [ ] In `parity/behaviors.toml`, `[features.TS-098]`, `[features.TS-097]` (its `skipMcpDiscovery` part), and rows TS11 and TS12 are `aligned` with `evidence` naming the tests of this story

#### US-154: A system prompt made of sections
**Description:** As a Rust application developer, I want to give the system prompt as a list of sections, with the dynamic boundary marker between the static part and the session-specific part, so that the static prefix can be cached across sessions as the TypeScript SDK allows.

**Priority:** P1
**Size:** S
**Dependencies:** Blocked by US-092, US-117
**Dependency notes:** Blocked by US-092, US-117 (the system prompt in the initialize request)

**Python reference:**
- `src/claude_agent_sdk/types.py:2455`: `system_prompt` is `str | SystemPromptPreset | SystemPromptCustom | SystemPromptFile | None`; there is no list form.
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:525-534`: a text or custom prompt goes in `--system-prompt`, where a Python program can write the marker only as a line of the text.

**TypeScript reference:**
- `sdk.d.ts:10890-10899`: `SYSTEM_PROMPT_DYNAMIC_BOUNDARY = "__SYSTEM_PROMPT_DYNAMIC_BOUNDARY__"`, a standalone element of a `string[]` prompt or a line of its own in a string.
- `sdk.d.ts:2642-2652`: `systemPrompt?: string | string[] | { type: 'custom'; prompt: string | string[]; snapshot?: boolean } | ...`.
- `sdk.mjs` `else if(Array.isArray(i))m=i;else if(i.type==="custom")m=i.prompt` and `systemPrompt:typeof this.initConfig?.systemPrompt==="string"?[this.initConfig.systemPrompt]`: a list goes in the initialize request as given.
- `claude-agent-sdk-typescript/CHANGELOG.md:739` (the marker in an array prompt fixed for Bedrock, Vertex, Foundry and gateways), `:2099` (`systemPrompt`).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/types/config.rs:93-115` (`SystemPromptCustom`, `prompt: String`), `:133-145` (`SystemPrompt`, `#[non_exhaustive]`).
- `src/transport/command.rs:51-61` (today's command-line delivery, which US-117 moves) and `src/control/initialize.rs:176-208`.
- Tests: `tests/command.rs:276` (`system_prompt_forms`).

**Acceptance Criteria:**
- [ ] Given the crate root, when a program imports it, then `SYSTEM_PROMPT_DYNAMIC_BOUNDARY` is a `&str` constant equal to `"__SYSTEM_PROMPT_DYNAMIC_BOUNDARY__"`
- [ ] Given `SystemPrompt`, when a program builds a prompt from sections, then a new variant `Sections(Vec<String>)` holds them, and `SystemPromptCustom` can be built from sections with `snapshot` still settable
- [ ] Given `SystemPrompt::Sections(["static", SYSTEM_PROMPT_DYNAMIC_BOUNDARY, "dynamic"])`, when a client connects over the mock transport, then the initialize request carries `"systemPrompt": ["static", "__SYSTEM_PROMPT_DYNAMIC_BOUNDARY__", "dynamic"]`
- [ ] Given the same prompt, when the command line is built, then it holds neither `--system-prompt` nor `--append-system-prompt`
- [ ] Given a custom prompt built from sections with `snapshot(true)`, when a client connects, then the request carries the list and `"systemPromptSnapshot": true`
- [ ] Given a text prompt that holds the marker as a line of its own, when a client connects, then it is sent as US-117 sends text, with the marker untouched
- [ ] Given an empty list of sections, when a client connects, then the request carries `"systemPrompt": []`, as TypeScript sends it
- [ ] Given sections that total more than 200,000 characters, when a client connects to the fake CLI, then the connection succeeds and the stand-in receives every section, with no argument near the operating system's limit (test in `tests/fake_cli.rs`)
- [ ] Given default options, when the session starts, then the command line and the initialize request equal what US-117 leaves
- [ ] Given the "TypeScript-only options and methods" section of `docs/migration.md`, when this story lands, then it lists the `string[]` forms and the boundary constant
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased` naming `SystemPrompt::Sections` and `SYSTEM_PROMPT_DYNAMIC_BOUNDARY`
- [ ] Given the pinned CLI and `SystemPrompt::Sections(["static", SYSTEM_PROMPT_DYNAMIC_BOUNDARY, "dynamic"])`, when a client connects in `tests/offline_cli.rs`, then the handshake succeeds
- [ ] In `parity/behaviors.toml`, `[features.TS-032]` and `[features.TS-114]` (its list forms) are `aligned` with `evidence` naming the initialize-request test of this story

#### US-155: Run a JavaScript build of the CLI under node, bun or deno
**Description:** As a Rust application developer, I want to point `cli_path` at a JavaScript build of the CLI and name the runtime and its arguments, so that I can run a patched or vendored build without a wrapper script.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:251-253` (`cli_path`) and `:519-523`: the command starts with `cli_path`, run directly; Python names no runtime.

**TypeScript reference:**
- `sdk.d.ts:1836-1844` (`executable`: `'bun' | 'deno' | 'node'`; `executableArgs`).
- `sdk.mjs` `[".js",".mjs",".tsx",".ts",".jsx"].some(`: a path with one of these extensions runs under the runtime.
- `sdk.mjs` `getDefaultExecutable(){return Qr()?"bun":"node"}`: without `executable`, TypeScript runs a script under `bun` when the host runs under bun, else under `node`. Rust keeps running a script path directly, as it and Python do today, and uses a runtime only when `executable` is set.
- `sdk.mjs` `let Zt=met(l),Ct=Zt?l:s`: a native binary is the program whatever runtime is named.
- `sdk.mjs` `Ke=Zt?[...i,...Z]:[...i,l,...Z]`: runtime arguments come first; a native binary also receives them, before its own arguments.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/subprocess.rs:504-541` (`prepare_command`; `Command::new(&cli_path)` at `:521`), `:176-188` (`command_arguments`, which leaves the program out).
- `src/cli.rs:106` (`find_cli`), `:256` (`reject_windows_batch_cli`).
- Tests: `tests/command.rs:23-40` (helpers over `command_arguments`).

**Acceptance Criteria:**
- [ ] Given `ClaudeAgentOptions`, when a program builds options, then `executable` holds a new `#[non_exhaustive]` enum with `Node`, `Bun` and `Deno`, and `executable_args` a list of strings, each with a builder setter
- [ ] Given `SubprocessTransport`, when a program asks for the command it would start, then a new `command_line()` returns the program and the full argument list `connect` passes, documented next to `command_arguments`
- [ ] Given `cli_path` ending in `.js`, `.mjs`, `.ts`, `.tsx` or `.jsx` and no `executable`, when `command_line()` runs, then the program is the script path itself and the arguments equal `command_arguments()`, as Rust and Python run it today (TypeScript would run it under `node`; the row's `typescript` field records the difference)
- [ ] Given a script `cli_path`, no `executable`, and a script the system cannot run directly (on Unix, a file without the execute bit), when a client connects, then it fails with `ErrorKind::Spawn` as today, since no runtime is added
- [ ] Given `executable(Node)` and a script `cli_path`, when `command_line()` runs, then the program is `node` and the arguments are the runtime arguments, the script path, then the CLI arguments (test in `tests/command.rs`)
- [ ] Given `executable(Bun)`, `executable_args(["--smol"])` and a script path, when `command_line()` runs, then the program is `bun` and `--smol` comes before the script path
- [ ] Given `executable(Deno)` and a script path, when `command_line()` runs, then the program is `deno`
- [ ] Given a `cli_path` without a script extension, `executable(Bun)` and `executable_args(["--x"])`, when `command_line()` runs, then the program is `cli_path` and `--x` comes before the CLI arguments, as TypeScript 0.3.335 passes them
- [ ] Given the rustdoc of `executable`, when it is read, then it states that without it a script path runs directly, where TypeScript picks `node`, or `bun` when the host runs under bun
- [ ] Given a script path, `executable(Deno)`, and a runtime that cannot be found (on Unix, the test sets `PATH` through `env` to an empty directory), when a client connects, then it fails with `ErrorKind::Spawn` whose message names `deno`, before any frame is written
- [ ] Given default options, when `command_line()` runs, then the program is `cli_path` and the arguments equal `command_arguments()`, as today
- [ ] Given the "TypeScript-only options and methods" section of `docs/migration.md`, when this story lands, then it lists `executable` and `executableArgs` with their Rust names
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased` naming `executable`, `executable_args` and `command_line`
- [ ] In `parity/behaviors.toml`, row TS1 is `aligned` with `evidence` naming the `command_line()` tests of this story

#### US-156: Start the CLI through a custom spawn
**Description:** As a Rust application developer, I want to start the CLI myself (in a container, a VM, or over SSH) with the program, arguments and environment the SDK computes, so that I keep every option without writing a transport of my own.

**Priority:** P1
**Size:** L
**Dependencies:** Blocked by US-092, US-155
**Dependency notes:** Blocked by US-092, US-155 (the program and arguments the callback receives)

**Python reference:**
- `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:828-836`: `anyio.open_process` is the only way the CLI starts.
- `src/claude_agent_sdk/client.py:70` and `src/claude_agent_sdk/query.py:15`: Python's alternative is a custom `Transport`, which receives none of the arguments or variables the options produce.

**TypeScript reference:**
- `sdk.d.ts:2664-2683` (`spawnClaudeCodeProcess`), `:10741-10775` (`SpawnOptions`: `command`, `args`, `cwd`, `env`, and a `signal` that fires only after stdin is closed and a grace of about 2 s), `:10689-10736` (`SpawnedProcess`: `stdin`, `stdout`, `killed`, `exitCode`, `kill`, `exit` and `error` events; no stderr).
- `sdk.mjs` `Ft={command:Ct,args:Ke,cwd:o,env:c,signal` and `this.process=this.options.spawnClaudeCodeProcess?this.options.spawnClaudeCodeProcess(Ft):this.spawnLocalProcess(Ft)`.
- `sdk.mjs` `sessionStore with custom spawnClaudeCodeProcess`: the warning that the process's `CLAUDE_CONFIG_DIR` must match the parent's.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/transport/subprocess.rs:504-541` (`prepare_command`: discovery, batch-file check, arguments, environment, `Command`), `:38` (`CLOSE_BUDGET`).
- `src/process/mod.rs:39-43` (`ProcessHandle`), `:54` (`shut_down`), `:113-121` (`spawn_child`).
- `src/query.rs:65-71` and `src/client.rs:170-189`: a custom transport gets none of the option-derived arguments (row TS2).
- `src/types/options.rs:102-110` (`user`, which needs the local spawn).

**Acceptance Criteria:**
- [ ] Given `ClaudeAgentOptions`, when a program sets the new custom spawn callback, then it receives a `#[non_exhaustive]` `SpawnOptions` (program, arguments, working directory, environment) and returns a `#[non_exhaustive]` `SpawnedProcess` built from a stdin writer, a stdout reader, an exit future that yields the exit code, a kill handle, and an optional stderr reader
- [ ] Given the callback, when a client connects, then it is called once with the program, arguments, working directory and environment the local spawn would have used, and no local process starts
- [ ] Given a script `cli_path`, `executable(Bun)` and the callback, when a client connects, then the callback receives `bun` as the program and the script path after the runtime arguments, as `command_line()` (US-155) reports them
- [ ] Given a callback that starts `fake-claude` itself and returns its pipes, when the client runs a scenario with a hook and a permission callback, then the handshake, the messages, and the control requests behave as with the local spawn (test in `tests/fake_cli.rs`)
- [ ] Given a custom process that exits with code 3 during the session, when the application reads the stream, then it ends with `ErrorKind::Process` carrying exit code 3
- [ ] Given a custom process that ignores the end of stdin, when the client disconnects, then the SDK calls its kill handle once the shutdown grace has passed and `disconnect` returns within the transport's close budget
- [ ] Given a callback that returns an error, when a client connects, then it fails with `ErrorKind::Spawn` carrying that error as its source, and nothing is left running
- [ ] Given a custom spawn and a `cli_path` that does not exist on the local machine, when a client connects, then the callback receives the path unchanged, with no local existence or batch-file check
- [ ] Given a custom spawn and a `session_store`, when a client connects, then one warning says that the process's `CLAUDE_CONFIG_DIR` must match this process's, as TypeScript warns
- [ ] Given a custom spawn and the `user` option, when the options are built, then it fails with `ErrorKind::Config` naming both options, since only the local spawn can switch users
- [ ] Given default options, when the CLI starts, then the program, arguments and environment equal today's and no callback is involved
- [ ] Given the rustdoc of `query_with_transport` and `ClaudeSdkClient::with_transport`, when this story lands, then it points to the custom spawn for a process that keeps the option-derived arguments
- [ ] Given the "TypeScript-only options and methods" section of `docs/migration.md`, when this story lands, then it lists `spawnClaudeCodeProcess` with its Rust name
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased` naming the custom spawn
- [ ] In `parity/behaviors.toml`, `[features.TS-043]`, `[features.TS-044]`, `[features.TS-116]` and row TS2 are `aligned` with `evidence` naming the custom-spawn tests of this story

---

### EP-033: TypeScript-only control methods

A connected `ClaudeSdkClient` offers every control method of TypeScript SDK 0.3.335 that clause R5 keeps: reloads, settings changes, MCP server management, the lists the initialize response announced, background tasks, read state and file reads, and the richer answers TypeScript returns from the methods both SDKs share. Each method sends the subtype and the keys TypeScript sends, returns the CLI's answer as sent, and changes nothing for a program that does not call it.

**Definition of Done:**
- Each new method writes the control request TypeScript 0.3.335 writes (subtype, key names, keys left out when unset), shown by a test over the mock transport.
- Each typed answer keeps what the CLI sent: a key the CLI leaves out stays missing, and a key the crate does not model is kept in `extra`.
- A session that calls none of the new methods writes the same frames as today, and every existing parity case still matches Python.
- The pinned CLI answers, in offline tests (`tests/offline_cli.rs`, no API call), `reload_plugins`, `reload_skills` and `reload_output_styles` (US-157), `apply_flag_settings` and `update_settings` (US-158), `set_mcp_servers` and `set_mcp_permission_mode_override` (US-159), `add_tool` on a live server (US-160), `reinitialize` and `supported_models` (US-161), `set_permission_mode` (US-162), and `read_file`, `background_tasks` and `seed_read_state` (US-163).
- The other methods are covered over the mock transport only: `interrupt` acts on a running turn and `rewind_files` needs the id of a user message from a turn, and a turn calls the API; `context_usage_with` reads the usage of the last API response (`summary`) or calls the token-count API (`full`); `supported_commands`, `supported_agents` and `account_info` read the same initialize answer as `supported_models`.
- In `parity/behaviors.toml`, the `[features]` entries TS-117, TS-118, TS-119, TS-122, TS-123, TS-125, TS-126, TS-127, TS-128, TS-130 (its `detail` option), TS-132, TS-133, TS-134, TS-135, TS-136, TS-137 (its `dryRun` option and its result), TS-138, TS-142 and TS-145, and the rows MC69, MC73, D43, CT83 and CT86, are `aligned`.
- The "TypeScript-only options and methods" section of `docs/migration.md` (added by US-150) lists each method of the epic with its TypeScript name.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`):
- **Folders:** `src/claude_agent_sdk/` (`client.py`) and `src/claude_agent_sdk/_internal/` (`query.py`).
- `src/claude_agent_sdk/_internal/query.py:839-923`: the control requests Python sends (`mcp_status`, `get_context_usage`, `interrupt`, `set_permission_mode`, `set_model`, `rewind_files`, `mcp_reconnect`, `mcp_toggle`, `stop_task`); `interrupt`, `set_permission_mode` and `rewind_files` discard the answer.
- **No Python counterpart:** none of the new methods exists in Python.

**TypeScript reference** (`@anthropic-ai/claude-agent-sdk@0.3.335`, local copy `/home/arthur/.cache/claude-sdk-rust-audit/upstream/ts-335/package/`):
- `sdk.d.ts:3250-3677`: the `Query` interface, where each method of this epic is documented.

**Rust starting point** (paths under `crates/claude-agent-rust-sdk/`):
- `src/client.rs:392-397` (the `control` helper every control method calls), `:497-519` (`mcp_status` and `context_usage`, the typed-answer pattern), `:630-637` (`typed`).
- `src/control/mod.rs:371-397` (`complete_request`: a non-object answer reads as `{}`, an error reads `error` only).
- Tests: `tests/client.rs:47` (`every_method_but_connect_and_disconnect_needs_a_connection`), `tests/common/mock.rs:16` (`success`), `:27` (`refusal`), `:227` (`requests`).

#### US-157: Reload plugins, skills and output styles
**Description:** As a Rust application developer running long sessions, I want to reload plugins, skills and output styles from disk so that files written while the session runs take effect without a new session.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-124
**Dependency notes:** Blocked by US-092, US-124 (typed answers that keep what the CLI sent)

**Python reference:**
- **No Python counterpart:** Python sends no `reload_plugins`, `reload_skills` or `reload_output_styles` request (`src/claude_agent_sdk/_internal/query.py:839-923`).

**TypeScript reference:**
- `sdk.d.ts:3496-3529` (`reloadPlugins` with `holdOnCacheImpact`, `addPlugins`, `refuseIfBusy`), `:3530-3535` (`reloadSkills`), `:3536-3545` (`reloadOutputStyles`).
- `sdk.d.ts:5637-5651` (the `reload_plugins` request), `:5656-5682` (its answer: `commands`, `agents`, `plugins`, `mcpServers`, `error_count`, `held`, `cache_impact`), `:5694-5696` (`skills`), `:5630-5632` (`available_output_styles`), `:10570-10595` (`SlashCommand`), `:118-131` (`AgentInfo`).
- `sdk.mjs` `subtype:"reload_plugins",...e?.holdOnCacheImpact&&{hold_on_cache_impact:!0}`, `...e?.addPlugins&&e.addPlugins.length>0&&{add_plugins:e.addPlugins}` and `...e?.refuseIfBusy&&{refuse_if_busy:!0}`: each key is sent only when set, and an empty plugin list sends none.
- `sdk.mjs` `errorCode==="reload_plugins_busy"`: the busy refusal is told apart by the `error_code` of the control error.
- `sdk.mjs` `subtype:"reload_skills"` and `subtype:"reload_output_styles"`.
- `claude-agent-sdk-typescript/CHANGELOG.md:1474` (`reloadPlugins`), `:577` (`hold_on_cache_impact`), `:305` (`addPlugins`), `:125` (`refuseIfBusy`).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/client.rs:497-519` (typed answers), `src/types/status.rs:220` (`McpServerStatus`, reused for `mcpServers`).
- `src/control/mod.rs:384-389`: a control error keeps the `error` text and drops `error_code`.
- `src/error.rs:569-574` (`control_subtype`, the pattern for a new accessor).

**Acceptance Criteria:**
- [ ] Given `ClaudeSdkClient`, when a program reloads, then `reload_plugins(ReloadPluginsOptions)`, `reload_skills()` and `reload_output_styles()` exist, and `ReloadPluginsOptions` is `#[non_exhaustive]` with `new()` and the setters `hold_on_cache_impact`, `add_plugins` and `refuse_if_busy`
- [ ] Given `ReloadPluginsOptions::new()`, when `reload_plugins` runs over the mock transport, then the request is exactly `{"subtype": "reload_plugins"}`
- [ ] Given `hold_on_cache_impact(true)` and `refuse_if_busy(true)`, when `reload_plugins` runs, then the request carries `"hold_on_cache_impact": true` and `"refuse_if_busy": true`, and with either set to `false` that key is left out
- [ ] Given `add_plugins` with two local plugins, when `reload_plugins` runs, then the request carries `add_plugins` with both entries in the wire form of `SdkPluginConfig`, and an empty list sends no `add_plugins`
- [ ] Given an answer with `commands`, `agents`, `plugins`, `mcpServers` and `error_count`, when `reload_plugins` returns, then `ReloadPluginsResponse` exposes each, with the new `#[non_exhaustive]` types `SlashCommand`, `AgentInfo` and a plugin entry (`name`, `path`, `source`, `version`)
- [ ] Given an answer with `"held": true` and `cache_impact`, when `reload_plugins` returns, then the response exposes `held` and `cache_impact` with `mcp_servers_added` and `mcp_servers_removed`
- [ ] Given `cache_impact.lsp_tool_change`, when it is read, then it goes through `wire_enum!` with `adds`, `may-add`, `removes` and `may-remove`, and any other text maps to `Unknown`
- [ ] Given `"lsp_tool_change": null`, when it is read, then it is `None`
- [ ] Given an answer without `held`, when `reload_plugins` returns, then `held` is `None`, not `false`
- [ ] Given an answer that holds a key the crate does not model, at the top level or in a command entry, when it is read, then the key is kept in the `extra` of that struct
- [ ] Given `refuse_if_busy(true)` and a control error with `"error_code": "reload_plugins_busy"`, when `reload_plugins` returns, then it fails with `ErrorKind::Control` and the new accessor `Error::control_error_code()` returns `Some("reload_plugins_busy")`
- [ ] Given a control error without `error_code`, when any control method fails, then `control_error_code()` returns `None` and the message is the one sent today
- [ ] Given the answer `{"skills": [{"name": "review", "description": "Review", "argumentHint": ""}]}`, when `reload_skills` returns, then it holds one `SlashCommand` named `review`
- [ ] Given the answer `{"available_output_styles": ["default", "Explanatory"]}`, when `reload_output_styles` returns, then it holds both names in that order
- [ ] Given a client that is not connected, when any of the three methods runs, then it fails with `ErrorKind::NotConnected` (cases added to `tests/client.rs:47`)
- [ ] Given a session that calls none of the three methods, when it runs, then the command line, the initialize request and the frames written equal today's
- [ ] Given the pinned CLI, when `reload_plugins` runs after the handshake in `tests/offline_cli.rs`, then it answers success with a `commands` list
- [ ] Given the pinned CLI, when `reload_skills` runs after the handshake, then it answers success with a `skills` list
- [ ] Given the pinned CLI, when `reload_output_styles` runs after the handshake, then it answers success with a list that holds `default`
- [ ] Given the "TypeScript-only options and methods" section of `docs/migration.md`, when this story lands, then it lists the three methods with their TypeScript names
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased` naming the three methods and `Error::control_error_code`
- [ ] In `parity/behaviors.toml`, `[features.TS-133]`, `[features.TS-134]` and `[features.TS-135]` are `aligned` with `evidence` naming the request tests of this story

#### US-158: Change settings during a session
**Description:** As a Rust application developer, I want to merge settings into the running session and into a settings file through the CLI's own writer, so that a change applies at once without a restart and without my code writing the CLI's files.

**Priority:** P1
**Size:** S
**Dependencies:** Blocked by US-092

**Python reference:**
- `src/claude_agent_sdk/types.py:2564`: `settings` is a launch option only.
- **No Python counterpart** for `apply_flag_settings` or `update_settings`.

**TypeScript reference:**
- `sdk.d.ts:3329-3363` (`applyFlagSettings`: shallow merge into the flag layer, `null` clears a key, a refused call applies nothing), `:3364-3376` (`updateSettings`: `'localSettings' | 'userSettings'`, an allowlist of keys per file, refusals reject).
- `sdk.mjs` `subtype:"apply_flag_settings",settings:e` and `subtype:"update_settings",source:e,settings:t`.
- `claude-agent-sdk-typescript/CHANGELOG.md:1261` (`applyFlagSettings` documented, `null` clears), `:509` (`userSettings` source).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/client.rs:418-433` (`set_permission_mode`, `set_model`: requests without a typed answer).
- `src/types/config.rs:34-41` (`SettingSource`, whose `user`, `project` and `local` are not the wire values of `update_settings`).

**Acceptance Criteria:**
- [ ] Given `ClaudeSdkClient`, when a program changes settings, then `apply_flag_settings(serde_json::Map<String, Value>)` and `update_settings(SettingsFile, serde_json::Map<String, Value>)` exist, and `SettingsFile` goes through `wire_enum!` with `"localSettings"` and `"userSettings"`
- [ ] Given `{"permissions": {"allow": ["Bash(ls)"]}, "model": null}`, when `apply_flag_settings` runs over the mock transport, then the request is `{"subtype": "apply_flag_settings", "settings": {"permissions": {"allow": ["Bash(ls)"]}, "model": null}}`, with the `null` sent as is
- [ ] Given `update_settings(SettingsFile::LocalSettings, {"outputStyle": "Explanatory"})`, when it runs, then the request is `{"subtype": "update_settings", "source": "localSettings", "settings": {"outputStyle": "Explanatory"}}`
- [ ] Given a CLI that refuses either request with a control error, when the method returns, then it fails with `ErrorKind::Control` carrying the CLI's text
- [ ] Given a client that is not connected, when either method runs, then it fails with `ErrorKind::NotConnected` (cases added to `tests/client.rs:47`)
- [ ] Given a session that calls neither method, when it runs, then the command line, the initialize request and the frames written equal today's
- [ ] Given the pinned CLI and a working directory that is not a git repository, when `update_settings(SettingsFile::LocalSettings, {"outputStyle": "Explanatory"})` runs in `tests/offline_cli.rs`, then it succeeds and `.claude/settings.local.json` under the working directory holds `"outputStyle": "Explanatory"`
- [ ] Given the pinned CLI, when `update_settings(SettingsFile::LocalSettings, {"model": "x"})` runs (a key outside the allowlist), then it fails with `ErrorKind::Control`
- [ ] Given the pinned CLI, when `apply_flag_settings({"outputStyle": "Explanatory"})` runs after the handshake, then it answers success
- [ ] Given the "TypeScript-only options and methods" section of `docs/migration.md`, when this story lands, then it lists both methods with their TypeScript names
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased` naming both methods
- [ ] In `parity/behaviors.toml`, `[features.TS-122]` and `[features.TS-123]` are `aligned` with `evidence` naming the request tests of this story

#### US-159: Replace MCP servers during a session
**Description:** As a Rust application developer, I want to replace the session's MCP servers, in-process ones included, and to pin a per-server permission override, so that my host can follow what the user connects without a new session.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-124

**Python reference:**
- `src/claude_agent_sdk/_internal/query.py:884` (`reconnect_mcp_server`) and `:897` (`toggle_mcp_server`): the only MCP changes Python makes during a session; there is no `set_mcp_servers` and no override (row MC73).

**TypeScript reference:**
- `sdk.d.ts:3619-3650` (`setMcpServers`: replaces the servers of earlier calls and every in-process server), `:1460-1476` (`McpSetServersResult`: `added`, `removed`, `errors`), `:3271-3289` (`setMcpPermissionModeOverride`: `'default' | 'auto' | null`, answer `{ warning? }`).
- `sdk.mjs` `for(let l of o)if(!s.has(l))await this.disconnectSdkMcpServer(l)` and `let d=this.sdkMcpServers.get(l);if(!d){this.connectSdkMcpServer(l,c);continue}`: in-process servers are swapped locally before the request is sent, and a name already registered keeps its instance.
- `sdk.mjs` `i[l]={type:"sdk",name:l,...this.sdkMcpServers.get(l)?.settings}` and `subtype:"mcp_set_servers",servers:{...r,...i}`: other servers first, then each in-process server as its type and name.
- `sdk.mjs` `hasBidirectionalNeeds(){return this.sdkMcpServers.size>0`: the live set of in-process servers decides whether the session waits for control requests.
- `sdk.mjs` `subtype:"set_mcp_permission_mode_override",serverName:e,mode:t})).response??{}`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/client.rs:456-476` (`reconnect_mcp_server`, `toggle_mcp_server`).
- `src/control/initialize.rs:26-39` (`SessionConfig`, with `mcp: McpBridges` built once), `:67-69` (`bidirectional` computed at start), `src/control/run_end.rs:126-129` (the run-end tracker takes it once).
- `src/mcp/bridge.rs:42-54` (`McpBridges::from_servers`), `:60` (`handle`), `:71` (the answer for a server name not registered); `src/control/handlers.rs:302-315` (`mcp_message`).
- `src/types/config.rs:590` (`McpSdkServerConfig`).

**Acceptance Criteria:**
- [ ] Given `ClaudeSdkClient`, when a program manages servers, then `set_mcp_servers(IndexMap<String, McpServerConfig>)` returns a new `#[non_exhaustive]` `McpSetServersResult` (`added`, `removed`, `errors` as a map of name to text, `extra`)
- [ ] Given a stdio server `local` and an in-process server `tools`, when `set_mcp_servers` runs over the mock transport, then the request is `{"subtype": "mcp_set_servers", "servers": {"local": <its wire configuration>, "tools": {"type": "sdk", "name": "tools"}}}`, with every other server before the in-process ones
- [ ] Given an in-process server added by `set_mcp_servers`, when the CLI sends an `mcp_message` for it before it answers the `mcp_set_servers` request, then the new server answers it
- [ ] Given an in-process server configured at start and left out of `set_mcp_servers`, when the CLI then sends an `mcp_message` for it, then the answer is the one a name not registered gets today (`src/mcp/bridge.rs:71`)
- [ ] Given an in-process server registered under `tools` and a different server passed under the same name, when `set_mcp_servers` runs, then the registered server keeps answering, as TypeScript keeps it
- [ ] Given a session with no hook, permission callback or in-process server at start, a finite prompt stream, and an in-process server added by `set_mcp_servers`, when the stream ends, then the input stays open until the run ends (`MockTransport::input_ended` is `false` until the `result`), as for a session that started with that server
- [ ] Given the answer `{"added": ["local"], "removed": [], "errors": {"bad": "spawn failed"}}`, when `set_mcp_servers` returns, then the result holds those values, and a key the CLI leaves out reads `None`
- [ ] Given a CLI that refuses `mcp_set_servers`, when the method returns, then it fails with `ErrorKind::Control` carrying the CLI's text
- [ ] Given `set_mcp_permission_mode_override("github", Some(McpPermissionOverride::Auto))`, when it runs, then the request is `{"subtype": "set_mcp_permission_mode_override", "serverName": "github", "mode": "auto"}`; `McpPermissionOverride` goes through `wire_enum!` with `"default"` and `"auto"`
- [ ] Given `set_mcp_permission_mode_override("github", None)`, when it runs, then the request carries `"mode": null`, which clears the override
- [ ] Given the answer `{"warning": "no MCP server named github"}`, when the method returns, then the warning text is exposed, and an answer without a payload reads as no warning
- [ ] Given a client that is not connected, when `set_mcp_servers` or `set_mcp_permission_mode_override` runs, then it fails with `ErrorKind::NotConnected` (cases added to `tests/client.rs:47`)
- [ ] Given a session that calls neither method, when it runs, then the command line, the initialize request and the frames written equal today's
- [ ] Given the pinned CLI, when `set_mcp_servers` with the stdio server `{"probe": {"command": "true"}}` runs after the handshake in `tests/offline_cli.rs`, then it answers success and `mcp_status` then lists `probe`
- [ ] Given that session, when `set_mcp_servers` runs again with an empty map, then the answer lists `probe` under `removed`
- [ ] Given the pinned CLI, when `set_mcp_permission_mode_override("nobody", Some(McpPermissionOverride::Auto))` runs after the handshake, then it answers success with a warning, since no server has that name
- [ ] Given the "TypeScript-only options and methods" section of `docs/migration.md`, when this story lands, then it lists `set_mcp_servers` and `set_mcp_permission_mode_override` with their TypeScript names
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased` naming the two methods
- [ ] In `parity/behaviors.toml`, `[features.TS-142]`, `[features.TS-119]` and row MC73 are `aligned` with `evidence` naming the tests of this story

#### US-160: Change the tools of an in-process server while it runs
**Description:** As a Rust application developer, I want to add and remove tools of an in-process MCP server during a session, with the CLI told of each change, so that the tools the model sees follow my application's state.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-132
**Dependency notes:** Blocked by US-092, US-132 (server-initiated MCP messages reach the CLI)

**Python reference:**
- `src/claude_agent_sdk/__init__.py:606-618`: an in-process server's tool list is built once, at creation (row MC69).
- `src/claude_agent_sdk/_internal/sdk_mcp_bridge.py:108-111`: notifications from an in-process server, `list_changed` included, are dropped.

**TypeScript reference:**
- `sdk.d.ts:678` (`createSdkMcpServer`) and `:1363-1364` (the server's `instance: McpServer`), `sdk.mjs` `this.server.registerCapabilities({tools:{listChanged:!0}})` and `sendToolListChanged(){if(this.isConnected())`: a TypeScript in-process server declares `listChanged` and tells the CLI when its tools change.
- `sdk.mjs` `registerTool(e,t,n){if(this._registeredTools[e])throw Error(`: adding a tool under a name already registered throws.
- `sdk.mjs` `request:{subtype:"mcp_message",server_name:e,message:t}}`: the path a server-initiated message takes to the CLI.
- `claude-agent-sdk-typescript/CHANGELOG.md:424` (the `system/init` capability `sdk_mcp_tools_list_changed`).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/mcp/server.rs:89` (`create_sdk_mcp_server`), `:114-143` (tools fixed at creation), `:170` (`"listChanged": false`); `src/mcp/rmcp_bridge.rs:20-22` (server notifications dropped, until US-132).
- `src/mcp/bridge.rs:60` (`handle`, which routes the CLI's `mcp_message` to a server) and `src/control/handlers.rs:302-315` (`mcp_message`).
- `src/types/config.rs:590` (`McpSdkServerConfig`).

**Acceptance Criteria:**
- [ ] Given a server built by `create_sdk_mcp_server`, when the CLI sends `initialize` to it, then the answer still declares `{"tools": {"listChanged": false}}`
- [ ] Given the new opt-in in-process server with a live tool set (a constructor that returns the server configuration and a `#[non_exhaustive]` handle with `add_tool` and `remove_tool`), when the CLI sends `initialize` to it, then the answer declares `{"tools": {"listChanged": true}}`
- [ ] Given a live server in a connected session, when `add_tool` runs, then the session sends the CLI an `mcp_message` control request for that server carrying `{"jsonrpc": "2.0", "method": "notifications/tools/list_changed"}`
- [ ] Given that change, when the CLI next sends `tools/list`, then the answer lists the added tool
- [ ] Given `remove_tool`, when the CLI next sends `tools/list` and then `tools/call` for the removed tool, then the list leaves it out and the call answers the error for an unknown tool
- [ ] Given `add_tool` with the name of a tool the server already has, when it runs, then it fails with `ErrorKind::Config` and the tool set is unchanged, as TypeScript's `registerTool` refuses a name already registered (`sdk.mjs` `registerTool(e,t,n){if(this._registeredTools[e])throw Error(`); `create_sdk_mcp_server` keeps the behavior US-133 gives it
- [ ] Given the constructor of the live tool set with two tools of the same name in its initial list, when it runs, then it fails with the `ErrorKind::Config` error `add_tool` gives for a duplicate, since the live set follows TypeScript's `registerTool` (R5)
- [ ] Given a live server not yet in a session, when `add_tool` runs, then no message is sent and the tool is listed once a session starts
- [ ] Given the pinned CLI and a live server with one tool, when `add_tool` adds a second tool after the handshake in `tests/offline_cli.rs`, then `mcp_status` lists both tools for that server once the CLI has listed them again (polled, as the existing offline MCP tests poll)
- [ ] Given a session whose in-process servers all come from `create_sdk_mcp_server`, when it runs, then the command line, the initialize request and the frames written equal today's
- [ ] Given the "TypeScript-only options and methods" section of `docs/migration.md`, when this story lands, then it lists the live tool set as the counterpart of adding tools to the `instance` of a TypeScript `createSdkMcpServer` server
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased` naming the live tool set
- [ ] In `parity/behaviors.toml`, row MC69 is `aligned` with `evidence` naming the `notifications/tools/list_changed` test of this story

#### US-161: Read what initialize announced
**Description:** As a Rust application developer, I want typed access to the commands, models, agents and account the CLI announced, a command list that follows the CLI's changes, and a way to send the initialize request again, so that I do not parse `server_info` by hand and can re-register my hooks with a running CLI.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-124, US-157
**Dependency notes:** Blocked by US-092, US-124, US-157 (`SlashCommand`, `AgentInfo`)

**Python reference:**
- `src/claude_agent_sdk/client.py:540-564` (`get_server_info`): the stored initialize answer, raw.
- `src/claude_agent_sdk/_internal/query.py:416`: the answer is stored once; Python never sends initialize again.
- **No Python counterpart** for the typed lists, for following `commands_changed`, or for `reinitialize`.

**TypeScript reference:**
- `sdk.d.ts:3413-3430` (`supportedCommands`, `supportedModels`, `supportedAgents`), `:3546-3551` (`accountInfo`), `:3386-3411` (`reinitialize`: over stdio the CLI re-registers the hooks of the re-sent request), `:5175-5246` (`SDKControlInitializeResponse`), `:1553-1594` (`ModelInfo`), `:25-35` (`AccountInfo`).
- `sdk.mjs` `async supportedCommands(){let{commands:e}=await this.initialization;return this.latestCommands??e}` with `e.subtype==="commands_changed"&&Array.isArray(e.commands))this.latestCommands=e.commands`.
- `sdk.mjs` `async supportedModels(){return(await this.initialization).models}`, `async supportedAgents(){return(await this.initialization).agents}`, `async accountInfo(){return(await this.initialization).account}`: each waits for the handshake.
- `sdk.mjs` `reinitialize(){return un("sdk_reinitialize",()=>this.initialize({first:!1}))}` and `e&&o.hooks_applied===!1?Error(`: the refusal on `hooks_applied: false` applies to the first initialize only.
- `sdk.mjs` `processPendingPermissionRequests(h.pending_permission_requests)`: the redelivery of pending prompts, row CT89, excluded (R5: it serves transport gaps of remote sessions).
- `claude-agent-sdk-typescript/CHANGELOG.md:979` (`reinitialize`), `:1588` (`supportedAgents`), `:417` (commands registered at startup are in the initialize answer).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/client.rs:530-536` (`server_info`, `None` during the handshake).
- `src/control/mod.rs:869-897` (`initialize`: the hook checks at `:879-894`, the answer stored at `:895`), `:907-932` (`check_mcp_servers_applied`), `:967-969` (`server_info`).
- `src/control/mod.rs:656-720` (`route`: `system` frames reach the application).

**Acceptance Criteria:**
- [ ] Given `ClaudeSdkClient`, when a program reads the announced lists, then the async methods `supported_commands`, `supported_models`, `supported_agents` and `account_info` exist, returning `Option<Vec<SlashCommand>>`, `Option<Vec<ModelInfo>>`, `Option<Vec<AgentInfo>>` and `Option<AccountInfo>`
- [ ] Given `ModelInfo` and `AccountInfo`, when they are declared, then both are `#[non_exhaustive]` and keep the keys the crate does not model in `extra`
- [ ] Given a model entry with `supportedEffortLevels`, when it is read, then `supported_effort_levels` holds `EffortLevel` values, an unknown level kept as `Unknown`
- [ ] Given an account with `apiProvider`, when it is read, then `api_provider` goes through `wire_enum!` with the eight providers of `sdk.d.ts:34`, any other text kept as `Unknown`
- [ ] Given an initialize answer holding `commands`, `models`, `agents` and `account`, when the four methods run after `connect`, then each returns the CLI's values
- [ ] Given a `connect` still waiting for the initialize answer, when `supported_models` is awaited from another task, then it resolves with the models once the answer arrives, where `server_info` returns `None`
- [ ] Given a `connect` whose initialize request the CLI refuses, when a pending `supported_models` resolves, then it fails with `ErrorKind::NotConnected`
- [ ] Given an initialize answer without `account`, when `account_info` runs, then it returns `Ok(None)`
- [ ] Given a `system` frame with subtype `commands_changed` and a `commands` array, when `supported_commands` runs afterwards, then it returns that array
- [ ] Given that frame, when the application reads its messages, then the frame still reaches it, and `server_info` still returns the initialize answer unchanged
- [ ] Given a `commands_changed` frame whose `commands` is not an array, when `supported_commands` runs, then it returns the previous list
- [ ] Given a connected client with hooks, when `reinitialize` runs over the mock transport, then it writes an initialize request equal to the first one, hook callback ids included, and returns the new answer as a JSON value
- [ ] Given a `reinitialize` that succeeded, when `server_info` runs, then it still returns the first answer, as TypeScript's `initializationResult` keeps the first
- [ ] Given a hook with `on_failure` set to block and a `reinitialize` answer without `"hook_on_failure_supported": true`, when `reinitialize` returns, then it fails with the error `connect` gives for that answer and the session is closed
- [ ] Given the same hook and a `reinitialize` answer with `"hooks_applied": false`, when `reinitialize` returns, then it succeeds, since only the first initialize refuses that answer
- [ ] Given a `reinitialize` answer holding `pending_permission_requests`, when it returns, then the permission callback is not called (row CT89 stays excluded)
- [ ] Given a client that is not connected, when any of the five methods runs, then it fails with `ErrorKind::NotConnected` (cases added to `tests/client.rs:47`)
- [ ] Given a session that calls none of the five methods, when it runs, then the command line, the initialize request and the frames written equal today's
- [ ] Given the pinned CLI, when `reinitialize` runs after the handshake in `tests/offline_cli.rs`, then it returns an answer holding `commands`
- [ ] Given the pinned CLI, when `supported_models` runs after the handshake, then it returns a non-empty list
- [ ] Given the "TypeScript-only options and methods" section of `docs/migration.md`, when this story lands, then it lists the five methods with their TypeScript names
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased` naming the five methods
- [ ] In `parity/behaviors.toml`, `[features.TS-125]` (its hook re-registration), `[features.TS-126]`, `[features.TS-127]`, `[features.TS-128]` and `[features.TS-136]` are `aligned` with `evidence` naming the tests of this story

#### US-162: Richer results from shared methods
**Description:** As a Rust application developer, I want `interrupt`, `set_permission_mode` and `rewind_files` to return what the CLI answers, a dry run for `rewind_files`, and a summary level for `context_usage`, so that I know which queued messages still run, which mode is in effect, and what a rewind changed.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-124

**Python reference:**
- `src/claude_agent_sdk/client.py:308` (`interrupt`), `:314` (`set_permission_mode`), `:364` (`rewind_files`): each returns `None`.
- `src/claude_agent_sdk/_internal/query.py:847-882`: the three requests are sent and their answers discarded (row D43 for `rewind_files`).
- `src/claude_agent_sdk/client.py:504` (`get_context_usage`), `src/claude_agent_sdk/_internal/query.py:843-845`: no `detail` option.

**TypeScript reference:**
- `sdk.d.ts:3250-3258` (`interrupt` resolves with the receipt on CLIs with `interrupt_receipt_v1`, else `undefined`), `:5269-5282` (`still_queued`, `cancelled`).
- `sdk.d.ts:3259-3270` (`setPermissionMode` resolves with the mode in effect, or `undefined`), `:5856-5861`.
- `sdk.d.ts:3552-3562` (`rewindFiles` with `dryRun`), `:3874-3884` (`RewindFilesResult`: `canRewind`, `error`, `filesChanged`, `insertions`, `deletions`, `skippedLinks`).
- `sdk.d.ts:3437-3449` (`getContextUsage` with `detail: 'summary' | 'full'`).
- `sdk.mjs` `n=t.response?.still_queued;if(!Array.isArray(n))return`.
- `sdk.mjs` `o=r==="manual"?"default":r;return typeof o==="string"&&Object.hasOwn(Fet,o)?{mode:o}:void 0`.
- `sdk.mjs` `subtype:"rewind_files",user_message_id:e,dry_run:t?.dryRun})).response` and `subtype:"get_context_usage",...e})).response`.
- `claude-agent-sdk-typescript/CHANGELOG.md:925` (interrupt receipt), `:40` (`setPermissionMode` resolves with `{ mode }`), `:656` (`detail`).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/client.rs:408-411` (`interrupt`), `:418-422` (`set_permission_mode`), `:435-449` (`rewind_files`), `:512-519` (`context_usage`).
- `src/types/permission.rs:27-41` (`PermissionMode`, the six modes and `Unknown`).
- `crates/parity-driver/src/main.rs:277-284`: the driver runs these steps and journals `null`.
- `parity/cases/client-every-step.json:77-79`: the case answers `rewind_files` with an empty payload.
- `parity/differences.toml` `[behavior.control-error-null-text]` (the shape of a `[behavior]` entry).

**Acceptance Criteria:**
- [ ] Given `ClaudeSdkClient::interrupt`, when it returns, then its value is `Option<InterruptReceipt>`, a new `#[non_exhaustive]` type with `still_queued`, `cancelled` (`Option`) and `extra`
- [ ] Given the answer `{"still_queued": ["u-1"]}`, when `interrupt` returns, then the receipt lists `u-1` and `cancelled` is `None`
- [ ] Given an answer without `still_queued`, or one where it is not an array, when `interrupt` returns, then it returns `Ok(None)`, as TypeScript resolves `undefined` for an older CLI
- [ ] Given `interrupt`, when it runs, then the request is still exactly `{"subtype": "interrupt"}`
- [ ] Given `ClaudeSdkClient::set_permission_mode`, when it returns, then its value is `Option<PermissionMode>`, the mode the CLI reports in effect
- [ ] Given the answer `{"mode": "acceptEdits"}` to a request for `bypassPermissions`, when `set_permission_mode` returns, then it returns `Some(PermissionMode::AcceptEdits)`
- [ ] Given the answer `{"mode": "manual"}`, when `set_permission_mode` returns, then it returns `Some(PermissionMode::Default)`, as TypeScript maps it
- [ ] Given an answer without `mode`, or with a `mode` that is not a string, when `set_permission_mode` returns, then it returns `Ok(None)`
- [ ] Given the answer `{"mode": "futureMode"}`, when `set_permission_mode` returns, then it returns `Some(PermissionMode::Unknown("futureMode"))`, the repository rule that keeps unknown wire values (TypeScript returns `undefined`; the row's `typescript` field records it)
- [ ] Given `ClaudeSdkClient::rewind_files`, when it returns, then its value is `RewindFilesResult`, a new `#[non_exhaustive]` type whose fields (`can_rewind`, `error`, `files_changed`, `insertions`, `deletions`, `skipped_links`) are `Option`, with `extra`
- [ ] Given the answer `{"canRewind": true, "filesChanged": ["a.rs"], "insertions": 3, "deletions": 1}`, when `rewind_files` returns, then the result holds those values
- [ ] Given an empty answer, when `rewind_files` returns, then every field is `None`, `can_rewind` included
- [ ] Given `rewind_files_with(id, RewindFilesOptions::new().dry_run(true))`, when it runs, then the request carries `"dry_run": true`; with `dry_run(false)` it carries `"dry_run": false`, and with no dry run set it carries no `dry_run`
- [ ] Given `rewind_files(id)`, when it runs, then the request is still exactly `{"subtype": "rewind_files", "user_message_id": id}`
- [ ] Given a CLI that refuses `rewind_files` (file checkpointing off), when it returns, then it fails with `ErrorKind::Control`
- [ ] Given `context_usage_with(ContextUsageOptions::new().detail(ContextDetail::Summary))`, when it runs, then the request is `{"subtype": "get_context_usage", "detail": "summary"}`; `ContextDetail` goes through `wire_enum!` with `"summary"` and `"full"`
- [ ] Given `context_usage()`, when it runs, then the request is still exactly `{"subtype": "get_context_usage"}`
- [ ] Given `crates/parity-driver`, when it runs the steps `interrupt`, `set_permission_mode` and `rewind_files`, then it still journals `null`, so `parity/cases/client-every-step.json` still matches Python
- [ ] Given `parity/differences.toml`, when this story lands, then it holds one `[behavior]` entry for each of the three new return values, citing `src/claude_agent_sdk/client.py:308`, `:314` and `:364` and the Rust test that shows the value, with a reason that names rule R5 (and R3(b) for `rewind_files`)
- [ ] Given the pinned CLI, when `set_permission_mode(PermissionMode::AcceptEdits)` runs after the handshake in `tests/offline_cli.rs`, then it returns `Some(PermissionMode::AcceptEdits)`
- [ ] Given a session that calls none of the new variants, when it runs, then the command line, the initialize request and the frames written equal today's
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` naming the three new return types as a break of the public API, and an `### Added` entry naming `rewind_files_with` and `context_usage_with`
- [ ] In `parity/behaviors.toml`, `[features.TS-117]`, `[features.TS-118]`, `[features.TS-130]` (its `detail` option), `[features.TS-137]` (its `dryRun` option and its result), and rows CT86 and D43 are `aligned` with `evidence` naming the tests of this story

#### US-163: Background tasks, read state and file reads
**Description:** As a Rust application developer, I want to send running tasks to the background, to tell the CLI that a file was read before context trimming removed the read, and to read a file through the session's permission rules, so that a host can do what the TypeScript SDK lets its hosts do.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-124, US-157, US-158, US-159
**Dependency notes:** Blocked by US-092, US-124; the CT83 criterion also by US-157, US-158, US-159

**Python reference:**
- **No Python counterpart:** Python sends no `background_tasks`, `seed_read_state` or `read_file` request (`src/claude_agent_sdk/_internal/query.py:839-923`).

**TypeScript reference:**
- `sdk.d.ts:3663-3677` (`backgroundTasks`: `true` when a task was sent to the background, `false` only for a `toolUseId` that matched none, rejects when background tasks are disabled), `:3563-3573` (`seedReadState`, `mtime` in floored milliseconds), `:3482-3494` (`readFile`: `maxBytes`, `encoding`, `null` on any failure), `:5585-5607` (`SDKControlReadFileResponse`: `contents`, `absPath`, `truncated`, `encoding`, `lossy`).
- `sdk.mjs` `subtype:"background_tasks",tool_use_id:e})).response.backgrounded??!0`: a missing `backgrounded` reads as `true`.
- `sdk.mjs` `subtype:"seed_read_state",path:e,mtime:t`.
- `sdk.mjs` `subtype:"read_file",path:e,max_bytes:t?.maxBytes,encoding:t?.encoding})).response}catch{return null}`.
- `claude-agent-sdk-typescript/CHANGELOG.md:1488` (`seed_read_state`), `:209` (`lossy`).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/client.rs:485-489` (`stop_task`, a task method without a typed answer).
- `src/control/mod.rs:388-392`: an answer without an object payload reads as `{}`.
- Tests: `tests/client.rs:47`, `tests/offline_cli.rs`.

**Acceptance Criteria:**
- [ ] Given `ClaudeSdkClient`, when a program uses these features, then `background_tasks(Option<&str>) -> Result<bool>`, `seed_read_state(path, mtime_ms: u64)` and `read_file(path, ReadFileOptions) -> Result<Option<ReadFileResponse>>` exist
- [ ] Given `ReadFileOptions`, when it is declared, then it is `#[non_exhaustive]` with `new()` and the setters `max_bytes` and `encoding`
- [ ] Given `ReadFileResponse`, when it is declared, then it is `#[non_exhaustive]` and keeps the keys the crate does not model in `extra`
- [ ] Given the encoding of `ReadFileOptions` and `ReadFileResponse`, when it is declared, then it goes through `wire_enum!` with `"utf-8"` and `"base64"`
- [ ] Given `background_tasks(None)`, when it runs over the mock transport, then the request is exactly `{"subtype": "background_tasks"}`, and `background_tasks(Some("toolu_1"))` carries `"tool_use_id": "toolu_1"`
- [ ] Given the answer `{"backgrounded": false}`, when `background_tasks` returns, then it returns `false`, and given an empty answer it returns `true`, as TypeScript reads a missing value
- [ ] Given a CLI that refuses `background_tasks` (background tasks disabled), when it returns, then it fails with `ErrorKind::Control`
- [ ] Given `seed_read_state("src/main.rs", 1764720000123)`, when it runs, then the request is `{"subtype": "seed_read_state", "path": "src/main.rs", "mtime": 1764720000123}` with the time as a JSON integer
- [ ] Given `read_file("notes.md", ReadFileOptions::new())`, when it runs, then the request is exactly `{"subtype": "read_file", "path": "notes.md"}`, and `max_bytes` and `encoding` are sent only when set
- [ ] Given the answer `{"contents": "hi", "absPath": "/w/notes.md", "lossy": false}`, when `read_file` returns, then the response holds those values and `truncated` and `encoding` are `None`
- [ ] Given a connected client and a CLI that refuses `read_file`, or a session that ends before the answer, when `read_file` returns, then it returns `Ok(None)`, as TypeScript returns `null` on any failure
- [ ] Given a client that is not connected, when any of the three methods runs, then it fails with `ErrorKind::NotConnected` (cases added to `tests/client.rs:47`)
- [ ] Given a session that calls none of the three methods, when it runs, then the command line, the initialize request and the frames written equal today's
- [ ] Given the pinned CLI and a file in the working directory, when `read_file` runs after the handshake in `tests/offline_cli.rs`, then it returns the file's contents and its absolute path
- [ ] Given the pinned CLI and a path that does not exist, when `read_file` runs, then it returns `Ok(None)`
- [ ] Given the pinned CLI, when `background_tasks(Some("toolu_missing"))` runs with no task running, then it returns `false`
- [ ] Given the pinned CLI and a file in the working directory, when `seed_read_state` runs with its path and its modification time in milliseconds, then it answers success
- [ ] Given every in-scope method of row CT83 (`set_mcp_permission_mode_override`, `apply_flag_settings`, `update_settings`, `reload_plugins`, `reload_skills`, `reload_output_styles`, `seed_read_state`, `set_mcp_servers`, `background_tasks`, `read_file`), when one test in `tests/client.rs` calls each over the mock transport, then each writes one control request with the subtype TypeScript sends
- [ ] Given the "TypeScript-only options and methods" section of `docs/migration.md`, when this story lands, then it lists the three methods with their TypeScript names
- [ ] `CHANGELOG.md` has an `### Added` entry under `## Unreleased` naming the three methods
- [ ] In `parity/behaviors.toml`, `[features.TS-132]`, `[features.TS-138]` and `[features.TS-145]` are `aligned` with `evidence` naming the request tests of this story, and row CT83 is `aligned` with `evidence` naming the test of the CT83 criterion

---

### EP-034: TypeScript-only callbacks and session features

The callbacks and session helpers that only the TypeScript SDK 0.3.335 offers, and that work with a local CLI over stdio, exist in Rust as opt-in features (rule R5): elicitation and user-dialog handlers, a decision classification and a cancellation signal for permission and hook callbacks, search hints, instructions and a handler context for in-process MCP servers, per-server timeouts and tool policies, archiving, and two listing options. Options left at their defaults send nothing new: the command line and the initialize request stay as they are. One default changes: an `elicitation` request with no handler is declined, as TypeScript declines it (rule R3(b)), instead of failing. The typed inputs of the 24 TypeScript-only hook events close the epic; they are API shape (R4) and outside the score.

**Definition of Done:**
- US-164, US-165, US-167 and US-169 each have a criterion showing that the new options, left unset, add nothing to the command line or the initialize request; US-166 and US-168 each show that, with default options and existing callbacks or tools, the frames written are unchanged; US-170 and US-171 show that a session with no archive mark, and options left at their defaults, return what the functions return today.
- With no elicitation handler, the answer to an `elicitation` request is `{"action":"decline"}`, and a parity case shows that difference from Python through a recorded `[wire]` entry.
- In `parity/behaviors.toml`, rows CT51, CT85, TY46, MC10, MC41, MC67, MC68, MC71, SE200, SE201 and SE202 and the `[features]` rows TS-021, TS-022, TS-069, TS-070, TS-071, TS-227 and TS-228 are `aligned`; the 24 S15 rows stay outside the score.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`):
- **No Python counterpart** for any feature of this epic. `src/claude_agent_sdk/_internal/query.py:731-732` answers any unknown control request, `elicitation` and `request_user_dialog` included, with an error; `src/claude_agent_sdk/types.py:263` and `:858-865` reserve a `signal` that is always `None`.

**TypeScript reference** (`@anthropic-ai/claude-agent-sdk@0.3.335`, `/home/arthur/.cache/claude-sdk-rust-audit/upstream/ts-335/package/`):
- `sdk.d.ts`: `Options` (`:1690` onward) for the callbacks, `createSdkMcpServer` and `tool()` (`:678-708`, `:10976-10980`), the session helpers (`:153`, `:1225`, `:957`, `:987`, `:11074`), the hook inputs (`:193`, `:1044`).
- `sdk.mjs`: the control-request handler (`request.subtype==="elicitation"){let r=e.`) and the initialize builder (`forwardSubagentText:this.initConfig?.forwardSubagentText,supportedDialogKinds:this.initConfig?.supportedDialogKinds`).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/control/handlers.rs:130-140` (`answer`: any other subtype fails with `Unsupported control request subtype`), `:60-82` (a cancel drops the callback future).
- `crates/claude-agent-rust-sdk/src/control/initialize.rs:176-208` (the initialize request); `src/types/options.rs:98-106` (the callback and `forward_subagent_text` options, the model for a new option).
- `crates/claude-agent-rust-sdk/src/mcp/tool.rs`, `src/mcp/server.rs`, `src/types/config.rs`, `src/sessions/`, `src/types/hook.rs`, `src/types/permission.rs`.

#### US-164: Answer MCP elicitation requests
**Description:** As a Rust application developer whose MCP servers ask the user for input, I want an `on_elicitation` callback that answers the CLI's `elicitation` requests, and a decline when I set none, so that a server's form or URL request gets an answer instead of an error.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-166
**Dependency notes:** Blocked by US-092 and US-166 (the cancellation signal type its context carries)

**Rows and rule:** TS-069 and TS-227 under R5 (opt-in callback); CT51 under R3(b), not opt-in: Python fails on a request the CLI supplied, TypeScript answers it.

**Python reference:**
- `src/claude_agent_sdk/_internal/query.py:731-732`: `raise Exception(f"Unsupported control request subtype: {subtype}")`, so an `elicitation` request gets an error answer (CT51). No elicitation callback exists.

**TypeScript reference:**
- `sdk.d.ts:1906-1926` (`Options.onElicitation`: "If not provided, elicitation requests that aren't handled by hooks will be declined automatically"), `:1657-1665` (`OnElicitation`, called with the request and `{signal, requestId}`), `:797-816` (`ElicitationRequest`), `:822` (`ElicitationResult`, the MCP `ElicitResult`).
- `sdk.d.ts:4350-4374`: the `elicitation` control request (`mcp_server_name`, `message`, `mode`, `url`, `elicitation_id`, `requested_schema`, `property_order`, `title`, `display_name`, `description`).
- `sdk.mjs` `let o=await this.onElicitation({serverName:r.mcp_server_name`: the request fields passed to the callback, whose result is the answer; `description:r.description},{signal:t,requestId:e.request_id}`: the second argument carries the abort signal of that control request and its id.
- `sdk.mjs` `handleControlCancelRequest(e){let t=this.cancelControllers.get(e.request_id);if(t)t.abort()`: a `control_cancel_request` aborts the signal of the request it names.
- `sdk.mjs` `if(o===null)return Nl;return o}return{action:"decline"}`: no callback, decline (CT51).
- `claude-agent-sdk-typescript/CHANGELOG.md:1525`: elicitation support added.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/control/handlers.rs:130-140` (`answer`; `:135` is the error CT51 changes) and `:132` (`can_use_tool`, the model for a callback).
- `crates/claude-agent-rust-sdk/src/types/options.rs:98` (`can_use_tool`) and `src/types/permission.rs:373` (`ToolPermissionContext`, the model for a context).
- Tests: `crates/claude-agent-rust-sdk/tests/control_protocol.rs`; parity cases in `parity/cases/`.

**Acceptance Criteria:**
- [ ] Given default options and a fake CLI that sends an `elicitation` control request, when the request arrives, then the SDK answers `{"subtype":"success","request_id":<its id>,"response":{"action":"decline"}}` (`tests/control_protocol.rs`)
- [ ] `ClaudeAgentOptions` has an `on_elicitation` callback option with a builder setter; the callback receives an `ElicitationRequest` and an `ElicitationContext` and returns a `Result<ElicitationResult, _>`
- [ ] `ElicitationContext` holds the control request's `request_id` and a cancellation signal of the type US-166 adds
- [ ] `ElicitationRequest`, `ElicitationContext` and `ElicitationResult` are `#[non_exhaustive]`; `ElicitationResult` is built with constructors and setters; `ElicitationMode` and `ElicitationAction` are `wire_enum!` types with `Unknown(String)`; unknown request keys are kept in an `extra` field
- [ ] Given a request holding `mcp_server_name`, `message`, `mode` `"url"`, `url`, `elicitation_id`, `requested_schema`, `title`, `display_name` and `description`, when the callback runs, then it receives each value in the matching field of `ElicitationRequest`, and its context's `request_id` equals the control request's
- [ ] Given a callback that returns an accept with content `{"name":"Test"}`, when the request arrives, then the answer's `response` is `{"action":"accept","content":{"name":"Test"}}`
- [ ] Given a callback that returns a cancel, when the request arrives, then the answer's `response` is `{"action":"cancel"}`
- [ ] Given a request whose `mode` is `"voice"`, when the callback runs, then `mode` is `ElicitationMode::Unknown("voice")`
- [ ] Given a callback that returns an error, when the request arrives, then the SDK answers with an error response holding the error's text
- [ ] Given a callback that waits on its context's signal, when the CLI sends `control_cancel_request` for that `elicitation` request, then the signal fires and no answer is written
- [ ] Given a callback that waits on its context's signal, when the CLI sends `control_cancel_request` naming another request id, then the signal does not fire and the callback's answer is written once it returns
- [ ] Given `on_elicitation` set, when the session starts, then the command line and the initialize request equal those of the same options without it
- [ ] A new parity case `parity/cases/elicitation-without-handler.json` has the fake CLI send an `elicitation` request with no handler set
- [ ] `parity/differences.toml` has a `[wire]` entry for that answer (Python answers an error, Rust and TypeScript decline) whose reason cites rule R3(b) and `sdk.mjs` `return{action:"decline"}`, and the new case exercises it
- [ ] `docs/migration.md` maps `onElicitation` to `on_elicitation`, and `CHANGELOG.md` has a `### Changed` entry for the decline and an `### Added` entry for the callback under `## Unreleased`
- [ ] In `parity/behaviors.toml`, row CT51 is `aligned` with `evidence` naming the test of the first criterion, and `[features.TS-069]` and `[features.TS-227]` are `aligned` with `evidence` naming the test of the sixth criterion

#### US-165: Answer user dialogs
**Description:** As a Rust application developer who renders the CLI's blocking dialogs, I want to declare the dialog kinds I can render and answer them in an `on_user_dialog` callback, so that a flow such as the refusal fallback prompt reaches my UI instead of degrading to its no-dialog behavior.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Rows and rule:** TS-070, TS-071 and TS-228 under R5. The CLI sends a dialog kind only when the session declared it, so leaving `supported_dialog_kinds` unset keeps today's behavior.

**Python reference:**
- **No Python counterpart.** `src/claude_agent_sdk/_internal/query.py:731-732` answers a `request_user_dialog` request with an error, and the initialize request (`src/claude_agent_sdk/_internal/query.py:374-391`) carries no `supportedDialogKinds`.

**TypeScript reference:**
- `sdk.d.ts:1928-1940` (`Options.onUserDialog`: with no callback "the SDK sends no answer"), `:1941-1962` (`Options.supportedDialogKinds`: "Requires `onUserDialog`; passing a non-empty list without the callback throws at option intake"), `:1679-1687` (`OnUserDialog`), `:11109-11123` (`UserDialogRequest`), `:11129-11134` (`UserDialogResult`: `{behavior:'completed', result}` or `{behavior:'cancelled'}`).
- `sdk.d.ts:5756-5767` (the `request_user_dialog` control request) and `:5144` (`supportedDialogKinds` in the initialize request).
- `sdk.mjs` `let r=await this.onUserDialog({dialogKind:e.request.dialog_kind,payload:e.request.payload,toolUseID:e.request.tool_use_id}` and `if(r===null)return Nl;return r}`.
- `sdk.mjs` `supportedDialogKinds requires an onUserDialog callback` and `forwardSubagentText:this.initConfig?.forwardSubagentText,supportedDialogKinds:this.initConfig?.supportedDialogKinds`.
- `sdk.mjs` `No onUserDialog handler for request_user_dialog`: with no callback, no answer is written.
- `sdk.d.ts:1941-1962` and `sdk.mjs` `jQ({supportedDialogKinds:me,onUserDialog:Be})`, called where the stdio `query()` reads its options, with `function jQ({supportedDialogKinds:e,onUserDialog:t})` throwing for a non-empty list without `onUserDialog`.
- `sdk.mjs` `return{subtype:"initialize",hooks:this.initHooksPayload,sdkMcpServers:t,sdkMcpServerConfigs:r,sdkMcpServerManifests:e,jsonSchema:this.jsonSchema`: the key order of the initialize request, in which `supportedDialogKinds` sits between `agentProgressSummaries` and `perTaskStopAffordance` (after `agentProgressSummaries` and `forwardSubagentText`, before `perTaskStopAffordance` and `mcpServers`).

**CLI evidence:** `cli 2.1.335` `request_user_dialog` and `supportedDialogKinds` (the CLI emits only declared kinds).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/control/handlers.rs:130-140` (`answer`) and `src/control/initialize.rs:176-208` (`forward_subagent_text` at `:197-199`, the model for a new initialize key).
- `crates/claude-agent-rust-sdk/src/types/options.rs:390-394` (`for_session`, where option checks run at connect).

**Acceptance Criteria:**
- [ ] `ClaudeAgentOptions` has `supported_dialog_kinds` (`Option<Vec<String>>`, unset by default) and an `on_user_dialog` callback option, each with a builder setter
- [ ] `UserDialogRequest` (`dialog_kind`, `payload`, `tool_use_id`), `UserDialogContext` (`request_id`) and `UserDialogResult` (`Completed` with a JSON result, `Cancelled`) are `#[non_exhaustive]`, and unknown request keys are kept in an `extra` field
- [ ] Given `supported_dialog_kinds` `["refusal_fallback_prompt"]` and a callback, when the session starts, then the initialize request holds `"supportedDialogKinds":["refusal_fallback_prompt"]`, placed between `agentProgressSummaries` and `perTaskStopAffordance` (after `forwardSubagentText`, before `mcpServers`), or where those keys would be when they are absent, as in the TypeScript initialize builder (`tests/control_protocol.rs`)
- [ ] Given a `request_user_dialog` request with `dialog_kind`, `payload` and `tool_use_id`, when the callback runs, then it receives the three values and the request id
- [ ] Given a callback that returns `Completed` with `{"choice":"retry"}`, when the request arrives, then the answer's `response` is `{"behavior":"completed","result":{"choice":"retry"}}`
- [ ] Given a callback that returns `Cancelled`, when the request arrives, then the answer's `response` is `{"behavior":"cancelled"}`
- [ ] Given a callback that returns an error, when the request arrives, then the SDK answers with an error response holding the error's text
- [ ] Given a non-empty `supported_dialog_kinds` and no callback, when `connect` or `query()` runs, then it fails with `ErrorKind::Config` and a message that names both options, and no process is started
- [ ] Given no callback and a `request_user_dialog` request, when it arrives, then the SDK answers the same error response as today
- [ ] Given default options, when the session starts, then the initialize request holds no `supportedDialogKinds` key and the command line is unchanged
- [ ] `docs/migration.md` maps `onUserDialog` and `supportedDialogKinds`, and `CHANGELOG.md` has an `### Added` entry under `## Unreleased`
- [ ] In `parity/behaviors.toml`, `[features.TS-070]`, `[features.TS-071]` and `[features.TS-228]` are `aligned` with `evidence` naming the tests of the fifth, third and fourth criteria

#### US-166: Decision classification and callback cancellation
**Description:** As a Rust application developer who prompts users for tool permissions, I want to tell the CLI how a decision was made and to learn when the CLI cancels a pending callback, so that the CLI records permanent and one-time grants correctly and my UI can dismiss a prompt that no longer matters.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Rows and rule:** TY46 under R5; CT85 under R5 for its in-scope half (a cancellation signal in the hook and permission contexts). Its other half, returning `null` to send no answer, serves out-of-band answers over remote transports and is excluded under R5.

**Python reference:**
- **No Python counterpart.** `src/claude_agent_sdk/types.py:263` and `:858-865`: `signal` is "Reserved for future abort signal support. Currently always None"; `src/claude_agent_sdk/_internal/query.py:474-480` cancels the callback task on `control_cancel_request`. `src/claude_agent_sdk/types.py:296-316`: `PermissionResultAllow` and `PermissionResultDeny` have no classification.

**TypeScript reference:**
- `sdk.d.ts:2701-2704` (`PermissionDecisionClassification`: `user_temporary`, `user_permanent`, `user_reject`; "If unset, the CLI infers conservatively") and `:2748-2760` (`decisionClassification` on both results).
- `sdk.mjs` `if(o===null)return Nl;return{...o,toolUseID:e.request.tool_use_id}`: the callback's result, classification included, is the answer.
- `sdk.d.ts:246-248` (`CanUseTool` receives `signal`) and `:1049-1050` (`HookCallback` receives `signal`).
- `sdk.mjs` `handleControlCancelRequest(e){let t=this.cancelControllers.get(e.request_id);if(t)t.abort()`: a `control_cancel_request` aborts the signal of that request.
- `claude-agent-sdk-typescript/CHANGELOG.md:957` (the `null` return, excluded here) and `:1138` (hook callbacks no longer swallow abort signals).

**CLI evidence:** `cli 2.1.335` `decisionClassification:Vd().optional()`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/types/permission.rs:406-431` (`PermissionResult`, variants `#[non_exhaustive]`) and `:373` (`ToolPermissionContext`, which derives `Clone`, `PartialEq`, `Eq`, `Default`).
- `crates/claude-agent-rust-sdk/src/types/hook.rs:1424-1429` (`HookContext {}`, "reserved for a future abort signal").
- `crates/claude-agent-rust-sdk/src/control/handlers.rs:60-82` (the callback future raced against the cancel) and `src/control/mod.rs:677` (`control_cancel_request`).

**Acceptance Criteria:**
- [ ] `PermissionDecisionClassification` is a `wire_enum!` type with `UserTemporary`, `UserPermanent`, `UserReject` and `Unknown(String)`, and both `PermissionResult` variants take it through a `with_decision_classification` setter
- [ ] Given a `can_use_tool` callback that allows with `UserPermanent`, when the request is answered, then the response holds `"decisionClassification":"user_permanent"` (`tests/control_protocol.rs`)
- [ ] Given a callback that denies with `UserReject`, when the request is answered, then the response holds `"decisionClassification":"user_reject"`
- [ ] Given a callback that sets no classification, when the request is answered, then the response holds no `decisionClassification` key, as today
- [ ] `ToolPermissionContext` and `HookContext` expose a cancellation signal of a new `#[non_exhaustive]` type with `is_cancelled()` and an async `cancelled()`, built on `tokio::sync` with no new dependency; both contexts keep their derives
- [ ] Given a `can_use_tool` callback that hands its signal to a spawned task and waits, when the CLI sends `control_cancel_request` for that request, then the spawned task sees `is_cancelled()` true and `cancelled()` resolves
- [ ] Given the same cancel, when it is handled, then no answer is written for the request, as today
- [ ] Given a hook callback in the same situation, when the CLI cancels its `hook_callback` request, then its signal fires
- [ ] Given a `control_cancel_request` for an unknown request id, when it arrives, then no signal fires and nothing is written
- [ ] Given default options and callbacks that ignore the signal, when a session runs the existing permission and hook tests, then the frames written are unchanged
- [ ] `docs/migration.md` maps `decisionClassification` and the `signal` option, and states that a `null` return is not offered (R5, remote transports only); `CHANGELOG.md` has an `### Added` entry under `## Unreleased`
- [ ] In `parity/behaviors.toml`, rows TY46 and CT85 are `aligned` with `evidence` naming the tests of the second and sixth criteria, and the `reason` of CT85 records the excluded `null` return

#### US-167: Search hints and instructions on the in-process server
**Description:** As a Rust developer who serves MCP tools in process, I want to give a tool a search hint, mark tools to always load, and give my server instructions, so that Claude finds and loads my tools as it does for a TypeScript server.

**Priority:** P1
**Size:** S
**Dependencies:** Blocked by US-092

**Rows and rule:** MC10 and MC41 under R5.

**Python reference:**
- `src/claude_agent_sdk/__init__.py:459-468` (`_build_meta`: only `anthropic/maxResultSizeChars`), `:277-282` (`tool()` takes no hint) and `:517-519` (`create_sdk_mcp_server` takes no instructions).

**TypeScript reference:**
- `sdk.d.ts:10976-10980` (`tool()` extras `searchHint` and `alwaysLoad`), `:689` (`instructions`) and `:691-698` (server-wide `alwaysLoad`, "OR'd" with the per-tool value).
- `sdk.mjs` `function QG(e,t,n,r,o){let s={};if(o?.searchHint)s["anthropic/searchHint"]=o.searchHint` and `if(o?.alwaysLoad)s["anthropic/alwaysLoad"]=!0`.
- `sdk.mjs` `_meta:e.alwaysLoad?{"anthropic/alwaysLoad":!0,...r._meta}:r._meta`.
- `sdk.mjs` `...this._instructions&&{instructions:this._instructions}`: the key is sent only for a non-empty text.

**CLI evidence:** `cli 2.1.335` `anthropic/searchHint` and `anthropic/alwaysLoad`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/mcp/tool.rs:571` (`annotations`, the model for a setter) and `:605-617` (`to_wire`, where `_meta` holds `anthropic/maxResultSizeChars`).
- `crates/claude-agent-rust-sdk/src/mcp/server.rs:89-100` (`create_sdk_mcp_server`) and `:168-172` (the `initialize` result).
- Tests: `crates/claude-agent-rust-sdk/tests/sdk_mcp.rs`.

**Acceptance Criteria:**
- [ ] `SdkMcpTool` has `search_hint` and `always_load` setters
- [ ] A new `#[non_exhaustive]` `SdkMcpServerOptions` (`new()`, setters `version`, `instructions`, `always_load`) is accepted by a new `create_sdk_mcp_server_with_options`; `create_sdk_mcp_server` keeps its signature and output
- [ ] Given a tool with `search_hint("find files")`, when the CLI sends `tools/list`, then the tool holds `"_meta":{"anthropic/searchHint":"find files"}` (`tests/sdk_mcp.rs`)
- [ ] Given a tool with `always_load(true)`, when the CLI sends `tools/list`, then the tool holds `"_meta":{"anthropic/alwaysLoad":true}`
- [ ] Given a tool with `search_hint("")` or `always_load(false)`, when the CLI sends `tools/list`, then the tool holds no `_meta` key
- [ ] Given a server with `always_load(true)` and a tool with a search hint, when the CLI sends `tools/list`, then that tool's `_meta` is `{"anthropic/alwaysLoad":true,"anthropic/searchHint":...}`, keys in that order
- [ ] Given a tool with `max_result_size_chars` and a search hint, when the CLI sends `tools/list`, then its `_meta` holds both keys
- [ ] Given a server with `instructions("Use the cache first")`, when the CLI sends `initialize`, then the result holds `"instructions":"Use the cache first"`
- [ ] Given a server with `instructions("")`, when the CLI sends `initialize`, then the result holds no `instructions` key
- [ ] Given servers and tools built without the new setters, when the CLI sends `initialize` and `tools/list`, then the answers equal today's, and the command line and the initialize request are unchanged
- [ ] `docs/migration.md` maps `tool()` extras and `createSdkMcpServer({ instructions, alwaysLoad })`, and `CHANGELOG.md` has an `### Added` entry under `## Unreleased`
- [ ] In `parity/behaviors.toml`, rows MC10 and MC41 are `aligned` with `evidence` naming the tests of the third and eighth criteria

#### US-168: A context for in-process tool handlers
**Description:** As a Rust developer who serves long-running MCP tools in process, I want a handler that receives its request id, the call's `_meta`, a cancellation signal and a way to send progress, notifications and requests to the CLI, so that my tool reports progress, asks the client what it needs, and stops when the CLI cancels the call.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-132
**Dependency notes:** Blocked by US-092 and US-132 (messages a server starts reach the CLI as `mcp_message` control requests)

**Rows and rule:** MC68 under R5 (the audit verdict was P, but Python has no such capability). MC67 under R3(b): TypeScript sends each message a server starts to the CLI as an `mcp_message` control request, where Python refuses or drops it. US-132 built that path for rmcp servers; a native handler can start traffic only through this context, so this story closes the row.

**Python reference:**
- `src/claude_agent_sdk/__init__.py:633`: `result = await tool_def.handler(arguments)`, with no context.
- `src/claude_agent_sdk/types.py:941-943`: requests and notifications a server sends to the client "are not forwarded yet"; `src/claude_agent_sdk/_internal/sdk_mcp_bridge.py:217-223`: a request other than `ping` is refused with "method not found" (MC67).

**TypeScript reference:**
- `sdk.d.ts:10976`: a `tool()` handler receives `(args, extra)`.
- `sdk.mjs` `signal:s.signal,sessionId:r?.sessionId,_meta:e.params?._meta` and `sendNotification:async(c)=>{if(s.signal.aborted)return;`: the context of each request, whose notifications stop once the request is cancelled.
- `sdk.mjs` `.then(async(c)=>{if(s.signal.aborted)return;`: the result of a cancelled request is not sent.
- `sdk.mjs` `sendRequest:async(c,d,p)=>{if(s.signal.aborted)throw new de(_e.ConnectionClosed,"Request was cancelled")`: a request from a cancelled call fails without being sent.
- `sdk.mjs` `let n={type:"control_request",request_id:Oa(),request:{subtype:"mcp_message",server_name:e,message:t}}`: each notification or request the server starts is written as an `mcp_message` control request; `if(o.onmessage)o.onmessage(r.message);return{mcp_response:{jsonrpc:"2.0",result:{},id:0}}`: the CLI's JSON-RPC answer comes back in an `mcp_message` and is handed to the server, which resolves the request (MC67).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/mcp/tool.rs:350-356` (`ToolHandler`, a function of the arguments only).
- `crates/claude-agent-rust-sdk/src/mcp/server.rs` (the native server's `tools/call`) and the outgoing path US-132 adds.
- Tests: `crates/claude-agent-rust-sdk/tests/sdk_mcp.rs`.

**Acceptance Criteria:**
- [ ] `SdkMcpTool` has constructors that take a handler of `(arguments, ToolCallContext)`; `ToolCallContext` is `#[non_exhaustive]` and `Clone`, and the existing constructors keep their signatures
- [ ] Given a context handler and a `tools/call` with JSON-RPC id 7 and `"_meta":{"progressToken":"t1"}`, when the handler runs, then its context returns the request id 7 and that `_meta` (`tests/sdk_mcp.rs`)
- [ ] Given the same call, when the handler calls `send_progress` with progress 1 and total 2, then the CLI receives an `mcp_message` control request for the server holding `{"jsonrpc":"2.0","method":"notifications/progress","params":{"progressToken":"t1","progress":1,"total":2}}`, before the call's answer
- [ ] Given a call without a progress token, when the handler calls `send_progress`, then nothing is written and the call returns `Ok`
- [ ] Given a handler that calls `send_notification` with `notifications/message` and parameters, when it runs, then the CLI receives that notification in an `mcp_message` control request
- [ ] Given a handler that calls `send_request` with `sampling/createMessage` and parameters, when it runs, then the CLI receives an `mcp_message` control request for the server holding a JSON-RPC request with that method, those parameters and an id
- [ ] Given that request, when the CLI sends an `mcp_message` holding the JSON-RPC response with the same id and a `result`, then `send_request` returns that `result` to the handler
- [ ] Given a running call, when the CLI sends `notifications/cancelled` with `requestId` 7 in an `mcp_message`, then the context's `is_cancelled()` turns true and its `cancelled()` resolves
- [ ] Given that cancellation, when the handler calls `send_notification` afterwards, then nothing is written
- [ ] Given that cancellation, when the handler calls `send_request` afterwards, then it returns an error and nothing is written
- [ ] Given a session that has closed, when a handler calls `send_notification`, then nothing is written and no error reaches the program
- [ ] Given tools built with the existing constructors, when the CLI calls them, then the frames written equal today's
- [ ] `docs/migration.md` maps the TypeScript handler's `extra` to `ToolCallContext`, and `CHANGELOG.md` has an `### Added` entry under `## Unreleased`
- [ ] In `parity/behaviors.toml`, row MC67 (rule R3(b)) is `aligned` with `evidence` naming the tests of the fifth and sixth criteria, and row MC68 (rule R5) with `evidence` naming the tests of the second and third criteria

#### US-169: Per-server timeout and tool policy in initialize
**Description:** As a Rust developer who serves MCP tools in process, I want to set a tool-call timeout and per-tool permission policies on my server, so that a slow tool gets its own limit and a sensitive tool always asks or is always denied, as with a TypeScript server.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-116

**Rows and rule:** MC71 under R5. The CLI reads these settings only from the initialize request, and ignores a timeout for a server already registered through `--mcp-config`, so a server that carries settings is named in the initialize request instead of on the command line.

**Python reference:**
- **No Python counterpart.** `src/claude_agent_sdk/types.py:933` (`McpSdkServerConfig`: `type`, `name`, `instance`) and `src/claude_agent_sdk/_internal/transport/subprocess_cli.py:616-641` (SDK servers on `--mcp-config` as `{"type":"sdk","name":...}`).

**TypeScript reference:**
- `sdk.d.ts:1340-1357` (`McpSdkServerConfig.timeout` and `tools`), `:1451-1458` (`McpServerToolPolicy`), `:699-707` (`createSdkMcpServer({ timeout })`).
- `sdk.d.ts:5067-5078`: the initialize request's `sdkMcpServers` (names) and `sdkMcpServerConfigs` (settings keyed by name; names not in `sdkMcpServers` are ignored).
- `sdk.mjs` `return{subtype:"initialize",hooks:this.initHooksPayload,sdkMcpServers:t,sdkMcpServerConfigs:r,sdkMcpServerManifests:e,jsonSchema:this.jsonSchema`: the two keys come right after `hooks`; Rust's request places `agents` next (`src/control/initialize.rs:176-208`).
- `sdk.mjs` `let t=this.sdkMcpServers.size>0?Array.from(this.sdkMcpServers.keys()):void 0` and `n=Array.from(this.sdkMcpServers).flatMap(([s,{settings:i}])=>Object.keys(i).length>0?[[s,i]]:[])`: a server's settings are sent only when it has some.
- `claude-agent-sdk-typescript/CHANGELOG.md:693`: the per-server timeout.

**CLI evidence:** `cli 2.1.335` `initialize: ignoring sdkMcpServerConfigs (not an object keyed by server name)` and `is already registered, so a different timeout`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/types/config.rs:586-595` (`McpSdkServerConfig { name, instance }`) and the split of servers between the command line and the initialize request (`McpServers::split`, used at `src/transport/command.rs:130-140`).
- `crates/claude-agent-rust-sdk/src/control/initialize.rs:176-208` (the initialize request).
- Tests: `crates/claude-agent-rust-sdk/tests/mcp_delivery.rs`, `tests/offline_cli.rs` (run by the CI `offline-cli` job).

**Acceptance Criteria:**
- [ ] `McpSdkServerConfig` has `timeout` and `tool_policies` setters; `McpServerToolPolicy` is `#[non_exhaustive]` (`name`, `permission_policy`, `org_max_permission`, `extra`), and its two policy fields are `wire_enum!` types with `Unknown(String)`
- [ ] Given an SDK server `slow` with a timeout of 120 s, when the session starts, then the initialize request holds `"sdkMcpServers":["slow"]` and then `"sdkMcpServerConfigs":{"slow":{"timeout":120000}}`, both right after `hooks` and before `agents`, as in TypeScript (`tests/mcp_delivery.rs`)
- [ ] Given the same server, when the command line is built, then `--mcp-config` does not name `slow`
- [ ] Given an SDK server `guarded` with the policy `{"name":"delete","permission_policy":"always_deny"}`, when the session starts, then `sdkMcpServerConfigs` holds `"guarded":{"tools":[{"name":"delete","permission_policy":"always_deny"}]}`
- [ ] Given `slow` and a second SDK server `plain` without settings, when the session starts, then `plain` stays on `--mcp-config` and is not in `sdkMcpServers`
- [ ] Given a policy read from JSON with `"permission_policy":"ask_twice"`, when the session starts, then it is sent as written
- [ ] Given `slow`, when the CLI sends `tools/list` for it in an `mcp_message`, then its tools answer as for a server on `--mcp-config`
- [ ] Given a CLI that ignores `sdkMcpServerConfigs`, when it calls a tool of `slow`, then the call is answered
- [ ] Given SDK servers without settings, when the session starts, then the command line and the initialize request equal today's
- [ ] A new ignored test in `tests/offline_cli.rs` starts the pinned CLI with `slow` in the initialize request and `plain` on `--mcp-config`, and `mcp_status` lists both servers as connected
- [ ] `docs/migration.md` maps `timeout` and `tools` of `McpSdkServerConfig`, and `CHANGELOG.md` has an `### Added` entry under `## Unreleased`
- [ ] In `parity/behaviors.toml`, row MC71 is `aligned` with `evidence` naming the tests of the second and fourth criteria

#### US-170: Archive and unarchive sessions
**Description:** As a Rust application developer who shows a session picker, I want to archive and unarchive sessions and to see which sessions are archived, so that my picker hides and shows the same sessions as Claude Code and the TypeScript SDK.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092

**Rows and rule:** SE200 (TS-021, TS-022, and the `archived` field of TS-012 and TS-013) under R5. The CLI owns the format of `archived.json` and clears the mark when a prompt follows (R1 for its meaning).

**Python reference:**
- **No Python counterpart.** `src/claude_agent_sdk/types.py:2200` (`SDKSessionInfo`, no `archived`); no archive function.

**TypeScript reference:**
- `sdk.d.ts:153` (`archiveSession`), `:11074` (`unarchiveSession`), `:6770-6774` (`archived`: "false if it was and has been unarchived, or a prompt was sent in it since. Absent if it never was, and with a sessionStore"); `claude-agent-sdk-typescript/CHANGELOG.md:124`.
- `sdk.mjs` `async function ote(e,t,n,r){let o=kk(e,t),s=ie({archived:n.archived,at:new Date().toISOString(),by:n.by})`: writes `<project dir>/<id>/archived.json` with mode 0600 in a directory of mode 0700; `setSessionArchived: session not found` and `Archiving is not supported with sessionStore`.
- `sdk.mjs` `var KHe=W(()=>k({archived:x(),at:s_({offset:!0})})),Tk=4096` and `function nG(e,t){if(!e?.archived)return e?.archived;`: the mark is read up to 4,096 bytes, and an archived session reads `false` once a user prompt newer than `at` is in its head or tail.

**CLI evidence:** `cli 2.1.335` `function g(e,t){return F(z(e),t,"archived.json")}` (the CLI reads the same file).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/disk.rs:143` (`list_sessions`), `:204` (`get_session_info`); `src/sessions/store.rs:162`, `:270` (the store variants).
- `crates/claude-agent-rust-sdk/src/sessions/mod.rs:103-110` (`SdkSessionInfo`).
- `crates/claude-agent-rust-sdk/src/sessions/mutations.rs:239` (`delete_session`, the model for a disk mutation).
- Tests: `crates/claude-agent-rust-sdk/tests/sessions.rs`, `tests/session_mutations.rs`.

**Acceptance Criteria:**
- [ ] Given a session on disk, when `archive_session` runs, then `<project dir>/<id>/archived.json` holds `{"archived":true,"at":<ISO 8601 time with offset>,"by":"sdk"}` (`tests/session_mutations.rs`)
- [ ] Given the same call on Unix, then the file has mode 0600 and a `<id>/` directory it created has mode 0700
- [ ] Given an archived session, when `unarchive_session` runs, then the file holds `"archived":false` with a new `at`
- [ ] Given an id that is not a UUID, when `archive_session` runs, then it fails with `ErrorKind::Config` and writes nothing
- [ ] Given a UUID with no transcript in any project, when `archive_session` runs, then it fails with `ErrorKind::SessionNotFound` and writes nothing
- [ ] `SdkSessionInfo` has `archived: Option<bool>`, serialized only when set
- [ ] Given a session with no `archived.json`, when it is listed, then `archived` is `None` and the rest of its `SdkSessionInfo` equals today's
- [ ] Given a session archived at time T with no user prompt after T, when it is listed or read with `get_session_info`, then `archived` is `Some(true)`
- [ ] Given a session archived at time T whose transcript ends with a user prompt dated after T, when it is listed, then `archived` is `Some(false)`
- [ ] Given an `archived.json` that is not valid JSON, lacks `at`, or is over 4,096 bytes, when the session is listed, then `archived` is `None`
- [ ] Given a session read through a store, when it is listed, then `archived` is `None`
- [ ] `docs/migration.md` maps `archiveSession`, `unarchiveSession` and `archived`, and `CHANGELOG.md` has an `### Added` entry under `## Unreleased`
- [ ] In `parity/behaviors.toml`, row SE200 is `aligned` with `evidence` naming the test of the first criterion, and `[features.TS-021]` and `[features.TS-022]` are `aligned` with `evidence` naming the tests of the first and third criteria

#### US-171: Hide programmatic sessions and read system messages
**Description:** As a Rust application developer who shows a session picker, I want to hide the sessions that programs started and to read the system messages of a session, so that my picker lists and shows sessions as Claude Code and the TypeScript SDK do.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-101
**Dependency notes:** Blocked by US-092 and US-101 (the crate's `sdk-rs` entrypoint label)

**Rows and rule:** SE201 (the `includeProgrammatic` option of TS-012) and SE202 (the `includeSystemMessages` option of TS-014), both under R5.

**Python reference:**
- **No Python counterpart.** `src/claude_agent_sdk/_internal/sessions.py:680-685` (`list_sessions`: `directory`, `limit`, `offset`, `include_worktrees`), `:1284` (`get_session_messages`, user and assistant messages only).

**TypeScript reference:**
- `sdk.d.ts:1255-1261` (`includeProgrammatic`, ignored with a store) and `sdk.mjs` `LLe=new Set(["sdk-cli","sdk-ts","sdk-py"])`, `return o==="daemon"||o==="daemon-worker"`, `includeProgrammatic:l}=e??{},c=i??0,d=l??!0`: a session is programmatic when its `entrypoint` is one of the three labels, or when the `sessionKind` of its first entry with a `parentUuid` is `daemon` or `daemon-worker`.
- `sdk.d.ts:998-1004` (`includeSystemMessages`, default false), `:7507-7508` (`SessionMessage.type` includes `'system'`); `sdk.mjs` `function HW(e,t){if(e.type==="user"||e.type==="assistant");else if(e.type==="system"&&t);else return!1;`; `claude-agent-sdk-typescript/CHANGELOG.md:1451`.

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/sessions/disk.rs:143` (`list_sessions`), `:261` (`get_session_messages`); `src/sessions/store.rs:162`, `:301` (the store variants).
- `crates/claude-agent-rust-sdk/src/sessions/options.rs:20` (`ListSessionsOptions`) and `:69` (`SessionMessagesOptions`); `src/sessions/mod.rs:163` (`SessionMessageType`: `User`, `Assistant`).
- Tests: `crates/claude-agent-rust-sdk/tests/sessions.rs`.

**Acceptance Criteria:**
- [ ] `ListSessionsOptions` has `include_programmatic`, `true` by default, with a setter
- [ ] Given `include_programmatic(false)` and sessions whose `entrypoint` is `sdk-cli`, `sdk-ts`, `sdk-py`, `sdk-rs` and `cli`, when sessions are listed, then only the `cli` session is returned (`tests/sessions.rs`)
- [ ] Given `include_programmatic(false)` and a session whose first entry with a `parentUuid` has `"sessionKind":"daemon-worker"`, when sessions are listed, then it is not returned
- [ ] Given `include_programmatic(false)` and a session with no `entrypoint` and no `sessionKind`, when sessions are listed, then it is returned
- [ ] Given the default, when sessions are listed, then the result equals today's
- [ ] `SessionMessagesOptions` has `include_system_messages`, `false` by default, and `SessionMessageType` has a `System` variant
- [ ] Given `include_system_messages(true)` and a transcript with a `system` entry on its main chain, when `get_session_messages` runs, then that entry is returned with type `System`, in chain order
- [ ] Given the same option, when `get_session_messages_from_store` reads the same transcript, then it returns the same messages
- [ ] Given the default, when `get_session_messages` runs, then no `system` entry is returned, as today
- [ ] `parity/differences.toml` has a `[behavior]` entry for `sdk-rs` counted as programmatic (TypeScript knows only its own three labels) whose reason cites rule R5 and US-101
- [ ] `docs/migration.md` maps `includeProgrammatic` and `includeSystemMessages`, and `CHANGELOG.md` has an `### Added` entry under `## Unreleased`
- [ ] In `parity/behaviors.toml`, rows SE201 and SE202 are `aligned` with `evidence` naming the tests of the second and seventh criteria

#### US-172: Typed inputs for the TypeScript-only hook events
**Description:** As a Rust application developer who registers hooks for events such as `SessionStart` or `FileChanged`, I want a typed input for each of them, so that I read their fields without parsing raw JSON.

**Priority:** P2
**Size:** L
**Dependencies:** Blocked by US-092

**Rows and rule:** the 24 `in-scope-raw` S15 rows (TS-150, TS-153, TS-154, TS-155, TS-157, TS-158, TS-162, TS-163, TS-164, TS-166 to TS-180), with TS-030 (`HOOK_EVENTS`) and TS-031 (`EXIT_REASONS`): R4, outside the score. Registering any of these events already works in the three SDKs; only the typed input is new.

**Python reference:**
- **No Python counterpart.** `src/claude_agent_sdk/types.py:323-334` (`HookEvent`, ten names) and `:536-547` (`HookInput`, ten typed inputs).

**TypeScript reference:**
- `sdk.d.ts:1044` (`HOOK_EVENTS`, 35 names), `:845` (`EXIT_REASONS`: `clear`, `resume`, `logout`, `prompt_input_exit`, `other`), `:193` (`BaseHookInput`).
- The 24 inputs, by line of `sdk.d.ts`: `PostToolBatch` `:2862`, `UserPromptExpansion` `:11136`, `SessionStart` `:7540`, `SessionEnd` `:7479`, `StopFailure` `:10799`, `Interrupt` `:1176`, `PostCompact` `:2804`, `PreModelSwitch` `:2934`, `PostModelSwitch` `:2813`, `PermissionDenied` `:2706`, `Setup` `:10557`, `TeammateIdle` `:10933`, `TaskCreated` `:10921`, `TaskCompleted` `:10909`, `Elicitation` `:775`, `ElicitationResult` `:827`, `ConfigChange` `:416`, `WorktreeCreate` `:11193`, `WorktreeRemove` `:11206`, `InstructionsLoaded` `:1163`, `CwdChanged` `:710`, `FileChanged` `:859`, `DirectoryAdded` `:753`, `MessageDisplay` `:1515` (115 fields, `hook_event_name` included).

**Rust starting point:**
- `crates/claude-agent-rust-sdk/src/types/hook.rs:21-45` (`HookEvent`, 11 named events), `:101` (`HookInputBase`), `:403` (`PreSkillShellCommandHookInput`, the model for a new input), `:429-439` (`HookInput` and its rule: a payload of the wrong shape becomes `Unknown`), `:466-500` (`hook_input_variants!`, `from_wire` and `to_wire`).
- Tests: `crates/claude-agent-rust-sdk/tests/` hook input tests and `src/types/hook.rs` unit tests.

**Acceptance Criteria:**
- [ ] `HookEvent` has a variant for each of the 24 events, and an associated list of the 35 event names in the order of `HOOK_EVENTS`
- [ ] `HookInput` has a variant for each of the 24 events, each holding a `#[non_exhaustive]` struct with `HookInputBase`, the fields of its `sdk.d.ts` type, and an `extra` field
- [ ] `ExitReason` is a `wire_enum!` type with the five `EXIT_REASONS` values and `Unknown(String)`, used by the `SessionEnd` input
- [ ] Given one fixture per event, built from the fields of its `sdk.d.ts` type, when `HookInput::from_wire` reads it, then it returns that event's typed variant (one table-driven test over the 24 fixtures)
- [ ] Given each fixture, when it is read and written back with `to_wire`, then the result equals the fixture, an extra key included
- [ ] Given a `SessionEnd` input whose `reason` is `5`, when it is read, then it becomes `HookInput::Unknown` holding the raw JSON, as for an existing event of the wrong shape
- [ ] Given a `SessionEnd` input whose `reason` is `"timeout"`, when it is read, then `reason` is `ExitReason::Unknown("timeout")`
- [ ] Given a hook registered for `FileChanged`, when the fake CLI sends a `hook_callback` for it, then the callback receives the typed `FileChanged` input
- [ ] `CHANGELOG.md` has a `### Changed` entry under `## Unreleased` warning that these 24 events no longer arrive as `HookInput::Unknown`
- [ ] In `parity/behaviors.toml`, the 24 S15 rows stay outside the score (`R4`) and record `evidence` naming the test of the fourth criterion

---

### EP-035: Certification at 100/100

Every scored row of `parity/behaviors.toml` is `aligned` and every in-scope TypeScript-only feature is implemented, so `cargo xtask parity-score` prints 100/100 for the behaviors and for the features, and CI fails the day a change reopens a gap. The three-way harness passes with every difference explained, and the user-facing pages say what the crate now matches, with the score stated only where the repository generates it.

**Definition of Done:**
- `cargo xtask parity-score --deny-gaps` exits 0 on the repository, and the CI `parity` job runs it on Linux, macOS and Windows.
- `parity/behaviors.toml` holds no `gap` and no `story`; every row aligned during this PRD names a Rust test or a parity case as `evidence`.
- `cargo xtask parity-diff --typescript` reports every case `match` or skipped for TypeScript with its mark, with no stale entry, three runs in a row.
- `docs/migration.md`, `README.md` and the hand-written part of `docs/parity.md` describe the crate against both SDKs, and the only "100/100" or "100%" is in the generated region.

**Python reference** (root `/home/arthur/dev/claude-agent-sdk-python`, commit `42ade7e`):
- No Python counterpart: the certification measures the port against the pin; the rows cite Python one by one.

**TypeScript reference** (`@anthropic-ai/claude-agent-sdk@0.3.335`, or `0.3.N` after US-098):
- No TypeScript counterpart: the certification measures the port against the release `TS_SDK_VERSION` names.

**Rust starting point:**
- `.github/workflows/ci.yml:190-210` (job `parity`), `crates/claude-agent-rust-sdk/tests/workspace.rs:1024-1032` (its policy test).
- `xtask/src/parity/page.rs:24-31` (`UNSUPPORTED_CLAIMS`, extended with `100/100` by US-093).
- `docs/migration.md:225-234` ("What has no counterpart", which calls the TypeScript-only features out of scope), `README.md:216` and `:239-254` (the parity statements), `docs/parity.md:1-24` (the hand-written introduction).
- `docs/research/three-way-parity-audit.md` and `parity/behaviors-baseline.txt` (US-092: the rows aligned at import, the only ones whose `evidence` may be `audit-2026-12-03`).

#### US-173: Close the ledger at 100/100
**Description:** As the SDK maintainer, I want the ledger certified closed, the strict score enforced by CI, the three-way harness rerun, and the user-facing pages updated, so that "behaves like the official Python and TypeScript SDKs" is a fact the repository measures on every pull request and not a claim.

**Priority:** P1
**Size:** M
**Dependencies:** Blocked by US-092, US-093, US-094, US-095, US-096, US-097, US-098, US-099, US-100, US-101, US-102, US-103, US-104, US-105, US-106, US-107, US-108, US-109, US-110, US-111, US-112, US-113, US-114, US-115, US-116, US-117, US-118, US-119, US-120, US-121, US-122, US-123, US-124, US-125, US-126, US-127, US-128, US-129, US-130, US-131, US-132, US-133, US-134, US-135, US-136, US-137, US-138, US-139, US-140, US-141, US-142, US-143, US-144, US-145, US-146, US-147, US-148, US-149, US-150, US-151, US-152, US-153, US-154, US-155, US-156, US-157, US-158, US-159, US-160, US-161, US-162, US-163, US-164, US-165, US-166, US-167, US-168, US-169, US-170, US-171

**Python reference:**
- No Python counterpart: certification of the ledger.

**TypeScript reference:**
- No TypeScript counterpart: certification of the ledger.

**Rust starting point:**
- `.github/workflows/ci.yml:190-210`: the `parity` job, where US-097 added `cargo xtask parity-score` without `--deny-gaps`.
- `crates/claude-agent-rust-sdk/tests/workspace.rs:1024-1032` (`ci_checks_the_parity_ledgers_on_every_pull_request`).
- `docs/migration.md:233-234`: "The TypeScript-only features (`startup`, `prewarm`, `setMcpServers`, and similar) are out of scope, as they are for the Python SDK."
- `parity/README.md` (the behavior ledger section of US-092), `CHANGELOG.md` (`## Unreleased`).

**Acceptance Criteria:**
- [ ] Given the repository, when `cargo xtask parity-score --deny-gaps` runs, then it exits 0 and prints 100/100 for every area, for the behavior total and for the features
- [ ] Given `parity/behaviors.toml`, then no table holds `status = "gap"` or a `story` key
- [ ] Given `parity/behaviors.toml`, then every row whose `evidence` is `audit-2026-12-03` is listed in `parity/behaviors-baseline.txt`, which is unchanged since the import of US-092, and every other `aligned` row names a Rust test or a `parity/cases/<case>.json`
- [ ] Given the `parity` job of `.github/workflows/ci.yml`, then its score step runs `cargo xtask parity-score --deny-gaps` on its three operating systems
- [ ] Given `ci_checks_the_parity_ledgers_on_every_pull_request` in `tests/workspace.rs`, then it asserts that the `parity` job of `ci.yml` runs `cargo xtask parity-score --deny-gaps`, and fails on a job that runs `parity-score` without the flag
- [ ] Given a fixture ledger with one `gap` row, when `cargo xtask parity-score --deny-gaps` reads it, then it exits non-zero and names the row and its story
- [ ] Given the corpus, when `cargo xtask parity-diff --typescript --repeat 3` runs, then every case prints `match` or the TypeScript skip line of its mark, the three runs agree, and no entry is stale
- [ ] Given `parity/surface.toml` and `parity/tests.toml`, then neither holds a `pending` entry, and the `[unclassified]` table of `parity/differences.toml` is empty
- [ ] Given `docs/migration.md`, then the line that calls the TypeScript-only features out of scope is replaced by the list of the TypeScript-only features the crate implements, each with its opt-in option or method, and a pointer to the `reason` of each excluded feature in `parity/behaviors.toml`
- [ ] Given `README.md`, then its parity statements name both reference SDKs and point to the generated region of `docs/parity.md` for the versions and the score, adding no version literal that `upstream-sync` would have to move
- [ ] Given hand-written text in `README.md`, `docs/migration.md` or `docs/parity.md` that claims "100/100", "100%" or "full parity", when `parity-check` runs, then it fails, so the score appears only in the generated region
- [ ] Given `CHANGELOG.md`, then an entry under `## Unreleased` states that the crate is measured against both reference SDKs by `parity/behaviors.toml`, and that CI fails on any reopened gap

## Risks & Mitigations

| Risk | Probability | Impact | Mitigation |
|---|---|---|---|
| Default changes break existing Rust programs (stderr piped and copied, no separate process group, the `sdk-cli` label, typed responses that no longer invent values) | High: they are intended | Medium | Minor version; each change has a `CHANGELOG.md` entry with the old behavior, the new one, and the opt-in that restores the old one where it is safe |
| A reference changes between two pin moves | High | Medium | The three-way harness runs in CI (US-097); US-098 reclassifies the rows a move changes |
| A row is marked aligned without proof | Medium | High | `parity-check` refuses an aligned row whose `evidence` does not resolve to an existing test or case; the audit literal `audit-2026-12-03` is accepted only on the rows aligned at import, listed in `parity/behaviors-baseline.txt` (US-093) |
| The npm package is unavailable when CI runs | Low | Medium | Integrity-checked download with a CI cache (US-094); a failed download fails the job, it never skips TypeScript silently |
| New code paths lower coverage under 91.5% | Medium | High | Every story adds offline tests with the fake CLI or the mock transport |
| Windows and macOS rows cannot be proven on the Linux workstation | Medium | Medium | Tests gated with `cfg` run on the CI matrix; the ledger row is closed only by a test that CI runs |
| 82 stories drift from one another | Medium | Medium | Every area story closes only its listed rows; EP-035 reruns the whole harness |

## Non-Goals

- **The same API shape as Python or TypeScript.** Names, types, async style and error wording are R4 and stay Rust.
- **TypeScript features R5 excludes:** the browser SDK, the bridge, remote sessions, and APIs tagged `@alpha`, `@internal` or `@deprecated` or named experimental (48 features, listed in `parity/behaviors.toml` with reasons; Technical Decision 9).
- **Shipping the CLI binary inside the crate:** crates.io refuses it (Research Finding 6). US-114 installs it on request instead.
- **Sending `sdk-py` or `sdk-ts`:** it would report Rust sessions as another SDK's.
- **Changing the upstream SDKs or the CLI.** Asking Anthropic to add `sdk-rs` to the CLI is the owner's action.
- **Reproducing a reference failure that R0 guards against:** the two path guards and the blank-deny sentence stay.
- **Paid end-to-end runs as acceptance.** Behavior is proven with the fake CLI, the mock transport, and the real CLI offline; a paid run is the owner's call.
- **The Windows differential job:** `tasks/prd-parity-hardening.md` EP-011 (US-056, US-057) owns it.
- **Typed inputs for the 24 TypeScript-only hook events as a requirement:** they are R4; US-172 is P2 and outside the score.

## Files NOT to Modify

- `upstream/claude-agent-sdk-python/**`: read-only reference, moved only by `cargo xtask upstream-sync <tag>` in US-098.
- `/home/arthur/dev/claude-agent-sdk-python/**` and `/home/arthur/dev/claude-agent-sdk-typescript/**`: reference checkouts; nothing is written under them.
- The downloaded TypeScript package (`target/` after US-094, or a scratch copy): read-only, checked against its integrity.
- `~/.cache/claude-sdk-rust-audit/**`: the audit record US-092 imports from; read-only.
- `.github/workflows/actions.lock`: only through `gh actions-lock`.
- `Cargo.lock`: only through cargo.
- The `parity:table` region of `docs/migration.md`, the `parity:page` region of `docs/parity.md`, which holds the score US-093 adds: only through their xtask commands.
- `docs/research/*.md` and `docs/validation/*.md`: dated records; new findings go into new files.
- The workspace version, its copies, and the released sections of `CHANGELOG.md`: only through `cargo xtask release prepare`; entries go under `## Unreleased` by hand.
- The pinned version copies (`CLI_VERSION`, `UPSTREAM_SDK_VERSION`, the upstream commit, and `TS_SDK_VERSION` once US-094 adds it): only through `cargo xtask upstream-sync`.
- `tasks/prd-claude-agent-rust-sdk.md`, `tasks/prd-parity-hardening.md`, `tasks/prd-distribution-release.md`, `tasks/prd-upstream-watch-2026-12.md` and their status files: other PRDs.
- The `[workspace.lints.clippy]` block of the root `Cargo.toml`, `clippy.toml`, and the 91.5% coverage floor in `.github/workflows/ci.yml`.
- The existing exit codes (64, 65, 66, 67) and init-frame keys (`fake_args`, `fake_env`, `fake_pid`) of `crates/fake-claude`: add, never change.

## Open Questions

- **The entrypoint label** (Technical Decision 5). The owner chose `sdk-rs` on 2026-11-21. This PRD sends `sdk-cli` by default under R1. If the owner keeps `sdk-rs`, US-101 shrinks to recording TR32 as `excluded`, with the owner's decision as the reason, and the target becomes 436 of 436 with that exclusion stated on the parity page.
- **Billing under `sdk-cli`** (A6). Only a paid call can tell whether plan credits apply; the owner decides whether to spend it.
- **Owner actions on GitHub:** the request to add `sdk-rs` to the CLI, and closing issues #12 and #13, which commit `7badcae` covers.
- **SE4 and SE16** (listing tie order, title cut in UTF-16 units). The CLI's own `/resume` uses TypeScript's rules. This PRD reads them as presentation and keeps Python's (R3(d)). If the owner reads R1 as covering the CLI's listing semantics, two rows join US-134.
- **In-process MCP manifests** (MC72, CT87). They are kept off as in Python. If startup-time parity with TypeScript matters, they become an opt-in story.
- **D28 and D03/D06.** If the CLI reads `error_code` from SDK answers, R1 picks TypeScript's answer shape (not shown so far). Python deliberately lets the caller's `CLAUDECODE` override the inherited one; the PRD keeps Python's behavior (R3(d)).
[/PRD]
