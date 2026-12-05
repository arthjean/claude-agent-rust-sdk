//! The behavior ledger, `parity/behaviors.toml`, and its score.
//!
//! The ledger holds two tables. `[behaviors.<id>]` has one table per
//! observable behavior of the SDKs (the rows of the three-way audit of
//! 2026-12-03 and those added since), `[features.<id>]` one per
//! TypeScript-only item. Each names the clause of the parity rule that
//! decides it (`rule`) and whether Rust does what that clause selects
//! (`status`). The rule itself is written in the file's header comment.
//!
//! A behavior table holds `area`, `class`, `behavior`, `python`,
//! `typescript`, `rust`, `rule`, `target` and `status`; a feature table
//! holds `area`, `behavior`, `typescript`, `rust`, `rule` and `status`.
//! Both take `themes` (wire themes `D01` to `D50` the row scores), `audit`
//! (audit ids the row stands for), `story` (the story that closes a gap),
//! `evidence` (the proof of an aligned row) and `reason` (why a row is out
//! of score or excluded).
//!
//! [`load`] reports every problem it finds, each naming the table; it
//! never stops at the first.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use indexmap::IndexMap;

/// The evidence of a row aligned when the audit was imported.
pub const AUDIT_EVIDENCE: &str = "audit-2026-12-03";
/// The clauses a row may name.
pub const RULES: [&str; 10] = [
    "R0",
    "R1",
    "R2",
    "R3a",
    "R3b",
    "R3c",
    "R3d",
    "R4",
    "R5",
    "R5-excluded",
];
/// The classes of a behavior: what reaches the CLI (`W`), what the
/// application sees (`A`), files on disk (`D`), the process lifecycle
/// (`L`), and API shape (`S`).
pub const CLASSES: [&str; 5] = ["W", "A", "D", "L", "S"];
/// The statuses of a row.
pub const STATUSES: [&str; 4] = ["aligned", "gap", "out", "excluded"];

const BEHAVIOR_REQUIRED: [&str; 9] = [
    "area",
    "class",
    "behavior",
    "python",
    "typescript",
    "rust",
    "rule",
    "target",
    "status",
];
const FEATURE_REQUIRED: [&str; 6] = ["area", "behavior", "typescript", "rust", "rule", "status"];
const OPTIONAL: [&str; 5] = ["themes", "audit", "story", "evidence", "reason"];

/// The two tables of the ledger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Table {
    /// `[behaviors]`: observable behaviors, scored per area.
    Behaviors,
    /// `[features]`: TypeScript-only items, scored apart.
    Features,
}

impl Table {
    /// The name of the table in the file.
    pub fn name(self) -> &'static str {
        match self {
            Self::Behaviors => "behaviors",
            Self::Features => "features",
        }
    }
}

/// Whether Rust does what the rule selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Rust does it; `evidence` names the proof.
    Aligned,
    /// Rust does not yet; `story` names the story that closes it.
    Gap,
    /// Out of score under R4.
    Out,
    /// Excluded under R5.
    Excluded,
}

impl Status {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "aligned" => Some(Self::Aligned),
            "gap" => Some(Self::Gap),
            "out" => Some(Self::Out),
            "excluded" => Some(Self::Excluded),
            _ => None,
        }
    }
}

/// One table of the ledger.
#[derive(Debug, Clone)]
pub struct Row {
    /// The table the row belongs to.
    pub table: Table,
    /// The key of the row in its table.
    pub id: String,
    /// The area the row is scored in.
    pub area: String,
    /// The clause that decides the row.
    pub rule: String,
    /// Whether Rust does what the rule selects.
    pub status: Status,
    /// The story that closes a gap.
    pub story: Option<String>,
    /// The proof of an aligned row: one test or case, or several when the
    /// proof differs by platform. Empty when the row names none.
    pub evidence: Vec<String>,
}

impl Row {
    /// The row as `behaviors.<id>` or `features.<id>`.
    pub fn key(&self) -> String {
        format!("{}.{}", self.table.name(), self.id)
    }
}

/// The rows of the ledger, behaviors then features, each in file order.
#[derive(Debug, Clone, Default)]
pub struct Ledger {
    /// Every row.
    pub rows: Vec<Row>,
}

