// Regenerates stderr-redaction.json: each input below with the output the
// TypeScript SDK's own redaction (`Fu` in sdk.mjs, applied to the stderr
// tail of a failed CLI) gives for it, and the rules it applies, in order.
//
// Run it from the repository root with Node, after `cargo xtask
// parity-fetch` installed the pinned package (or give the path of another
// copy of its sdk.mjs as the first argument). Offline:
//
//     node crates/claude-agent-rust-sdk/tests/fixtures/stderr-redaction.mjs
//     node crates/claude-agent-rust-sdk/tests/fixtures/stderr-redaction.mjs --check
//
// `--check` exits with 1 when the file differs from what the package gives,
// and writes nothing. The function is lifted from the bundle as written
// (the rules from `VQe` to the helper `sL`), never retyped.
//
// The tokens are fake and built from parts, and in the JSON the characters
// `-`, `_`, `.`, `/` and `A` of each input are written as `\u` escapes, so no
// secret scanner reads either file as holding a credential.

import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const check = args.includes("--check");
const sdk =
  args.find((arg) => arg !== "--check") ??
  join(here, "../../../../target/parity-typescript/node_modules/@anthropic-ai/claude-agent-sdk/sdk.mjs");
const fixture = join(here, "stderr-redaction.json");

const bundle = readFileSync(sdk, "utf8");
const version = JSON.parse(readFileSync(join(dirname(sdk), "package.json"), "utf8")).version;
const start = bundle.indexOf("var VQe=");
const helper = bundle.indexOf("function sL(");
const fu = "function Fu(e){return[...XQe,...QQe].reduce((t,[n,r])=>t.replace(n,r),String(e))}";
if (start < 0 || helper < 0 || !bundle.includes(fu)) {
  console.error(`${sdk}: the redaction rules are not where TypeScript 0.3.335 has them`);
  process.exit(2);
}
const end = bundle.indexOf("`}", helper) + 2;
const [redact, rules] = new Function(`${bundle.slice(start, end)};return [Fu,[...XQe,...QQe]];`)();

const digits = "a1b2c3d4e5f6g7h8i9j0";
const mixed = (n) => digits.repeat(Math.ceil(n / digits.length)).slice(0, n);
const letters = (n) => "abcdefghijklmnopqrstuvwxyz".repeat(Math.ceil(n / 26)).slice(0, n);
const upper = (n) => "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567".repeat(2).slice(0, n);
const basic = "dXNlcjpwYXNzd29yZA==";
const bearer = "Bear" + "er";
const anthropic = "sk" + "-ant-";
const slack = "hooks" + ".slack.com";
const jwt = `ey${"J"}${mixed(20)}.ey${"J"}${mixed(20)}.${mixed(30)}`;

