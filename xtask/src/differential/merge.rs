//! The differences of a three-way run.
//!
//! Each pair of sides is compared as a two-way run compares Python and
//! Rust: Python with Rust exactly, and each of them with TypeScript, whose
//! journal is raw (`journal::compare_raw`). [`merge`] then gives every
//! location one of these pairs reports the value of all three sides, so
//! that a difference reads `python=<v> typescript=<v> rust=<v>`, and the
//! Python and Rust values of a location the Python and Rust pair reports
//! are exactly those of a two-way run: an entry of the ledger keeps its
//! two values and gains the third.
//!
//! The value of a side at a location is, in order:
//!
//! 1. its value in a pair of that side that reports the location;
//! 2. else, its value at the nearest enclosing location such a pair
//!    reports, followed down the JSON pointer (nothing when it does not
//!    lead anywhere), or, for a `(key order)` location, the keys of the
//!    object found there;
//! 3. else, the side agrees with another side at the location, since
//!    neither of its pairs reports it: it takes the value of that side,
//!    patched with the differences its pair with that side reports below
//!    the location. When it agrees with both (only the presence check of a
//!    raw journal lets a side agree with two sides that differ), it takes
//!    the value with more leaves, the one the raw JSON holds entirely.
//!
//! A location whose three values then agree is dropped, and so is a
//! location only the pairs with TypeScript report where Python and Rust
//! differ: the Python and Rust pair reports that difference at a location
//! above or below it, which carries the TypeScript value, and an entry for
//! it could match only in a three-way run although its Python and Rust
//! values differ, so a full run without TypeScript would call it stale.

use std::collections::BTreeSet;

use serde_json::Value;

use super::compare::{Difference, same};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Python,
    TypeScript,
    Rust,
}

const KEY_ORDER: &str = " (key order)";

/// The differences of one pair: `left` sits in the `python` field of each
/// difference, `right` in the `rust` field.
struct Pair<'a> {
    differences: &'a [Difference],
    left: Side,
    right: Side,
}

impl Pair<'_> {
    fn has(&self, side: Side) -> bool {
        self.left == side || self.right == side
    }

    fn value(&self, side: Side, difference: &Difference) -> Option<Value> {
        if side == self.left {
            difference.python.clone()
        } else {
            difference.rust.clone()
        }
    }

    fn at(&self, location: &str) -> Option<&Difference> {
        self.differences
            .iter()
            .find(|difference| difference.location == location)
    }
}

/// The JSON pointer that leads from `outer` to `inner`, when `outer`
/// encloses `inner`: `inner` is `outer` followed by a pointer, directly
/// (`/a` after `/x`) or after a space (` /a` after a base).
fn pointer_below<'a>(outer: &str, inner: &'a str) -> Option<&'a str> {
    let rest = inner.strip_prefix(outer)?;
    if rest.starts_with('/') {
        Some(rest)
    } else {
        rest.strip_prefix(' ').filter(|rest| rest.starts_with('/'))
    }
}

fn descend(value: Option<Value>, pointer: &str) -> Option<Value> {
    value.and_then(|value| value.pointer(pointer).cloned())
}

fn keys(value: Option<Value>) -> Option<Value> {
    value
        .as_ref()
        .and_then(Value::as_object)
        .map(|fields| fields.keys().cloned().map(Value::String).collect())
}

fn leaf_count(value: Option<&Value>) -> usize {
    match value {
        None => 0,
        Some(Value::Object(fields)) if !fields.is_empty() => {
            fields.values().map(|value| leaf_count(Some(value))).sum()
        }
        Some(Value::Array(items)) if !items.is_empty() => {
            items.iter().map(|value| leaf_count(Some(value))).sum()
        }
        Some(_) => 1,
    }
}

fn unescape(segment: &str) -> String {
    segment.replace("~1", "/").replace("~0", "~")
}

