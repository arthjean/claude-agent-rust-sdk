# Three-way parity audit: Python, TypeScript and Rust (2026-12-03)

> Date: 2026-12-03. Crate `claude-agent-rust-sdk` 0.3.1 (commit `868332f`), Python SDK `main` `42ade7e` (code identical to the submodule pin `v0.2.189` except `_cli_version.py`), TypeScript SDK `@anthropic-ai/claude-agent-sdk` 0.3.332 to 0.3.335, CLI 2.1.335.
> This record is what the evidence `audit-2026-12-03` of `parity/behaviors.toml` resolves to. The audit's working files stay outside the repository, under `~/.cache/claude-sdk-rust-audit/`; the ledger imported from them (US-092 of `tasks/prd-three-way-parity.md`) is now the source of truth and is edited by hand.

## Sources and their row counts

| Source | Rows | What it gives |
|---|---|---|
| `ts/transport/rows.md` | 113 | id, behavior, class, the Python (P), TypeScript (T) and Rust (R) cells, the verdict |
| `ts/control/rows.md` | 103 | same |
| `ts/mcp/rows.md` | 83 | same |
| `ts/types/rows.md` | 56 | same |
| `ts/sessions/rows.md` | 158 | same |
| `prd/actions-a.tsv` | 194 | rule, target and status of the transport, control and types rows whose verdict is not `=` |
| `prd/actions-b.tsv` | 186 | the same for the mcp and sessions rows, and 38 of the 50 wire themes |
| `prd/ts-surface.tsv` | 249 | the TypeScript 0.3.335 public surface, with a verdict and a story group per item |
| `ts/wire/tables.md` | 50 themes | the wire themes D01 to D50 of the differential run against TypeScript, with their class and values |

The five `rows.md` files hold 513 rows: verdicts `=` 150, `P` 163 (Rust matches Python), `T` 51 (Rust matches TypeScript), `X` 68 (Rust alone), `X3` 26 (all three differ), `TS-only` 50, and 5 class `S` rows with no verdict. Classes: `A` 235, `W` 168, `D` 45, `L` 41, `S` 24.

## Mapping into `parity/behaviors.toml`

**Behaviors (482 tables).**

- One table per `rows.md` row whose verdict is not `TS-only`: 463.
- One per `TS-only` row the rule decides as a behavior: TS16, SE203, SE204, SE205, SE206, SE209 and SE210 under R1 or R3, CT87 and MC72 under R3(d), CT90 under R4: 10.
- One per wire theme no row scores, in area `wire`: D05, D25, D27, D42, D50: 5.
- One per row added by the PRD: SE211 to SE214: 4.

The three values come from the P, T and R cells (from the first row of the theme in `tables.md` for a theme table), `n/a` where the source says nothing. A class `S` row is `R4`/`out`; a row whose verdict is `=` is `R2`/`aligned`; any other row takes the first clause its TSV rule cell names (`R3(b)` written `R3b`, `R5 in` written `R5`, `R5 out` and `R5 excluded` written `R5-excluded`) and maps its TSV status (`aligned` to `aligned`, `change` to `gap`, `excluded` to `excluded`, `out of score` to `out`); an `R4` row is `out` and an `R5-excluded` row `excluded` whatever the TSV says.

The PRD decides these rows against the TSV:

- R0 rows aligned on a recorded guard: SE121 (a), SE159 (b), CT45 and TY47 (c), CT26, CT30, CT76, CT77 (e), TR47 (f), each with its Rust test or case as evidence. CT78 (e) was a gap at import, closed by US-093. CT10 is `R0`, a gap closed by US-118.
- TR23: `R3c`, gap (US-103); the TSV said `aligned`. TR65: `R3b`, aligned on the nesting-limit test. TR45: `R4`, out. CT87, MC72: `R3d`, aligned. CT90: `R4`, out. SE83: `R3b`, gap (US-141). SE203: `R3b`, gap (US-137). TR32: target `sdk-cli` (Technical Decision 5), not the TSV's `sdk-py`.

A gap's story is the story of the PRD whose "Rows closed" or "Rows and rule" line holds its id; where two stories name a row, the one whose criteria close it in `parity/behaviors.toml` wins (TR75 and TY27 US-107, TR85 to TR89 US-112, TR48 US-114, MC14 US-129, MC67 and MC68 US-168, SE105 US-146, SE160 US-148, SE214 US-141).