const cases = [
  ["bearer token", `Authorization: ${bearer} ${mixed(20)}`],
  ["bearer, lower case", `authorization: bearer ${mixed(20)}`],
  ["bearer with percent escapes", `${bearer} abc%2Fdef%3D${mixed(6)} end`],
  ["bearer of 8 characters", `${bearer} ${mixed(8)}`],
  ["bearer one character too short", `${bearer} ${mixed(7)}`],
  ["bearer after a letter", `x${bearer} ${mixed(20)}`],
  ["bearer and a no-break space", `${bearer} ${mixed(20)}`],
  ["bearer and a byte order mark", `${bearer}﻿${mixed(20)}`],
  ["bearer and a next line (not JavaScript whitespace)", `${bearer}\u0085${mixed(20)}`],
  ["basic credential", `Authorization: Basic ${basic}`],
  ["basic after a colon and a no-break space", `Authorization: Basic ${basic}`],
  ["basic, upper case", `auth: BASIC ${basic}`],
  ["basic without a colon", `Basic ${basic}`],
  ["basic one character too short", "Authorization: Basic dXNlcjo"],
  ["basic with a long s (no ASCII case fold)", `Authorization: Baſic ${basic}`],
  ["anthropic key", `key ${anthropic}api03-${mixed(40)}AA`],
  ["anthropic key after a letter", `x${anthropic}${mixed(20)}`],
  ["anthropic key after a letter, no digit", `x${anthropic}${letters(20)}`],
  ["anthropic key one character too short", `${anthropic}${mixed(7)}`],
  ["openai project key", `sk-${"proj"}-${mixed(30)}`],
  ["openai service key after an underscore", `_sk-${"svcacct"}-${mixed(24)}`],
  ["openai admin key after a letter, no digit", `xsk-${"admin"}-${letters(24)}`],
  ["other sk key", `sk-${mixed(24)}`],
  ["other sk key one character too short", `sk-${mixed(19)}`],
  ["aws access key", `id ${"AK"}IA${upper(16)}`],
  ["aws session key after an equals sign", `key=${"AS"}IA${upper(16)}`],
  ["aws A3T key", `${"A3"}TX${upper(16)}`],
  ["aws key after a letter", `x${"AK"}IA${upper(16)}`],
  ["aws key followed by a letter", `${"AK"}IA${upper(16)}a`],
  ["github token", `${"gh"}p_${mixed(36)}`],
  ["github token after a letter", `x${"gh"}u_${mixed(24)}`],
  ["github token after a letter, no digit", `x${"gh"}s_${letters(24)}`],
  ["github token one character too short", `${"gh"}o_${mixed(19)}`],
  ["github fine-grained token", `${"github"}_pat_${mixed(82)}`],
  ["square token", `${"sq0"}atp-${mixed(22)}`],
  ["square token one character too short", `${"sq0"}csp-${mixed(21)}`],
  ["facebook token", `token ${"EA"}AA${mixed(56)}`],
  ["facebook token after a slash", `/${"EA"}AA${mixed(56)}`],
  ["gitlab token", `${"gl"}pat-${mixed(20)}`],
  ["gitlab token with its suffix", `${"gl"}pat-${mixed(20)}.abcdefghi`],
  ["gitlab token after a letter, no digit", `x${"gl"}pat-${letters(20)}`],
  ["slack bot token", `${"xo"}xb-${mixed(30)}`],
  ["slack bot token, upper case", `${"XO"}XB-${mixed(30)}`],
  ["slack bot token, no digit", `${"xo"}xb-${letters(20)}`],
  ["slack user token after a letter, digit first", `a${"xo"}xp-1${letters(15)}`],
  ["slack app token", `${"xa"}pp-1-${mixed(20)}`],
  ["slack refresh and user token", `${"xo"}xe.xoxp-1-${mixed(20)}`],
  ["slack client token", `${"xo"}xc-${letters(12)}`],
  ["slack cookie token after a letter", `a${"xo"}xd-${letters(20)}1`],
  ["slack webhook", `https://${slack}/services/T00000000/B00000000/${mixed(24)}`],
  ["slack webhook, upper case", `${slack.toUpperCase()}/Workflows/abc`],
  ["slack webhook with a kelvin sign (no ASCII case fold)", `hooKs.slack.com/services/${mixed(10)}`],
  ["slack webhook with a long s (no ASCII case fold)", `hooks.ſlack.com/services/${mixed(10)}`],
  ["jwt", `jwt ${jwt}`],
  ["jwt with a dashed prefix", `token=x-${jwt}`],
  ["jwt after a letter", `a${jwt}`],
  ["jwt with a short segment", `ey${"J"}${mixed(5)}.ey${"J"}${mixed(20)}.${mixed(30)}`],
  ["google api key", `key ${"AI"}za${mixed(35)}`],
  ["google api key one character too short", `key ${"AI"}za${mixed(34)} end`],
  ["google api key after a letter", `x${"AI"}za${mixed(35)}`],
  ["google oauth secret", `${"GOC"}SPX-${mixed(28)}`],
  ["stripe live key", `${"sk"}_live_${mixed(24)}`],
  ["stripe restricted test key", `${"rk"}_test_${mixed(30)}`],
  ["stripe key, no digit", `${"sk"}_prod_${letters(24)}`],
  ["plain error", "error: unknown option '--await-initialize'"],
  ["key after an emoji", `\u{1f600}${"AK"}IA${upper(16)}`],
  [
    "several secrets on several lines",
    `line one ${bearer} ${mixed(20)}\nline two ${anthropic}api03-${mixed(40)}\n` +
      `line three https://${slack}/triggers/${mixed(12)} and ${jwt}\r\nend`,
  ],
];

const escape = (text) =>
  JSON.stringify(text).replace(/[-_./A]/g, (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, "0")}`);
const lines = [
  "{",
  `  "typescript_sdk": ${JSON.stringify(version)},`,
  '  "rules": [',
  rules
    .map(([pattern, replacement]) =>
      `    { "source": ${JSON.stringify(pattern.source)}, "flags": ${JSON.stringify(pattern.flags)}, "replacement": ${JSON.stringify(replacement)} }`,
    )
    .join(",\n"),
  "  ],",
  '  "cases": [',
  cases
    .map(
      ([name, input]) =>
        `    { "name": ${JSON.stringify(name)}, "input": ${escape(input)}, "output": ${escape(redact(input))} }`,
    )
    .join(",\n"),
  "  ]",
  "}",
  "",
];
const text = lines.join("\n");
if (check) {
  if (readFileSync(fixture, "utf8") !== text) {
    console.error(`${fixture} differs from what ${sdk} gives`);
    process.exit(1);
  }
} else {
  writeFileSync(fixture, text);
}