/// Sets the value at `pointer` inside `target`, or removes it for `None`.
fn patch(target: &mut Value, pointer: &str, value: Option<Value>) {
    let segments: Vec<String> = pointer.split('/').skip(1).map(unescape).collect();
    let Some((last, parents)) = segments.split_last() else {
        return;
    };
    let mut current = target;
    for segment in parents {
        let next = match current {
            Value::Object(fields) => fields.get_mut(segment),
            Value::Array(items) => segment
                .parse::<usize>()
                .ok()
                .and_then(|index| items.get_mut(index)),
            _ => None,
        };
        let Some(next) = next else {
            return;
        };
        current = next;
    }
    match (current, value) {
        (Value::Object(fields), Some(value)) => {
            fields.insert(last.clone(), value);
        }
        (Value::Object(fields), None) => {
            fields.shift_remove(last);
        }
        (Value::Array(items), value) => {
            let Ok(index) = last.parse::<usize>() else {
                return;
            };
            match value {
                Some(value) if index < items.len() => items[index] = value,
                Some(value) if index == items.len() => items.push(value),
                None if index < items.len() => {
                    items.remove(index);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

struct Merger<'a> {
    pairs: [Pair<'a>; 3],
}

impl Merger<'_> {
    fn pairs_of(&self, side: Side) -> impl Iterator<Item = &Pair<'_>> {
        self.pairs.iter().filter(move |pair| pair.has(side))
    }

    fn pair_of(&self, side: Side, other: Side) -> Option<&Pair<'_>> {
        self.pairs
            .iter()
            .find(|pair| pair.has(side) && pair.has(other))
    }

    /// Steps 1 and 2: the value a pair of `side` reports at `location` or
    /// above it, when one does.
    fn reported(&self, side: Side, location: &str) -> Option<Option<Value>> {
        for pair in self.pairs_of(side) {
            if let Some(difference) = pair.at(location) {
                return Some(pair.value(side, difference));
            }
        }
        let (target, ordered) = match location.strip_suffix(KEY_ORDER) {
            Some(object) => (object.trim_end(), true),
            None => (location, false),
        };
        let mut best: Option<(usize, Option<Value>)> = None;
        for pair in self.pairs_of(side) {
            for difference in pair.differences {
                let pointer = if ordered && difference.location == target {
                    Some("")
                } else {
                    pointer_below(&difference.location, target)
                };
                let Some(pointer) = pointer else {
                    continue;
                };
                let depth = difference.location.len();
                if best.as_ref().is_none_or(|(known, _)| depth > *known) {
                    let found = descend(pair.value(side, difference), pointer);
                    best = Some((depth, if ordered { keys(found) } else { found }));
                }
            }
        }
        best.map(|(_, value)| value)
    }

    fn value(&self, side: Side, location: &str) -> Option<Value> {
        if let Some(value) = self.reported(side, location) {
            return value;
        }
        let candidates: Vec<(Side, Option<Value>)> = [Side::Rust, Side::Python, Side::TypeScript]
            .into_iter()
            .filter(|other| *other != side)
            .filter_map(|other| self.reported(other, location).map(|value| (other, value)))
            .collect();
        let (other, base) = candidates.into_iter().reduce(|kept, next| {
            if leaf_count(next.1.as_ref()) > leaf_count(kept.1.as_ref()) {
                next
            } else {
                kept
            }
        })?;
        let mut value = base?;
        if let Some(pair) = self.pair_of(side, other) {
            for difference in pair.differences {
                if difference.location.ends_with(KEY_ORDER) {
                    continue;
                }
                if let Some(pointer) = pointer_below(location, &difference.location) {
                    patch(&mut value, pointer, pair.value(side, difference));
                }
            }
        }
        Some(value)
    }
}

fn agree(left: Option<&Value>, right: Option<&Value>) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(left), Some(right)) => same(left, right),
        _ => false,
    }
}

