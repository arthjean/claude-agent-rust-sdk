# The system prompt over the initialize request, CLI 2.0.0 to 2.1.335

Date: 2026-12-06. CLI builds: the released `@anthropic-ai/claude-code`
packages of the npm registry (their `cli.js`), and, for 2.1.335, the native
Linux x64 build installed with
`CLAUDE_CLI_INSTALL_DIR=<scratch dir> bash .github/scripts/install-cli.sh 2.1.335`.
No request reached the API.

This record finds the first Claude Code version that reads `systemPrompt`
and `appendSystemPrompt` from the initialize request in the form the
TypeScript SDK 0.3.335 sends them, and the crate now sends them for a CLI it
starts (US-117 of `tasks/prd-three-way-parity.md`): `systemPrompt` as a list
of strings (`[""]` when unset), `appendSystemPrompt` as a string.

## Static search

For each version, the package was fetched with
`npm pack @anthropic-ai/claude-code@<version>` and its `cli.js` searched
for the initialize request's schema (for the releases whose package ships no
`cli.js`, 2.1.114 and later among those probed, the `strings` of the native
binary installed by `install-cli.sh`):

```text
grep -oaE 'systemPrompt:[A-Za-z0-9_$.]+\([A-Za-z0-9_$.]*\(?\)?\)?\.optional\(\),appendSystemPrompt:[A-Za-z0-9_$.]+\(\)\.optional\(\)'
```

A bisection over the 360 releases from 2.0.0 to 2.1.335 found three
periods:

| Versions | Initialize schema | Example |
|---|---|---|
| 2.0.0 to 2.1.62 | no `systemPrompt` or `appendSystemPrompt` | 2.0.0: the initialize handler reads `hooks` and `sdkMcpServers` only |
| 2.1.63 to 2.1.109 | `systemPrompt` a string, `appendSystemPrompt` a string | 2.1.109: `systemPrompt:y.string().optional(),appendSystemPrompt:y.string().optional()` |
| 2.1.110 to 2.1.335 | `systemPrompt` a list of strings, `appendSystemPrompt` a string | 2.1.110: `systemPrompt:y.array(y.string()).optional()`; 2.1.335: `systemPrompt:I(o()).optional()` |

Versions probed: 2.0.0, 2.1.21, 2.1.47, 2.1.59, 2.1.61, 2.1.62, 2.1.63,
2.1.67, 2.1.73, 2.1.100, 2.1.108, 2.1.109, 2.1.110, 2.1.111, 2.1.114,
2.1.129, 2.1.182, 2.1.209, 2.1.220, 2.1.223, 2.1.224, 2.1.226, 2.1.233,
2.1.335.

## Run against a local stand-in for the API

To confirm the boundary from behavior rather than the schema alone, 2.1.109,
2.1.110 and 2.1.335 were run with a placeholder key,
`ANTHROPIC_BASE_URL=http://127.0.0.1:18765`, empty home and configuration
directories, and an empty working directory. A local Python HTTP server on
that port recorded the `system` field of each `POST /v1/messages` and
answered 500, so the request never left the machine. The CLI was started
with `--output-format stream-json --input-format stream-json --verbose
--max-turns 1` (2.1.109 and 2.1.110 as `node package/cli.js`), and its
stdin received:

```text
{"type":"control_request","request_id":"i1","request":{"subtype":"initialize","hooks":null,"systemPrompt":["MARKER-SYSTEM-PROMPT"],"appendSystemPrompt":"MARKER-APPEND"}}
{"type":"user","message":{"role":"user","content":"hi"},"parent_tool_use_id":null,"session_id":"default"}
```

| Version | Initialize answer | `system` of the recorded requests |
|---|---|---|
| 2.1.109 | success | holds `MARKER-APPEND`, not `MARKER-SYSTEM-PROMPT` |
| 2.1.110 | success | holds both markers |
| 2.1.335 | success | holds both markers |

2.1.109 answers the request but drops the list-form prompt, so a session
would run with the default system prompt; 2.1.110 applies both.

## Verdict

Claude Code 2.1.110 is the first version that reads `systemPrompt` and
`appendSystemPrompt` from the initialize request as the crate sends them.
It is newer than `MINIMUM_CLI_VERSION` (2.0.0), so a session that sends a
system prompt or an append text logs one warning when the init message
reports an older `claude_code_version`, naming both versions, as the
`verbatim_prompts` warning does (`src/transport/subprocess.rs`). An unset
prompt counts: the session sends `[""]`, the empty prompt Python asks for
with `--system-prompt ""`, and an older CLI that skips it runs with its own
default prompt instead.

The ignored test
`crates/claude-agent-rust-sdk/tests/offline_cli.rs::the_pinned_cli_reads_a_system_prompt_too_long_for_the_command_line`
starts 2.1.335 with a 200,000-character system prompt in the initialize
request and reads the initialize answer and the init message.
