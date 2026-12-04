# What CLI 2.1.335 does with `sdk-py`, `sdk-cli`, `sdk-rs` and no label

Date: 2026-12-04. CLI: 2.1.335, the native Linux x64 build
(`~/.local/share/claude/versions/2.1.335`, SHA-256
`bddfd8542422b9ffa26d9d21e5cad439fa825a211ec471cbe36b79ba51fbd848`,
`--version` prints `2.1.335 (Claude Code)`). Crate: 0.3.1 plus EP-021 (commit
`014375a`).

`docs/validation/entrypoint-label.md` (CLI 2.1.329) and
`docs/validation/entrypoint-switches-2.1.334.md` (CLI 2.1.330 to 2.1.334)
measured what the CLI does with `CLAUDE_CODE_ENTRYPOINT`. This record repeats
the measure on CLI 2.1.335, the CLI the pinned TypeScript SDK 0.3.335 bundles,
before the crate's default label moves from `sdk-rs` to `sdk-cli` (US-101 of
`tasks/prd-three-way-parity.md`). Nothing here called the API.

## Offline method

Every run used the CLI with `-p --input-format stream-json --output-format
stream-json --verbose`, under `env -i` with only `PATH`, and:

- `ANTHROPIC_API_KEY=sk-ant-placeholder`, a placeholder key;
- `ANTHROPIC_BASE_URL=http://127.0.0.1:9`, a closed local port, so the first
  model request fails without leaving the machine;
- `HOME` and `CLAUDE_CONFIG_DIR` set to fresh, empty directories;
- `DISABLE_TELEMETRY=1` and `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`, so
  no telemetry or other background request is sent.

Stdin received an `initialize` control request, then a `get_context_usage`
one, then a user message (which makes the CLI write its `init` message before
its request fails on the closed port). `<label>` is `sdk-py`, `sdk-cli` or
`sdk-rs`; the fourth run left the variable out.

```sh
f=~/.local/share/claude/versions/2.1.335
work=$(mktemp -d); mkdir -p "$work/home" "$work/config"
{ printf '%s\n' '{"type":"control_request","request_id":"r1","request":{"subtype":"initialize"}}'
  sleep 2; printf '%s\n' '{"type":"control_request","request_id":"r2","request":{"subtype":"get_context_usage"}}'
  sleep 2; printf '%s\n' '{"type":"user","message":{"role":"user","content":"hi"},"parent_tool_use_id":null,"session_id":"default"}'
  sleep 8; } |
env -i PATH="$PATH" HOME="$work/home" CLAUDE_CONFIG_DIR="$work/config" \
  ANTHROPIC_API_KEY=sk-ant-placeholder ANTHROPIC_BASE_URL=http://127.0.0.1:9 \
  DISABLE_TELEMETRY=1 CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 \
  CLAUDE_CODE_ENTRYPOINT=<label> \
  timeout 40 "$f" -p --input-format stream-json --output-format stream-json --verbose > out.jsonl
jq -c 'select(.type=="system" and .subtype=="init") | .agents' out.jsonl
jq -c 'select(.response.request_id=="r2") | .response.response | {autoCompactThreshold, rawMaxTokens, model}' out.jsonl
```

## Reading the binary

Each string was counted with
`LC_ALL=C grep -a -o -F '<string>' "$f" | wc -l`:

| String | Occurrences | Holds `sdk-cli` |
|---|---|---|
| `sdk-rs` | 0 | (the label itself) |
| `s.set("CLAUDE_CODE_ENTRYPOINT",e?"sdk-cli":"cli")` (the label the CLI gives itself when none is set; `e` is a non-interactive run) | 1 | yes |
| `e==="sdk-ts"\|\|e==="sdk-py"\|\|e==="sdk-cli"` (the SDK-session test) | 2 | yes |
| `case"sdk-cli":case"sdk-ts":case"sdk-py":return"claude_code_sdk"` (the client platform of API requests) | 1 | yes |
| `"cli","sdk-cli","sdk-py","sdk-ts","claude-vscode","claude-desktop","claude-desktop-3p"` (per-model client settings) | 1 | yes |
| `"cli","claude-code-github-action","claude-desktop","claude-desktop-3p","claude-vscode","sdk-cli","sdk-py","sdk-ts"` (the 400,000-token auto-compact default) | 1 | yes |
| `e.entrypoint==="sdk-ts"\|\|e.entrypoint==="sdk-py"` (request attributes) | 1 | no |
| `case"sdk-ts":case"sdk-py":return"sdk_option"` (where the model choice came from: `sdk_option` against `cli_flag`) | 1 | no |
| `n==="sdk-ts"\|\|n==="sdk-py"?"sdk"` (the publish context: `sdk` against `print`) | 1 | no |

The CLI still does not know `sdk-rs`: every switch treats it as an unknown
client. `sdk-cli` is in each of the four allow-lists the SDK labels share.

## The `agents` of the `init` message

| `CLAUDE_CODE_ENTRYPOINT` | `agents` |
|---|---|
| `sdk-py` | `claude`, `Explore`, `general-purpose`, `Plan`, `statusline-setup` |
| `sdk-cli` | `claude`, `Explore`, `general-purpose`, `Plan`, `statusline-setup` |
| `sdk-rs` | `claude`, `claude-code-guide`, `Explore`, `general-purpose`, `Plan`, `statusline-setup` |
| unset | `claude`, `Explore`, `general-purpose`, `Plan`, `statusline-setup` |

`sdk-cli` and no label list the agents `sdk-py` lists; `sdk-rs` adds
`claude-code-guide`, the agent the interactive CLI offers.

## The `get_context_usage` answer

| `CLAUDE_CODE_ENTRYPOINT` | `autoCompactThreshold` | `rawMaxTokens` |
|---|---|---|
| `sdk-py` | 967000 | 1000000 |
| `sdk-cli` | 967000 | 1000000 |
| `sdk-rs` | 967000 | 1000000 |
| unset | 967000 | 1000000 |

The model was `claude-opus-5-5` in each run. As on 2.1.334, the
400,000-token default cannot be triggered offline: it also needs the
per-model settings the server sends, which an offline run never receives. The
four labels therefore agree here; in a session that reaches the API, the
default applies to `sdk-py` and `sdk-cli` (both in its allow-list) and not to
`sdk-rs`. A caller who sets `CLAUDE_CODE_AUTO_COMPACT_WINDOW` sets the window
whatever the label (`docs/validation/entrypoint-switches-2.1.334.md`).

## What `sdk-cli` still misses next to `sdk-py`

- The request attributes chosen for `sdk-ts` and `sdk-py` only
  (`e.entrypoint==="sdk-ts"||e.entrypoint==="sdk-py"`).
- The source of the model choice: `sdk_option` for `sdk-ts` and `sdk-py`,
  the CLI's own value otherwise.
- The publish context: `sdk` for `sdk-ts` and `sdk-py`, `print` otherwise.
- Telemetry, which counts the session as `sdk-cli`, the label of a CLI run
  under an SDK that sets none, and not as another SDK's.

## Consequence

On CLI 2.1.335, `sdk-cli` gives a Rust session the agents, the client
platform, the SDK-session behavior, the per-model client settings and the
auto-compact default a Python session gets. `sdk-rs` gets none of them. The
prerequisite of US-101 holds: the agents of `sdk-cli` match those of `sdk-py`,
and `sdk-cli` is in all four switches that hold it on 2.1.335.