/// The three-way differences of a case, from the differences of its three
/// pairs. In `python_typescript` and `rust_typescript`, TypeScript is the
/// second side (`rust` field). The order is that of the Python and Rust
/// pair, then of the locations only the pairs with TypeScript report.
pub fn merge(
    python_rust: &[Difference],
    python_typescript: &[Difference],
    rust_typescript: &[Difference],
) -> Vec<Difference> {
    let merger = Merger {
        pairs: [
            Pair {
                differences: python_rust,
                left: Side::Python,
                right: Side::Rust,
            },
            Pair {
                differences: python_typescript,
                left: Side::Python,
                right: Side::TypeScript,
            },
            Pair {
                differences: rust_typescript,
                left: Side::Rust,
                right: Side::TypeScript,
            },
        ],
    };
    let mut seen = BTreeSet::new();
    let two_way: BTreeSet<&str> = python_rust
        .iter()
        .map(|difference| difference.location.as_str())
        .collect();
    let mut merged = Vec::new();
    for difference in python_rust
        .iter()
        .chain(python_typescript)
        .chain(rust_typescript)
    {
        let location = difference.location.as_str();
        if !seen.insert(location) {
            continue;
        }
        let python = merger.value(Side::Python, location);
        let typescript = merger.value(Side::TypeScript, location);
        let rust = merger.value(Side::Rust, location);
        let python_rust_agree = agree(python.as_ref(), rust.as_ref());
        if python_rust_agree && agree(python.as_ref(), typescript.as_ref()) {
            continue;
        }
        if !python_rust_agree && !two_way.contains(location) {
            continue;
        }
        merged.push(Difference {
            location: location.to_owned(),
            python,
            rust,
            typescript,
        });
    }
    merged
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::merge;
    use crate::differential::compare::Difference;

    fn pair(location: &str, left: Option<Value>, right: Option<Value>) -> Difference {
        Difference::new(location.to_owned(), left.as_ref(), right.as_ref())
    }

    fn shown(differences: &[Difference]) -> Vec<(String, String, String, String)> {
        let show = crate::differential::compare::show;
        differences
            .iter()
            .map(|difference| {
                (
                    difference.location.clone(),
                    show(difference.python.as_ref()),
                    show(difference.typescript.as_ref()),
                    show(difference.rust.as_ref()),
                )
            })
            .collect()
    }

    #[test]
    fn a_location_only_typescript_differs_at_takes_the_shared_value_for_python_and_rust() {
        let python_typescript = [pair("env A", Some(json!("1")), None)];
        let rust_typescript = [pair("env A", Some(json!("1")), None)];
        let merged = merge(&[], &python_typescript, &rust_typescript);
        assert_eq!(
            shown(&merged),
            [(
                "env A".to_owned(),
                "\"1\"".to_owned(),
                "<absent>".to_owned(),
                "\"1\"".to_owned()
            )]
        );
    }

    #[test]
    fn a_location_python_and_rust_differ_at_keeps_their_values_and_gains_typescript() {
        let python_rust = [pair("env V", Some(json!("py")), Some(json!("rs")))];
        let python_typescript = [pair("env V", Some(json!("py")), Some(json!("ts")))];
        let rust_typescript = [pair("env V", Some(json!("rs")), Some(json!("ts")))];
        let merged = merge(&python_rust, &python_typescript, &rust_typescript);
        assert_eq!(
            shown(&merged),
            [(
                "env V".to_owned(),
                "\"py\"".to_owned(),
                "\"ts\"".to_owned(),
                "\"rs\"".to_owned()
            )]
        );
    }

    #[test]
    fn typescript_agreeing_with_one_side_takes_its_value() {
        let python_rust = [pair("arg --x", Some(json!("a")), None)];
        let rust_typescript = [pair("arg --x", None, Some(json!("a")))];
        let merged = merge(&python_rust, &[], &rust_typescript);
        assert_eq!(merged[0].typescript, Some(json!("a")));
        assert_eq!(merged[0].rust, None);
    }

    #[test]
    fn a_side_missing_an_enclosing_object_has_nothing_below_it() {
        let python_rust = [pair("frame user /a/b", Some(json!(1)), Some(json!(2)))];
        let python_typescript = [pair("frame user /a", Some(json!({"b": 1})), None)];
        let rust_typescript = [pair("frame user /a", Some(json!({"b": 2})), None)];
        let merged = merge(&python_rust, &python_typescript, &rust_typescript);
        assert_eq!(
            shown(&merged),
            [(
                "frame user /a/b".to_owned(),
                "1".to_owned(),
                "<absent>".to_owned(),
                "2".to_owned()
            )]
        );
    }

    #[test]
    fn only_locations_a_two_way_run_reports_hold_python_and_rust_values_that_differ() {
        let python_rust = [pair("frame user /a", Some(json!({"b": 1})), None)];
        let python_typescript = [pair("frame user /a/b", Some(json!(1)), Some(json!(2)))];
        let rust_typescript = [pair("frame user /a", None, Some(json!({"b": 2})))];
        let merged = merge(&python_rust, &python_typescript, &rust_typescript);
        assert_eq!(
            shown(&merged),
            [(
                "frame user /a".to_owned(),
                "{\"b\":1}".to_owned(),
                "{\"b\":2}".to_owned(),
                "<absent>".to_owned()
            )]
        );
    }

    #[test]
    fn a_side_agreeing_with_both_takes_the_value_with_more_leaves_patched_below() {
        let content = "journal message AssistantMessage /message/content";
        let python_rust = [pair(
            content,
            Some(json!([{"text": "a"}])),
            Some(json!([{"text": "a"}, {"data": {"type": "new"}}])),
        )];
        let merged = merge(&python_rust, &[], &[]);
        assert_eq!(merged[0].typescript, merged[0].rust);

        let rust_typescript = [pair(
            &format!("{content}/1/data/type"),
            Some(json!("new")),
            None,
        )];
        let merged = merge(&python_rust, &[], &rust_typescript);
        assert_eq!(
            merged[0].typescript,
            Some(json!([{"text": "a"}, {"data": {}}]))
        );
    }

    #[test]
    fn a_key_order_location_inside_a_value_one_pair_reports_whole_lists_its_keys() {
        let python_rust = [pair(
            "frame user  (key order)",
            Some(json!(["a", "b"])),
            Some(json!(["b", "a"])),
        )];
        let python_typescript = [pair(
            "frame user",
            Some(json!({"a": 1, "b": 2})),
            Some(json!({"b": 2, "a": 1, "c": 3})),
        )];
        let merged = merge(&python_rust, &python_typescript, &[]);
        assert_eq!(merged[0].typescript, Some(json!(["b", "a", "c"])));
    }

    #[test]
    fn a_location_all_three_agree_at_is_dropped() {
        let python_typescript = [pair("env A", Some(json!(5)), Some(json!(5.0)))];
        assert!(merge(&[], &python_typescript, &[]).is_empty());
    }
}
