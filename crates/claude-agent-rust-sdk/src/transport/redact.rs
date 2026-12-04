//! Redaction of the CLI's error output before a process error quotes it,
//! ported from the TypeScript SDK (`Fu` and `formatStderrTail` in
//! `sdk.mjs` of `@anthropic-ai/claude-agent-sdk` 0.3.335).
//!
//! [`RULES`] holds the TypeScript rules as their JavaScript source, in the
//! order `Fu` applies them: bearer and basic credentials, `sk-ant-`,
//! `sk-proj-` and other `sk-` keys, AWS access keys, GitHub, Square,
//! Facebook, GitLab and Slack tokens, Slack webhook URLs, JWTs, Google API
//! keys and OAuth secrets, and Stripe keys. Each rule is compiled with
//! `fancy-regex`, which has the lookarounds and lazy quantifiers the rules
//! use, after three translations that keep JavaScript's meaning (the rules
//! carry no `u` flag):
//!
//! - `\s` becomes JavaScript's whitespace set, which holds U+FEFF and leaves
//!   out U+0085, where the Unicode `\s` of Rust does the opposite;
//! - `\d`, `\w` and `\b` take their ASCII forms;
//! - the `i` flag folds ASCII letters only, each letter written as a class
//!   of its two cases, so the Kelvin sign never matches `k` nor the long s
//!   `s`, as in JavaScript.
//!
//! The work of a match is bounded by the backtrack limit of the engine, not
//! by a clock. A rule that passes it fails the whole redaction: the caller
//! then leaves the text out (fail closed), so a redaction that cannot
//! finish never lets unredacted text through.
//!
//! `tests/fixtures/stderr-redaction.json` holds the output the TypeScript
//! function gives for each of its inputs; its script records it again from
//! the npm package.

use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use fancy_regex::{Regex, RegexBuilder};

/// Characters of the error output a process error quotes, counted in UTF-16
/// units as JavaScript counts them (`iL` in `sdk.mjs`).
pub(crate) const STDERR_TAIL_UNITS: usize = 2048;

/// The backtrack limit of the rules, the default of `fancy-regex`.
const DEFAULT_BACKTRACK_LIMIT: usize = 1_000_000;

/// JavaScript's `\s` without the `u` flag, as the members of a class.
const JS_WHITESPACE: &str = "\\t\\n\\x{0B}\\x{0C}\\r\\x{20}\\x{A0}\\x{1680}\\x{2000}-\\x{200A}\
                             \\x{2028}\\x{2029}\\x{202F}\\x{205F}\\x{3000}\\x{FEFF}";

/// JavaScript's ASCII `\w`, as the members of a class.
const JS_WORD: &str = "A-Za-z0-9_";

/// JavaScript's `\b`: a position between a word character and anything
/// else, where only ASCII letters, digits and `_` are word characters.
const JS_WORD_BOUNDARY: &str =
    "(?:(?<![A-Za-z0-9_])(?=[A-Za-z0-9_])|(?<=[A-Za-z0-9_])(?![A-Za-z0-9_]))";

/// One rule as `sdk.mjs` builds it: the JavaScript source of its pattern,
/// its flags, and its replacement.
struct JsRule {
    source: &'static str,
    flags: &'static str,
    replacement: &'static str,
}