impl Ledger {
    /// The row named `id` in either table.
    pub fn row(&self, id: &str) -> Option<&Row> {
        self.rows.iter().find(|row| row.id == id)
    }
}

type RawTable = IndexMap<String, toml::Value>;

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLedger {
    #[serde(default)]
    behaviors: IndexMap<String, RawTable>,
    #[serde(default)]
    features: IndexMap<String, RawTable>,
}

fn is_story(text: &str) -> bool {
    text.strip_prefix("US-")
        .is_some_and(|digits| digits.len() == 3 && digits.bytes().all(|byte| byte.is_ascii_digit()))
}

fn is_theme(text: &str) -> bool {
    text.strip_prefix('D')
        .filter(|digits| digits.len() == 2 && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|digits| digits.parse::<u8>().ok())
        .is_some_and(|number| (1..=50).contains(&number))
}

struct Reader<'a> {
    key: String,
    raw: &'a RawTable,
    problems: &'a mut Vec<String>,
}

impl Reader<'_> {
    fn text(&mut self, name: &str) -> Option<String> {
        match self.raw.get(name)? {
            toml::Value::String(text) => Some(text.clone()),
            _ => {
                self.problems
                    .push(format!("{}: `{name}` is not a string", self.key));
                None
            }
        }
    }

    /// A string, or a non-empty list of strings, as a list.
    fn one_or_more(&mut self, name: &str) -> Vec<String> {
        let items = match self.raw.get(name) {
            None => return Vec::new(),
            Some(toml::Value::String(text)) => Some(vec![text.clone()]),
            Some(value) => value
                .as_array()
                .filter(|items| !items.is_empty())
                .and_then(|items| {
                    items
                        .iter()
                        .map(|item| item.as_str().map(str::to_owned))
                        .collect::<Option<Vec<_>>>()
                }),
        };
        items.unwrap_or_else(|| {
            self.problems.push(format!(
                "{}: `{name}` is not a string or a non-empty list of strings",
                self.key
            ));
            Vec::new()
        })
    }

    fn list(&mut self, name: &str) -> Vec<String> {
        let Some(value) = self.raw.get(name) else {
            return Vec::new();
        };
        let items = value.as_array().map(|items| {
            items
                .iter()
                .map(|item| item.as_str().map(str::to_owned))
                .collect::<Option<Vec<_>>>()
        });
        if let Some(Some(items)) = items {
            items
        } else {
            self.problems
                .push(format!("{}: `{name}` is not a list of strings", self.key));
            Vec::new()
        }
    }
}

