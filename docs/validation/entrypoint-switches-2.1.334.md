# What CLI 2.1.330 to 2.1.334 leave out for the `sdk-rs` entrypoint

Date: 2026-12-02. CLI: 2.1.330 to 2.1.334, the native Linux x64 builds.
Crate: 0.3.0 plus the upstream sync to Python SDK 0.2.189 (CLI 2.1.332).

`docs/validation/entrypoint-label.md` measured what CLI 2.1.329 does with
`CLAUDE_CODE_ENTRYPOINT=sdk-rs`. This record adds the two switches that the
next five releases introduced, and that also leave `sdk-rs` out. The label
stays `sdk-rs` (the owner's decision of 2026-11-21, in
`tasks/parity-audit-2-decisions.md`).

## `sdk-rs` in the binaries

| CLI | Occurrences of `sdk-rs` |
|---|---|
| 2.1.330 | 0 |
| 2.1.331 | 0 |
| 2.1.332 | 0 |
| 2.1.333 | 0 |
| 2.1.334 | 0 |

The CLI still does not know the label, so every switch below treats a Rust
session as an unknown client.

## Two new allow-lists

**Per-model client settings, from 2.1.331.** The settings the CLI receives
for each model apply only to these entrypoints:

```js
new Set(["cli","sdk-cli","sdk-py","sdk-ts","claude-vscode","claude-desktop","claude-desktop-3p"])
```

The set is absent from 2.1.330 and present, unchanged, in 2.1.331 to 2.1.334.

**The 400,000-token auto-compact default, from 2.1.334.** The per-model
auto-compact window becomes 400,000 tokens only for these entrypoints, and
only when the server did not send a window of its own:

```js
var bus=new Set(["cli","claude-code-github-action","claude-desktop","claude-desktop-3p","claude-vscode","sdk-cli","sdk-py","sdk-ts"]),Tus=400000;
function Eus(e){return bus.has(Xr())&&e.servedDefaultAutoCompactWindow===void 0&&...?Tus:void 0}
```

The set is absent from 2.1.330 to 2.1.333. The CLI changelog for 2.1.334
states the change: "Changed auto-compact's per-model auto setting to near
400K ..., `-p` and SDK runs too".

Python sends `sdk-py`, which both sets hold. A Rust session gets neither.

## Reproducing the counts

The binaries were installed in a scratch directory with
`CLAUDE_CLI_INSTALL_DIR=<dir>/cli-<version> bash .github/scripts/install-cli.sh <version>`
(2.1.330 to 2.1.332), or read from `~/.local/share/claude/versions/<version>`
(2.1.333 and 2.1.334). For each binary `$f`:

```sh
LC_ALL=C grep -a -o 'sdk-rs' "$f" | wc -l
LC_ALL=C grep -a -o '"cli","sdk-cli","sdk-py","sdk-ts","claude-vscode","claude-desktop","claude-desktop-3p"' "$f" | wc -l
LC_ALL=C grep -a -o '"cli","claude-code-github-action","claude-desktop","claude-desktop-3p","claude-vscode","sdk-cli","sdk-py","sdk-ts"' "$f" | wc -l
```

The counts were 0, 0, 0 for 2.1.330; 0, 1, 0 for 2.1.331 to 2.1.333; and
0, 1, 1 for 2.1.334. The context of each set:

```sh
LC_ALL=C grep -a -o '.\{200\}"cli","claude-code-github-action",[^]]*\].\{300\}' "$f"
```

## Measuring the auto-compact threshold offline

CLI 2.1.334 was run with `-p --input-format stream-json --output-format
stream-json --verbose`, an empty environment, home and configuration
directory, `ANTHROPIC_API_KEY=sk-ant-placeholder`,
`ANTHROPIC_BASE_URL=http://127.0.0.1:9` (a closed port),
`DISABLE_TELEMETRY=1` and `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`. Its
stdin received an `initialize` control request, then a `get_context_usage`
one; nothing reached the API.

```sh
{ printf '%s\n' '{"type":"control_request","request_id":"r1","request":{"subtype":"initialize"}}'
  printf '%s\n' '{"type":"control_request","request_id":"r2","request":{"subtype":"get_context_usage"}}'
  sleep 8; } |
env -i PATH="$PATH" HOME="$work/home" CLAUDE_CONFIG_DIR="$work/config" \
  ANTHROPIC_API_KEY=sk-ant-placeholder ANTHROPIC_BASE_URL=http://127.0.0.1:9 \
  DISABLE_TELEMETRY=1 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 \
  CLAUDE_CODE_ENTRYPOINT=<label> \
  timeout 30 "$f" -p --input-format stream-json --output-format stream-json --verbose |
jq -c 'select(.response.request_id=="r2") | .response.response | {autoCompactThreshold, rawMaxTokens, model}'
```

| `CLAUDE_CODE_ENTRYPOINT` | Extra variable | `autoCompactThreshold` | `rawMaxTokens` |
|---|---|---|---|
| `sdk-py` | none | 967000 | 1000000 |
| `sdk-rs` | none | 967000 | 1000000 |
| `sdk-rs` | `CLAUDE_CODE_AUTO_COMPACT_WINDOW=400000` | 367000 | 400000 |

The model was `claude-opus-5-5` in each run. The 400K default could not be
triggered offline: it also depends on per-model settings that the server
rolls out, which an offline run never receives, so `sdk-py` and `sdk-rs`
agree here. The difference shows only in a session that reaches the API. The
third row shows that the documented variable sets the window for `sdk-rs`
itself.

## Consequence

On top of the switches of `docs/validation/entrypoint-label.md`, a Rust
session on CLI 2.1.331 or newer misses the per-model client settings, and on
CLI 2.1.334 or newer the 400,000-token auto-compact default that a Python
session gets. A Rust application that wants the same window sets
`CLAUDE_CODE_AUTO_COMPACT_WINDOW` in the options' environment, or the
`autoCompactWindow` setting. The per-model client settings have no
caller-side workaround. Only the CLI can close both, by knowing `sdk-rs`.