**Theme links.** A theme some row scores has no table; it is listed in that row's `themes`: D01 TR35, D02 TR32, D03 TR33, D04 TR39, D06 TR34, D07 TR40, D08 and D09 CT24, D10 TR2, D11 TR10, D12 and D13 TR3, D14 CT7, D15 CT2, D16 CT3, D17 CT5, D18 CT69, D19 TR6, D20 TR24, D21 CT44, D22 TY44, D23 TY48, D24 CT45, D26 TY43, D28 CT50, D29 CT47, D30 CT23, D45 TR72, D46 CT97, D47 TY10, D48 TR27, D49 TR21, D43 on the feature CT86; and the twelve themes only `tables.md` holds: D31 MC70, D32 MC38, D33 MC3, D34 MC2, D35 MC4, D36 MC53, D37 MC26, MC44 and MC52, D38 MC46, D39 MC30, MC31 and MC32, D40 MC23 and MC28, D41 MC61, D44 TY33. Where a theme's TSV status differs from its row's (D12, D13 against TR3; D26 against TY43), the row decides.

**Features (138 tables).**

- One per `ts-surface.tsv` item whose verdict is `in-scope` (42, `R5`/`gap`, story of its group), `in-scope-done` (2, `R5`/`aligned`), `in-scope-raw` (24) or `R4` (12, both `R4`/`out`), or `excluded:<reason>` (35, `R5-excluded`/`excluded`): 115. The 133 `shared` items and the `inventoried` entry point are not imported.
- One per `TS-only` row decided by R5 that no item describes: TS1, TS11, CT85, CT86, MC10, MC41, MC71, TY46, SE201, SE202 (`R5`/`gap`), and by R5-excluded: TS5, TS13, TS15, TS19, TS20, CT88, CT89, MC11, MC12, TY37, TY49, SE208: 22.
- `SE203-derived-values`: the values `tool_result_meta` and `names_plan_file` TypeScript derives from an entry's content, `R5-excluded`.

**Feature aliases** (a `TS-only` row an item describes is listed in that item's `audit`, and the item's status decides): TS2 on TS-116, TS3 on TS-110, TS4 on TS-111, TS6 on TS-050, TS7 on TS-096, TS8 on TS-094, TS9 on TS-049, TS10 and SE207 on TS-073, TS12 on TS-098, TS14 on TS-107, TS17 on TS-229 and TS-230, TS18 on TS-065, TS21 on TS-047, MC73 on TS-142, SE200 on TS-021 and TS-022, CT83 on TS-119, TS-122, TS-123, TS-125 to TS-128, TS-132 to TS-136, TS-138, TS-142, TS-145, and CT84 on TS-069, TS-070, TS-071, TS-227, TS-228.

## Baseline counts

As imported:

- `[behaviors]`: 294 aligned, 143 gap, 45 out.
- `[features]`: 2 aligned, 52 gap, 36 out, 48 excluded.
- `parity/behaviors-baseline.txt`: 285 keys (283 behaviors, 2 features), the tables aligned with `evidence = "audit-2026-12-03"`; the nine R0 rows, TR65 and SE212 name a test or a case instead.
- Rows of the five areas of class W, A, D or L with verdict `=`, `P`, `T`, `X` or `X3`: 289 of their 421 aligned or gap rows are aligned (the audit's 280, plus the nine R0 rows and TR65, with TR45 out of score and TR23 reopened).

After the import, US-096 gave the themes D16 and D17 tables of their own, `R4` and `out` as `actions-b.tsv` decides them, and removed them from the `themes` of CT3 and CT5: the `typescript-differs` entries of these themes must name a row whose rule keeps the shared value or scores nothing, which an `R2` row is not. The ledger then holds 484 behavior tables, 47 of them out; no score moves.

After US-093 closed CT78, `cargo xtask parity-score` printed transport 56 of 89 (62/100), control 65 of 89 (73/100), mcp 46 of 65 (70/100), types 30 of 46 (65/100), sessions 96 of 145 (66/100), wire 2 of 3 (66/100), behaviors 295 of 437 (67/100), and features 2 of 54 (3/100).

The TypeScript store conformance suite (`claude-agent-sdk-typescript/examples/session-stores/shared/conformance.ts`) has no row: its checks the Rust suite lacks are test coverage (US-149), and on a key never written the Python and TypeScript suites state no common contract.