/// The rules of `Fu`, `[...XQe, ...QQe]`, as the TypeScript SDK 0.3.335
/// builds them (each `source` is the `RegExp.prototype.source` of its
/// pattern).
const RULES: [JsRule; 18] = [
    JsRule {
        source: r"\bBearer\s+(?=[A-Za-z0-9._~+/=-](?:[A-Za-z0-9._~+/=-]|%[0-9A-Fa-f]{2}){7})[A-Za-z0-9._~+/=-](?:[A-Za-z0-9._~+/=-]+|%[0-9A-Fa-f]{2})*",
        flags: "gi",
        replacement: "Bearer <token>",
    },
    JsRule {
        source: r"(:\s*)Basic\s+[A-Za-z0-9+/=]{8,}",
        flags: "gi",
        replacement: "$1Basic <token>",
    },
    JsRule {
        source: r"(?:\bsk-ant-[A-Za-z0-9_-]{8,}|sk-ant-(?=[A-Za-z0-9_-]{0,64}?(?=[A-Za-z0-9]{8})(?=[A-Za-z0-9]{0,64}[0-9])(?=[A-Za-z0-9]{0,64}[A-Za-z]))[A-Za-z0-9_-]{8,})",
        flags: "g",
        replacement: "<token>",
    },
    JsRule {
        source: r"(?:\bsk-(?:proj|svcacct|admin)-[A-Za-z0-9_-]{20,}|sk-(?:proj|svcacct|admin)-(?=[A-Za-z0-9_-]{0,64}?(?=[A-Za-z0-9]{20})(?=[A-Za-z0-9]{0,64}[0-9])(?=[A-Za-z0-9]{0,64}[A-Za-z]))[A-Za-z0-9_-]{20,})",
        flags: "g",
        replacement: "<token>",
    },
    JsRule {
        source: r"\bsk-[A-Za-z0-9_-]{20,}",
        flags: "g",
        replacement: "<token>",
    },
    JsRule {
        source: r"(^|[^A-Za-z0-9+])(?:AKIA|ASIA|ABIA|ACCA|A3T[A-Z0-9])[A-Z0-9]{16}(?![A-Za-z0-9+=])",
        flags: "g",
        replacement: "$1<token>",
    },
    JsRule {
        source: r"(?:\bgh[opusr]_[A-Za-z0-9]{20,}|gh[opusr]_(?=[A-Za-z0-9]{0,64}[0-9])[A-Za-z0-9]{20,})",
        flags: "g",
        replacement: "<token>",
    },
    JsRule {
        source: r"github_pat_[A-Za-z0-9_]{82,}",
        flags: "g",
        replacement: "<token>",
    },
    JsRule {
        source: r"sq0(?:atp|csp)-[A-Za-z0-9_-]{22,}",
        flags: "g",
        replacement: "<token>",
    },
    JsRule {
        source: r"(^|[^A-Za-z0-9+/])EAAA[A-Za-z0-9+/=%_-]{56,}",
        flags: "g",
        replacement: "$1<token>",
    },
    JsRule {
        source: r"(?:\bgl(?:pat|dt|rt|ft|soat|oas|agent|ptt|cbt|imt|ffct)-[A-Za-z0-9_=-]{20,}(?:\.[0-9a-z]{9})?|gl(?:pat|dt|rt|ft|soat|oas|agent|ptt|cbt|imt|ffct)-(?=[A-Za-z0-9_=-]{0,64}[0-9])[A-Za-z0-9_=-]{20,}(?:\.[0-9a-z]{9})?)",
        flags: "g",
        replacement: "<token>",
    },
    JsRule {
        source: r"(?:\b(?:xox[abe-z](?:\.xox[a-z])?|xapp|xwfp)-(?=[A-Za-z0-9+/=%_-]{0,64}[0-9])[A-Za-z0-9+/=%_-]{10,}|(?:xox[abe-z](?:\.xox[a-z])?|xapp|xwfp)-(?=[0-9])[A-Za-z0-9+/=%_-]{10,})",
        flags: "gi",
        replacement: "<token>",
    },
    JsRule {
        source: r"(?:\bxox[cd]-[A-Za-z0-9+/=%_-]{10,}|xox[cd]-(?=[A-Za-z0-9+/=%_-]{0,64}[0-9])[A-Za-z0-9+/=%_-]{16,})",
        flags: "gi",
        replacement: "<token>",
    },
    JsRule {
        source: r"hooks\.slack\.com\/(?:services|workflows|triggers)\/[A-Za-z0-9/_-]+",
        flags: "gi",
        replacement: "hooks.slack.com/<redacted>",
    },
    JsRule {
        source: r"(?<![A-Za-z0-9_-])(?=[A-Za-z0-9_-]+\.[A-Za-z0-9_-]{10}[A-Za-z0-9_-]*\.[A-Za-z0-9_-]{10}[A-Za-z0-9_-]*)((?:[A-Za-z0-9_-]*?-)??)ey[A-Za-z0-9_-]{10}[A-Za-z0-9_-]*\.[A-Za-z0-9_-]{10}[A-Za-z0-9_-]*\.[A-Za-z0-9_-]{10}[A-Za-z0-9_-]*",
        flags: "g",
        replacement: "$1<jwt>",
    },
    JsRule {
        source: r"(^|[^A-Za-z0-9+_-])AIza[A-Za-z0-9_-]{35}(?![A-Za-z0-9+=_-])",
        flags: "g",
        replacement: "$1<token>",
    },
    JsRule {
        source: r"(^|[^A-Za-z0-9+_-])GOCSPX-[A-Za-z0-9_-]{28}(?![A-Za-z0-9+=_-])",
        flags: "g",
        replacement: "$1<token>",
    },
    JsRule {
        source: r"(^|[^A-Za-z0-9+_-])[sr]k_(?:live|test|prod)_(?=[A-Za-z0-9]{0,64}[0-9])[A-Za-z0-9]{24,}(?![A-Za-z0-9+=_-])",
        flags: "g",
        replacement: "$1<token>",
    },
];