fn read_row(
    table: Table,
    id: &str,
    raw: &RawTable,
    problems: &mut Vec<String>,
) -> Option<(Row, Vec<String>)> {
    let key = format!("{}.{id}", table.name());
    let required: &[&str] = match table {
        Table::Behaviors => &BEHAVIOR_REQUIRED,
        Table::Features => &FEATURE_REQUIRED,
    };
    for name in raw.keys() {
        if !required.contains(&name.as_str()) && !OPTIONAL.contains(&name.as_str()) {
            problems.push(format!("{key}: unknown key `{name}`"));
        }
    }
    for name in required {
        if !raw.contains_key(*name) {
            problems.push(format!("{key}: missing key `{name}`"));
        }
    }
    let before = problems.len();
    let mut reader = Reader {
        key: key.clone(),
        raw,
        problems,
    };
    for name in required {
        reader.text(name);
    }
    let area = reader.text("area").unwrap_or_default();
    let class = reader.text("class");
    let rule = reader.text("rule").unwrap_or_default();
    let status_text = reader.text("status").unwrap_or_default();
    let story = reader.text("story");
    let evidence = reader.one_or_more("evidence");
    let reason = reader.text("reason");
    let mut linked = reader.list("themes");
    let themes = linked.clone();
    linked.extend(reader.list("audit"));
    if let Some(class) = &class
        && !CLASSES.contains(&class.as_str())
    {
        problems.push(format!("{key}: class `{class}` is not one of {CLASSES:?}"));
    }
    if raw.contains_key("rule") && !RULES.contains(&rule.as_str()) {
        problems.push(format!("{key}: rule `{rule}` is not one of {RULES:?}"));
    }
    let status = Status::parse(&status_text);
    if raw.contains_key("status") && status.is_none() {
        problems.push(format!(
            "{key}: status `{status_text}` is not one of {STATUSES:?}"
        ));
    }
    if let Some(status) = status {
        match (status, &story) {
            (Status::Gap, None) => problems.push(format!("{key}: a gap names its `story`")),
            (Status::Gap, Some(_)) | (_, None) => {}
            (_, Some(_)) => problems.push(format!(
                "{key}: only a gap names a `story`; remove it from a row that is `{status_text}`"
            )),
        }
        if status == Status::Aligned && evidence.is_empty() {
            problems.push(format!("{key}: an aligned row names its `evidence`"));
        }
        if matches!(status, Status::Out | Status::Excluded) && reason.is_none() {
            problems.push(format!(
                "{key}: a row that is `{status_text}` gives its `reason`"
            ));
        }
        if rule == "R4" && status != Status::Out {
            problems.push(format!("{key}: an R4 row is `out`, not `{status_text}`"));
        }
        if rule == "R5-excluded" && status != Status::Excluded {
            problems.push(format!(
                "{key}: an R5-excluded row is `excluded`, not `{status_text}`"
            ));
        }
    }
    if let Some(story) = &story
        && !is_story(story)
    {
        problems.push(format!("{key}: story `{story}` is not of the form US-NNN"));
    }
    if class.as_deref() == Some("S") && rule != "R4" {
        problems.push(format!("{key}: a row of class S is ruled R4, not `{rule}`"));
    }
    for theme in &themes {
        if !is_theme(theme) {
            problems.push(format!("{key}: theme `{theme}` is not one of D01 to D50"));
        }
    }
    if problems.len() > before {
        return None;
    }
    Some((
        Row {
            table,
            id: id.to_owned(),
            area,
            rule,
            status: status?,
            story,
            evidence,
        },
        linked,
    ))
}

/// Reads the ledger from its text, or every problem found in it.
pub fn parse(text: &str, file: &str) -> Result<Ledger, Vec<String>> {
    let raw: RawLedger = toml::from_str(text).map_err(|error| vec![format!("{file}: {error}")])?;
    let mut problems = Vec::new();
    let mut ledger = Ledger::default();
    let mut links = Vec::new();
    let tables = [
        (Table::Behaviors, &raw.behaviors),
        (Table::Features, &raw.features),
    ];
    let mut ids = BTreeSet::new();
    for (table, rows) in tables {
        for (id, raw_row) in rows {
            if !ids.insert(id.as_str()) {
                problems.push(format!(
                    "{file}: `{}.{id}`: the id is also a key of the other table",
                    table.name()
                ));
            }
            if let Some((row, linked)) = read_row(table, id, raw_row, &mut problems) {
                links.push((row.key(), linked));
                ledger.rows.push(row);
            }
        }
    }
    for (key, linked) in links {
        for id in linked {
            if ids.contains(id.as_str()) {
                problems.push(format!(
                    "{key}: `{id}` is listed in `themes` or `audit` and is also a table of its own"
                ));
            }
        }
    }
    let position = |row: &Row| text.find(&format!("[{}]", row.key())).unwrap_or(usize::MAX);
    ledger
        .rows
        .sort_by_key(|row| (row.table == Table::Features, position(row)));
    if problems.is_empty() {
        Ok(ledger)
    } else {
        Err(problems
            .into_iter()
            .map(|problem| {
                if problem.starts_with(file) {
                    problem
                } else {
                    format!("{file}: {problem}")
                }
            })
            .collect())
    }
}

/// Reads the ledger at `path`.
pub fn load(path: &Path) -> Result<Ledger, Vec<String>> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| vec![format!("cannot read {}: {error}", path.display())])?;
    parse(&text.replace("\r\n", "\n"), "parity/behaviors.toml")
}

/// The keys of the baseline list: every non-comment, non-blank line.
pub fn baseline(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// Aligned and gap counts of one area, or of a total.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tally {
    /// Rows that are aligned.
    pub aligned: usize,
    /// Rows that are gaps.
    pub gap: usize,
    /// Rows out of score.
    pub out: usize,
    /// Rows excluded.
    pub excluded: usize,
}

