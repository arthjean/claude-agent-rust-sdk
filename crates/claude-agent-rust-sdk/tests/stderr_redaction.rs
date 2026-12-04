//! The redaction of the CLI's error output against what the TypeScript SDK
//! gives for the same text, recorded in `fixtures/stderr-redaction.json` by
//! `fixtures/stderr-redaction.mjs`.

#![cfg(feature = "testing")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use claude_agent_rust_sdk::testing::redact_stderr;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/stderr-redaction.json")).unwrap()
}

#[test]
fn each_fixture_input_is_redacted_as_the_typescript_sdk_redacts_it() {
    let fixture = fixture();
    let cases = fixture["cases"].as_array().unwrap();
    assert!(cases.len() >= 60, "{} cases", cases.len());
    let mut mismatches = Vec::new();
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let input = case["input"].as_str().unwrap();
        let expected = case["output"].as_str().unwrap();
        let Some(actual) = redact_stderr(input) else {
            panic!("{name}: the redaction took the fallback path at the default backtrack limit");
        };
        if actual != expected {
            mismatches.push(format!(
                "{name}:\n  expected {expected:?}\n  actual   {actual:?}"
            ));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn the_fixture_covers_every_rule_and_the_javascript_whitespace_and_case_rules() {
    let fixture = fixture();
    assert_eq!(fixture["typescript_sdk"], "0.3.335");
    assert_eq!(fixture["rules"].as_array().unwrap().len(), 18);
    let inputs: Vec<&str> = fixture["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| case["input"].as_str().unwrap())
        .collect();
    for needle in [
        "Bearer\u{a0}",
        "Bearer\u{feff}",
        "Bearer\u{85}",
        ":\u{a0}Basic",
        "hoo\u{212a}s",
        "\u{17f}lack",
        "Ba\u{17f}ic",
    ] {
        assert!(
            inputs.iter().any(|input| input.contains(needle)),
            "{needle:?}"
        );
    }
}