/// The compiled rules, each with its replacement in the syntax of
/// `fancy-regex` (`${1}` for JavaScript's `$1`).
pub(crate) struct Rules(Vec<(Regex, String)>);

impl Rules {
    /// Compiles [`RULES`] with this backtrack limit. `None` when a rule does
    /// not compile, which a test rules out.
    pub(crate) fn new(backtrack_limit: usize) -> Option<Self> {
        RULES
            .iter()
            .map(|rule| {
                let pattern = translate(rule.source, rule.flags.contains('i'));
                let regex = RegexBuilder::new(&pattern)
                    .backtrack_limit(backtrack_limit)
                    .build()
                    .ok()?;
                Some((regex, rule.replacement.replace("$1", "${1}")))
            })
            .collect::<Option<Vec<_>>>()
            .map(Self)
    }

    /// Applies every rule in order, each to the output of the one before,
    /// as `Fu` reduces over them. `None` when a rule passes the backtrack
    /// limit.
    pub(crate) fn redact(&self, text: &str) -> Option<String> {
        let mut text = text.to_owned();
        for (regex, replacement) in &self.0 {
            let replaced = regex
                .try_replacen(&text, 0, replacement.as_str())
                .ok()?
                .into_owned();
            text = replaced;
        }
        Some(text)
    }
}

/// The rules at the default backtrack limit, compiled once.
static DEFAULT_RULES: OnceLock<Option<Arc<Rules>>> = OnceLock::new();

/// The rules a test compiled with another backtrack limit, which replace
/// the default ones for the whole process until it is reset.
static OVERRIDE: Mutex<Option<Arc<Rules>>> = Mutex::new(None);

fn rules() -> Option<Arc<Rules>> {
    if let Some(rules) = OVERRIDE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
    {
        return Some(rules);
    }
    DEFAULT_RULES
        .get_or_init(|| Rules::new(DEFAULT_BACKTRACK_LIMIT).map(Arc::new))
        .clone()
}

/// Sets the backtrack limit of the redaction for the whole process, or
/// restores the default with `None`.
#[cfg_attr(not(any(test, feature = "testing")), allow(dead_code))]
pub(crate) fn set_backtrack_limit(limit: Option<usize>) {
    let rules = limit.and_then(|limit| Rules::new(limit).map(Arc::new));
    *OVERRIDE.lock().unwrap_or_else(PoisonError::into_inner) = rules;
}

/// `text` with every secret the TypeScript SDK recognizes replaced, as
/// `Fu` replaces it. `None` when the redaction could not finish within the
/// backtrack limit: the text must then not be shown.
pub(crate) fn redact(text: &str) -> Option<String> {
    rules()?.redact(text)
}

/// The end of `text` that holds at most `units` UTF-16 units, as `Fg` of
/// `sdk.mjs` cuts it: a character cut in half by the limit is left out
/// whole, where JavaScript slices off its high surrogate and then drops the
/// low one.
fn last_utf16_units(text: &str, units: usize) -> &str {
    let mut taken = 0;
    let mut start = text.len();
    for (index, character) in text.char_indices().rev() {
        taken += character.len_utf16();
        if taken > units {
            break;
        }
        start = index;
    }
    &text[start..]
}

/// Bytes of error output appended to a [`QuotedTail`] at a time, about
/// what one read of the stream gives the TypeScript SDK.
const QUOTED_PIECE_BYTES: usize = 8 * 1024;

/// The error output a process error quotes from, buffered as the
/// TypeScript SDK buffers its `stderrTail`: text is appended as it is read,
/// and once the buffer passes twice [`STDERR_TAIL_UNITS`] it is redacted
/// whole and cut to its last [`STDERR_TAIL_UNITS`] units. Redacting before
/// each cut replaces a secret whole even when it is longer than the quote
/// and starts far back. A redaction that passes the backtrack limit makes
/// the buffer quote nothing for the rest of the session (fail closed).
#[derive(Debug, Default)]
pub(crate) struct QuotedTail {
    text: String,
    units: usize,
    failed: bool,
}

impl QuotedTail {
    /// Appends `piece`, a long one in parts of at most
    /// [`QUOTED_PIECE_BYTES`], as successive reads would bring it.
    pub(crate) fn push(&mut self, mut piece: &str) {
        while !piece.is_empty() && !self.failed {
            let mut end = piece.len().min(QUOTED_PIECE_BYTES);
            while !piece.is_char_boundary(end) {
                end -= 1;
            }
            let (part, rest) = piece.split_at(end);
            self.append(part);
            piece = rest;
        }
    }