impl Tally {
    fn add(&mut self, status: Status) {
        match status {
            Status::Aligned => self.aligned += 1,
            Status::Gap => self.gap += 1,
            Status::Out => self.out += 1,
            Status::Excluded => self.excluded += 1,
        }
    }

    /// Rows that enter the score.
    pub fn scored(&self) -> usize {
        self.aligned + self.gap
    }

    /// The floor of 100 times aligned over scored, or `None` when no row
    /// is scored. 100 means no gap.
    pub fn score(&self) -> Option<usize> {
        (self.scored() > 0).then(|| self.aligned * 100 / self.scored())
    }
}

/// The score of the ledger.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Score {
    /// Each area of the behaviors, in the order it first appears.
    pub areas: Vec<(String, Tally)>,
    /// Every behavior.
    pub total: Tally,
    /// Every feature.
    pub features: Tally,
}

/// Counts the ledger.
pub fn score(ledger: &Ledger) -> Score {
    let mut score = Score::default();
    for row in &ledger.rows {
        match row.table {
            Table::Behaviors => {
                if !score.areas.iter().any(|(area, _)| *area == row.area) {
                    score.areas.push((row.area.clone(), Tally::default()));
                }
                if let Some((_, tally)) = score.areas.iter_mut().find(|(area, _)| *area == row.area)
                {
                    tally.add(row.status);
                }
                score.total.add(row.status);
            }
            Table::Features => score.features.add(row.status),
        }
    }
    score
}

fn score_line(label: &str, tally: &Tally, noun: &str) -> String {
    match tally.score() {
        Some(score) => format!(
            "{label:<12}{:>4} of {:<4} {noun:<12}{score:>4}/100",
            tally.aligned,
            tally.scored()
        ),
        None => format!("{label:<12}no scored row"),
    }
}

