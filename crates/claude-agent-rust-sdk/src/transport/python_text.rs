//! Values written on the command line as the Python SDK writes them.
//!
//! The CLI receives the same text from the Rust and the Python SDK: a float
//! is written as Python's `str` writes it (`1e-05`, `5.0`, `1e+16`), and a
//! JSON value as `json.dumps` writes it with its default arguments (`", "`
//! and `": "` separators, every character outside printable ASCII escaped
//! as `\uXXXX`, floats in that same form).

use std::fmt::Write as _;

use serde_json::{Number, Value};

/// Writes `value` as Python's `str(float)` (or `repr`) does: the shortest
/// text that reads back as the same number, in fixed notation when the
/// decimal exponent is between -4 and 16, and in exponent notation (with a
/// sign and at least two exponent digits) otherwise.
pub(crate) fn float(value: f64) -> String {
    if value.is_nan() {
        return "nan".to_owned();
    }
    if value.is_infinite() {
        return if value > 0.0 { "inf" } else { "-inf" }.to_owned();
    }
    let scientific = format!("{:e}", value.abs());
    let (mantissa, exponent) = scientific
        .split_once('e')
        .unwrap_or((scientific.as_str(), "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let exponent: i32 = exponent.parse().unwrap_or(0);
    let sign = if value.is_sign_negative() { "-" } else { "" };
    let point = exponent + 1;
    let length = i32::try_from(digits.len()).unwrap_or(i32::MAX);
    if !(-4 < point && point <= 16) {
        let (first, rest) = digits.split_at(1.min(digits.len()));
        let fraction = if rest.is_empty() {
            String::new()
        } else {
            format!(".{rest}")
        };
        let exponent_sign = if exponent < 0 { '-' } else { '+' };
        return format!(
            "{sign}{first}{fraction}e{exponent_sign}{:02}",
            exponent.unsigned_abs()
        );
    }
    let zeros = |count: i32| "0".repeat(usize::try_from(count).unwrap_or(0));
    if point <= 0 {
        format!("{sign}0.{}{digits}", zeros(-point))
    } else if point >= length {
        format!("{sign}{digits}{}.0", zeros(point - length))
    } else {
        let (whole, fraction) = digits.split_at(usize::try_from(point).unwrap_or(0));
        format!("{sign}{whole}.{fraction}")
    }
}

/// Writes `value` as Python's `json.dumps(value)` does.
pub(crate) fn json(value: &Value) -> String {
    let mut text = String::new();
    write_value(&mut text, value);
    text
}

fn write_value(text: &mut String, value: &Value) {
    match value {
        Value::Null => text.push_str("null"),
        Value::Bool(true) => text.push_str("true"),
        Value::Bool(false) => text.push_str("false"),
        Value::Number(number) => text.push_str(&number_text(number)),
        Value::String(string) => write_string(text, string),
        Value::Array(items) => {
            text.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    text.push_str(", ");
                }
                write_value(text, item);
            }
            text.push(']');
        }
        Value::Object(map) => {
            text.push('{');
            for (index, (key, item)) in map.iter().enumerate() {
                if index > 0 {
                    text.push_str(", ");
                }
                write_string(text, key);
                text.push_str(": ");
                write_value(text, item);
            }
            text.push('}');
        }
    }
}

/// An integer as its digits, a float as [`float`] writes it.
fn number_text(number: &Number) -> String {
    if number.is_f64() {
        number.as_f64().map_or_else(|| number.to_string(), float)
    } else {
        number.to_string()
    }
}

/// A JSON string with `ensure_ascii`: the short escapes for `"`, `\` and
/// the five control characters that have one, and `\uXXXX` (lowercase, as a
/// surrogate pair above U+FFFF) for every other character outside the
/// printable ASCII range ` ` to `~`.
fn write_string(text: &mut String, string: &str) {
    text.push('"');
    for character in string.chars() {
        match character {
            '"' => text.push_str("\\\""),
            '\\' => text.push_str("\\\\"),
            '\n' => text.push_str("\\n"),
            '\r' => text.push_str("\\r"),
            '\t' => text.push_str("\\t"),
            '\u{8}' => text.push_str("\\b"),
            '\u{c}' => text.push_str("\\f"),
            ' '..='~' => text.push(character),
            other => {
                let mut units = [0_u16; 2];
                for unit in other.encode_utf16(&mut units) {
                    let _ = write!(text, "\\u{unit:04x}");
                }
            }
        }
    }
    text.push('"');
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{float, json as dumps};

    #[test]
    fn floats_are_written_as_python_str_writes_them() {
        for (value, expected) in [
            (0.00001, "1e-05"),
            (2.5e-7, "2.5e-07"),
            (1e16, "1e+16"),
            (1.5e300, "1.5e+300"),
            (0.0001, "0.0001"),
            (0.1, "0.1"),
            (5.0, "5.0"),
            (2.5, "2.5"),
            (123_456.789, "123456.789"),
            (1e15, "1000000000000000.0"),
            (1.234_567_890_123_456_7e16, "1.2345678901234568e+16"),
            (0.0, "0.0"),
            (-0.0, "-0.0"),
            (-0.00001, "-1e-05"),
            (f64::NAN, "nan"),
            (f64::INFINITY, "inf"),
            (f64::NEG_INFINITY, "-inf"),
        ] {
            assert_eq!(float(value), expected, "{value:?}");
        }
    }

    #[test]
    fn json_is_written_as_python_json_dumps_writes_it() {
        assert_eq!(
            dumps(&json!({"a": [1, 2.0, 1e-05, null, true], "b": {}, "c": []})),
            r#"{"a": [1, 2.0, 1e-05, null, true], "b": {}, "c": []}"#
        );
        assert_eq!(
            dumps(&json!("\u{e9}\u{1f600}\u{7f}\"\\\n\r\t\u{8}\u{c}\u{1}~ ")),
            r#""\u00e9\ud83d\ude00\u007f\"\\\n\r\t\b\f\u0001~ ""#
        );
    }
}