    fn append(&mut self, part: &str) {
        self.text.push_str(part);
        self.units += part.encode_utf16().count();
        if self.units <= 2 * STDERR_TAIL_UNITS {
            return;
        }
        let Some(redacted) = redact(&self.text) else {
            self.failed = true;
            self.text.clear();
            self.units = 0;
            return;
        };
        self.text = last_utf16_units(&redacted, STDERR_TAIL_UNITS).to_owned();
        self.units = self.text.encode_utf16().count();
    }

    /// What the error quotes after `. stderr: `, as [`format_stderr_tail`]
    /// gives it; `None` after a failed redaction.
    pub(crate) fn quote(&self) -> Option<String> {
        if self.failed {
            return None;
        }
        format_stderr_tail(&self.text)
    }
}

/// The text a process error quotes after `. stderr: `, as
/// `formatStderrTail` builds it: the whole buffered tail redacted, then its
/// last [`STDERR_TAIL_UNITS`] UTF-16 units, trimmed. Redacting before the
/// cut replaces a secret that crosses the cut whole. `None` when the tail
/// is empty or blank, or when the redaction failed (the error then quotes
/// nothing).
pub(crate) fn format_stderr_tail(tail: &str) -> Option<String> {
    let redacted = redact(tail)?;
    let text = js_trim(last_utf16_units(&redacted, STDERR_TAIL_UNITS));
    (!text.is_empty()).then(|| text.to_owned())
}

/// JavaScript's `String.prototype.trim`: whitespace and line terminators,
/// U+FEFF included and U+0085 left in.
fn js_trim(text: &str) -> &str {
    text.trim_matches(|character: char| {
        matches!(
            character,
            '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
                ..='\u{200A}'
                    | '\u{2028}'
                    | '\u{2029}'
                    | '\u{202F}'
                    | '\u{205F}'
                    | '\u{3000}'
                    | '\u{FEFF}'
        )
    })
}

/// Translates a JavaScript pattern without the `u` flag into the syntax of
/// `fancy-regex` with the same meaning: `\s`, `\d`, `\w` and `\b` as
/// JavaScript defines them, `\/` as `/`, and, with `ignore_case`, every
/// ASCII letter as a class of its two cases (in a class, a letter range
/// gains the range of the other case).
fn translate(source: &str, ignore_case: bool) -> String {
    let mut output = String::with_capacity(source.len() * 2);
    let mut characters = source.chars().peekable();
    let mut in_class = false;
    while let Some(character) = characters.next() {
        match character {
            '\\' => {
                let Some(escaped) = characters.next() else {
                    output.push('\\');
                    break;
                };
                match (escaped, in_class) {
                    ('s', false) => {
                        output.push('[');
                        output.push_str(JS_WHITESPACE);
                        output.push(']');
                    }
                    ('s', true) => output.push_str(JS_WHITESPACE),
                    ('d', false) => output.push_str("[0-9]"),
                    ('d', true) => output.push_str("0-9"),
                    ('w', false) => output.push_str("[A-Za-z0-9_]"),
                    ('w', true) => output.push_str(JS_WORD),
                    ('b', false) => output.push_str(JS_WORD_BOUNDARY),
                    ('/', _) => output.push('/'),
                    (other, _) => {
                        output.push('\\');
                        output.push(other);
                    }
                }
            }
            '[' if !in_class => {
                in_class = true;
                output.push('[');
                if characters.peek() == Some(&'^') {
                    characters.next();
                    output.push('^');
                }
            }
            ']' if in_class => {
                in_class = false;
                output.push(']');
            }
            letter if ignore_case && letter.is_ascii_alphabetic() => {
                let other = swap_case(letter);
                if in_class {
                    output.push(letter);
                    let range_end = (characters.peek() == Some(&'-'))
                        .then(|| {
                            let mut lookahead = characters.clone();
                            lookahead.next();
                            lookahead.next().filter(char::is_ascii_alphabetic)
                        })
                        .flatten();
                    if let Some(end) = range_end {
                        characters.next();
                        characters.next();
                        output.push('-');
                        output.push(end);
                        output.push(other);
                        output.push('-');
                        output.push(swap_case(end));
                    } else {
                        output.push(other);
                    }
                } else {
                    output.push('[');
                    output.push(letter);
                    output.push(other);
                    output.push(']');
                }
            }
            other => output.push(other),
        }
    }
    output
}