/// The score as `parity-score` prints it.
pub fn render(score: &Score) -> String {
    let mut text = String::from("behaviors (aligned of scored)\n");
    let tallies = score
        .areas
        .iter()
        .map(|(area, tally)| (area.as_str(), tally))
        .chain([("total", &score.total)]);
    for (label, tally) in tallies {
        let _ = writeln!(text, "  {}", score_line(label, tally, "aligned"));
    }
    let _ = writeln!(text, "  out of score: {}", score.total.out);
    let _ = writeln!(text, "  excluded: {}", score.total.excluded);
    let _ = writeln!(text, "features (TypeScript-only, implemented of in scope)");
    let _ = writeln!(
        text,
        "  {}",
        score_line("features", &score.features, "implemented")
    );
    let _ = writeln!(text, "  out of score: {}", score.features.out);
    let _ = writeln!(text, "  excluded: {}", score.features.excluded);
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEHAVIOR: &str = r#"
area = "transport"
class = "W"
behavior = "b"
python = "p"
typescript = "t"
rust = "r"
rule = "R2"
target = "x"
status = "aligned"
evidence = "audit-2026-12-03"
"#;

    fn behavior(id: &str, extra: &str, replace: &[(&str, &str)]) -> String {
        let mut body = BEHAVIOR.to_owned();
        for (from, to) in replace {
            body = body.replace(from, to);
        }
        format!("[behaviors.{id}]{body}{extra}\n")
    }

    fn problems(text: &str) -> Vec<String> {
        parse(text, "fixture.toml").err().unwrap_or_default()
    }

    fn one_problem(text: &str, needles: &[&str]) {
        let found = problems(text);
        assert!(
            found
                .iter()
                .any(|problem| needles.iter().all(|needle| problem.contains(needle))),
            "no problem holds {needles:?}: {found:?}"
        );
    }

    #[test]
    fn a_complete_table_and_an_r0_table_load_without_a_problem() {
        let text = behavior("TR1", "", &[])
            + &behavior(
                "CT26",
                "",
                &[("\"R2\"", "\"R0\""), ("audit-2026-12-03", "x.rs::t")],
            );
        let ledger = parse(&text, "fixture.toml").unwrap();
        assert_eq!(ledger.rows.len(), 2);
        assert_eq!(ledger.rows[1].rule, "R0");
    }

    #[test]
    fn an_unknown_key_is_reported_with_the_table() {
        one_problem(
            &behavior("TR1", "colour = \"red\"", &[]),
            &["behaviors.TR1", "unknown key `colour`"],
        );
    }

    #[test]
    fn a_missing_key_is_reported_with_the_table() {
        one_problem(
            &behavior("TR1", "", &[("target = \"x\"\n", "")]),
            &["behaviors.TR1", "missing key `target`"],
        );
        one_problem(
            "[features.TS-001]\narea = \"option\"\nbehavior = \"b\"\nrust = \"r\"\nrule = \"R5\"\nstatus = \"gap\"\nstory = \"US-150\"\n",
            &["features.TS-001", "missing key `typescript`"],
        );
    }

    #[test]
    fn a_value_outside_its_set_is_reported_with_the_table() {
        one_problem(
            &behavior("TR1", "", &[("\"W\"", "\"Q\"")]),
            &["behaviors.TR1", "class `Q`"],
        );
        one_problem(
            &behavior("TR1", "", &[("\"R2\"", "\"R9\"")]),
            &["behaviors.TR1", "rule `R9`"],
        );
        one_problem(
            &behavior("TR1", "", &[("\"aligned\"", "\"done\"")]),
            &["behaviors.TR1", "status `done`"],
        );
    }

    #[test]
    fn a_gap_without_a_story_is_reported() {
        one_problem(
            &behavior("TR1", "", &[("\"aligned\"", "\"gap\"")]),
            &["behaviors.TR1", "gap names its `story`"],
        );
    }

    #[test]
    fn a_story_on_a_row_that_is_not_a_gap_is_reported() {
        one_problem(
            &behavior("TR1", "story = \"US-101\"", &[]),
            &["behaviors.TR1", "only a gap names a `story`"],
        );
    }

    #[test]
    fn a_story_not_of_the_form_us_nnn_is_reported() {
        one_problem(
            &behavior(
                "TR1",
                "story = \"story-1\"",
                &[
                    ("\"aligned\"", "\"gap\""),
                    ("evidence = \"audit-2026-12-03\"\n", ""),
                ],
            ),
            &["behaviors.TR1", "story `story-1`"],
        );
    }

    #[test]
    fn evidence_may_list_one_proof_per_platform() {
        let ledger = parse(
            &behavior(
                "TR1",
                "",
                &[(
                    "evidence = \"audit-2026-12-03\"\n",
                    "evidence = [\"tests/a.rs::unix_proof @unix\", \"tests/a.rs::windows_proof @windows\"]\n",
                )],
            ),
            "fixture.toml",
        )
        .unwrap();
        assert_eq!(
            ledger.rows[0].evidence,
            [
                "tests/a.rs::unix_proof @unix",
                "tests/a.rs::windows_proof @windows"
            ]
        );
    }

    #[test]
    fn an_empty_or_mixed_evidence_list_is_reported() {
        for list in ["[]", "[\"tests/a.rs::proof\", 1]"] {
            one_problem(
                &behavior(
                    "TR1",
                    "",
                    &[(
                        "evidence = \"audit-2026-12-03\"\n",
                        &format!("evidence = {list}\n"),
                    )],
                ),
                &[
                    "behaviors.TR1",
                    "not a string or a non-empty list of strings",
                ],
            );
        }
    }

    #[test]
    fn an_aligned_row_without_evidence_is_reported() {
        one_problem(
            &behavior("TR1", "", &[("evidence = \"audit-2026-12-03\"\n", "")]),
            &["behaviors.TR1", "names its `evidence`"],
        );
    }

    #[test]
    fn an_out_or_excluded_row_without_a_reason_is_reported() {
        one_problem(
            &behavior(
                "TR1",
                "",
                &[("\"R2\"", "\"R4\""), ("\"aligned\"", "\"out\"")],
            ),
            &["behaviors.TR1", "gives its `reason`"],
        );
        one_problem(
            &behavior(
                "TR1",
                "",
                &[
                    ("\"R2\"", "\"R5-excluded\""),
                    ("\"aligned\"", "\"excluded\""),
                ],
            ),
            &["behaviors.TR1", "gives its `reason`"],
        );
    }

    #[test]
    fn an_r4_row_that_is_not_out_is_reported() {
        one_problem(
            &behavior("TR1", "", &[("\"R2\"", "\"R4\"")]),
            &["behaviors.TR1", "an R4 row is `out`"],
        );
    }

    #[test]
    fn an_r5_excluded_row_that_is_not_excluded_is_reported() {
        one_problem(
            &behavior("TR1", "", &[("\"R2\"", "\"R5-excluded\"")]),
            &["behaviors.TR1", "an R5-excluded row is `excluded`"],
        );
    }

    #[test]
    fn a_class_s_row_not_ruled_r4_is_reported() {
        one_problem(
            &behavior("TY6", "", &[("\"W\"", "\"S\"")]),
            &["behaviors.TY6", "class S is ruled R4"],
        );
    }

    #[test]
    fn a_linked_id_that_is_also_a_table_is_reported() {
        let text = behavior("TR1", "themes = [\"D05\"]", &[]) + &behavior("D05", "", &[]);
        one_problem(&text, &["behaviors.TR1", "`D05`"]);
        let text = behavior("TS3", "", &[])
            + "[features.TS-110]\narea = \"option\"\nbehavior = \"b\"\ntypescript = \"t\"\nrust = \"r\"\nrule = \"R5\"\nstatus = \"gap\"\nstory = \"US-150\"\naudit = [\"TS3\"]\n";
        one_problem(&text, &["features.TS-110", "`TS3`"]);
    }

    #[test]
    fn a_theme_outside_d01_to_d50_is_reported() {
        one_problem(
            &behavior("TR1", "themes = [\"D51\"]", &[]),
            &["behaviors.TR1", "theme `D51`"],
        );
    }

    #[test]
    fn the_repository_ledger_loads_without_a_problem() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../parity/behaviors.toml");
        let ledger = load(&path).unwrap();
        let count = |table| ledger.rows.iter().filter(|row| row.table == table).count();
        assert_eq!(count(Table::Behaviors), 484);
        assert_eq!(count(Table::Features), 138);
    }

    fn fixture(rows: &[(&str, &str, &str)]) -> Ledger {
        let mut text = String::new();
        for (index, (area, rule, status)) in rows.iter().enumerate() {
            let extra = match *status {
                "gap" => "story = \"US-100\"",
                "out" | "excluded" => "reason = \"r\"",
                _ => "",
            };
            let evidence = if *status == "aligned" {
                "evidence = \"audit-2026-12-03\"\n"
            } else {
                ""
            };
            let body = BEHAVIOR
                .replace("\"transport\"", &format!("\"{area}\""))
                .replace("\"R2\"", &format!("\"{rule}\""))
                .replace("\"aligned\"", &format!("\"{status}\""))
                .replace("evidence = \"audit-2026-12-03\"\n", evidence);
            let _ = writeln!(text, "[behaviors.X{index}]{body}{extra}");
        }
        parse(&text, "fixture.toml").unwrap()
    }

    #[test]
    fn the_score_is_the_floor_of_aligned_over_aligned_and_gap() {
        let mut rows = vec![("a", "R2", "aligned"); 199];
        rows.push(("a", "R2", "gap"));
        assert_eq!(score(&fixture(&rows)).total.score(), Some(99));
        let rows = [
            ("a", "R2", "aligned"),
            ("a", "R2", "aligned"),
            ("a", "R2", "aligned"),
            ("a", "R2", "gap"),
            ("b", "R2", "aligned"),
            ("b", "R4", "out"),
            ("b", "R5-excluded", "excluded"),
        ];
        let score = score(&fixture(&rows));
        assert_eq!(score.areas[0].1.score(), Some(75));
        assert_eq!(score.areas[1].1.score(), Some(100));
        assert_eq!(score.total.score(), Some(80));
        let text = render(&score);
        assert!(
            text.contains("a              3 of 4    aligned       75/100"),
            "{text}"
        );
        assert!(
            text.contains("b              1 of 1    aligned      100/100"),
            "{text}"
        );
        assert!(
            text.contains("total          4 of 5    aligned       80/100"),
            "{text}"
        );
        assert!(
            text.contains("out of score: 1\n  excluded: 1\nfeatures"),
            "{text}"
        );
    }

    #[test]
    fn an_area_without_a_scored_row_says_so() {
        let score = score(&fixture(&[("c", "R4", "out")]));
        assert!(render(&score).contains("c           no scored row"));
    }
}