fn swap_case(letter: char) -> char {
    if letter.is_ascii_lowercase() {
        letter.to_ascii_uppercase()
    } else {
        letter.to_ascii_lowercase()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        DEFAULT_BACKTRACK_LIMIT, QUOTED_PIECE_BYTES, QuotedTail, RULES, Rules, STDERR_TAIL_UNITS,
        format_stderr_tail, last_utf16_units, translate,
    };

    #[test]
    fn every_rule_compiles_after_translation() {
        assert!(Rules::new(DEFAULT_BACKTRACK_LIMIT).is_some());
        assert_eq!(RULES.len(), 18);
    }

    #[test]
    fn javascript_classes_and_case_folding_are_translated_to_ascii() {
        assert_eq!(translate(r"x\d", false), "x[0-9]");
        assert_eq!(translate(r"[\w-]", false), "[A-Za-z0-9_-]");
        assert_eq!(translate(r"ab[a-c0-9]", true), "[aA][bB][a-cA-C0-9]");
        assert_eq!(translate(r"[^xy]\/", true), "[^xXyY]/");
        assert!(translate(r"\s", false).contains("\\x{FEFF}"));
        assert!(!translate(r"\s", false).contains("85"));
    }

    #[test]
    fn a_lowered_backtrack_limit_makes_the_redaction_fail_closed() {
        let text = format!("Authorization: Bearer {}", "a1".repeat(40));
        let Some(rules) = Rules::new(1) else {
            panic!("the rules compile");
        };
        assert_eq!(rules.redact(&text), None);
        let Some(rules) = Rules::new(DEFAULT_BACKTRACK_LIMIT) else {
            panic!("the rules compile");
        };
        assert_eq!(
            rules.redact(&text).as_deref(),
            Some("Authorization: Bearer <token>")
        );
    }

    #[test]
    fn the_tail_keeps_its_last_2048_utf16_units_and_drops_a_split_pair() {
        let text = format!("{}{}", "a".repeat(10), "b".repeat(STDERR_TAIL_UNITS));
        assert_eq!(
            last_utf16_units(&text, STDERR_TAIL_UNITS),
            "b".repeat(STDERR_TAIL_UNITS)
        );
        let split = format!("\u{1F600}{}", "c".repeat(STDERR_TAIL_UNITS - 1));
        assert_eq!(
            last_utf16_units(&split, STDERR_TAIL_UNITS),
            "c".repeat(STDERR_TAIL_UNITS - 1)
        );
        assert_eq!(last_utf16_units("short", STDERR_TAIL_UNITS), "short");
    }

    #[test]
    fn a_secret_across_the_cut_is_replaced_whole_before_the_tail_is_cut() {
        let key = format!("sk-ant-api03-{}", "a1".repeat(30));
        let text = format!("{key}{}", " ".repeat(STDERR_TAIL_UNITS - 20));
        let Some(quoted) = format_stderr_tail(&text) else {
            panic!("the tail is quoted");
        };
        assert!(!quoted.contains("a1a1"));
        assert_eq!(quoted, "<token>");
    }

    #[test]
    fn a_buffered_tail_redacts_before_each_cut_as_lines_arrive() {
        let token = "q7Wx2Zm9K".repeat(400);
        let mut tail = QuotedTail::default();
        for _ in 0..100 {
            tail.push("a line of ordinary output\n");
        }
        tail.push(&format!("Authorization: Bearer {token}\n"));
        for _ in 0..40 {
            tail.push("after\n");
        }
        assert!(tail.units <= 2 * STDERR_TAIL_UNITS);
        let Some(quoted) = tail.quote() else {
            panic!("the tail is quoted");
        };
        assert!(!quoted.contains("q7Wx2Z"), "{quoted}");
        assert!(quoted.contains("Bearer <token>\nafter"), "{quoted}");
    }

    #[test]
    fn a_failed_redaction_leaves_the_tail_quoting_nothing_from_then_on() {
        let mut tail = QuotedTail {
            failed: true,
            ..QuotedTail::default()
        };
        tail.push("boom\n");
        assert_eq!(tail.quote(), None);
        let mut long = QuotedTail::default();
        long.push(&"\u{e9}".repeat(3 * QUOTED_PIECE_BYTES));
        assert!(long.units <= 2 * STDERR_TAIL_UNITS);
        assert_eq!(long.quote(), Some("\u{e9}".repeat(STDERR_TAIL_UNITS)));
    }

    #[test]
    fn a_blank_tail_quotes_nothing() {
        assert_eq!(format_stderr_tail(" \n\u{FEFF}\t"), None);
        assert_eq!(format_stderr_tail("  boom \n").as_deref(), Some("boom"));
    }
}
