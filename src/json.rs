//! Minimal deterministic JSON builder and serializer backed by `BTreeMap`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// A structured JSON value with deterministic key ordering.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    /// JSON `null`.
    Null,
    /// JSON boolean.
    Bool(bool),
    /// JSON signed integer.
    Int(i64),
    /// JSON unsigned integer.
    Uint(u64),
    /// JSON floating-point number (non-finite values serialize as `null`).
    Float(f64),
    /// JSON string.
    Str(String),
    /// JSON array.
    Array(Vec<JsonValue>),
    /// JSON object with sorted keys via `BTreeMap`.
    Object(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    /// Creates an empty JSON object.
    pub fn object(entries: impl IntoIterator<Item = (&'static str, JsonValue)>) -> Self {
        let mut map = BTreeMap::new();
        for (k, v) in entries {
            map.insert(k.to_string(), v);
        }
        Self::Object(map)
    }

    /// Serializes this value into a compact deterministic JSON string.
    pub fn to_json_string(&self) -> String {
        let mut out = String::new();
        write_compact(self, &mut out);
        out
    }

    /// Serializes this value into a pretty-printed (2-space indented) JSON string.
    pub fn to_json_pretty(&self) -> String {
        let mut out = String::new();
        write_pretty(self, 0, &mut out);
        out
    }
}

/// Escapes a Rust string into a valid JSON string literal contents (without outer quotes).
pub fn escape_json_string(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

fn write_compact(value: &JsonValue, out: &mut String) {
    match value {
        JsonValue::Null => out.push_str("null"),
        JsonValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        JsonValue::Int(i) => {
            let _ = write!(out, "{i}");
        }
        JsonValue::Uint(u) => {
            let _ = write!(out, "{u}");
        }
        JsonValue::Float(f) => {
            if f.is_finite() {
                let normalized = if *f == 0.0 { 0.0 } else { *f };
                let _ = write!(out, "{normalized:.6}");
            } else {
                out.push_str("null");
            }
        }
        JsonValue::Str(s) => {
            out.push('"');
            out.push_str(&escape_json_string(s));
            out.push('"');
        }
        JsonValue::Array(items) => {
            out.push('[');
            for (idx, item) in items.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                write_compact(item, out);
            }
            out.push(']');
        }
        JsonValue::Object(map) => {
            out.push('{');
            for (idx, (k, v)) in map.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                out.push('"');
                out.push_str(&escape_json_string(k));
                out.push_str("\":");
                write_compact(v, out);
            }
            out.push('}');
        }
    }
}

fn write_pretty(value: &JsonValue, indent: usize, out: &mut String) {
    match value {
        JsonValue::Array(items) if !items.is_empty() => {
            out.push_str("[\n");
            for (idx, item) in items.iter().enumerate() {
                push_indent(out, indent + 2);
                write_pretty(item, indent + 2, out);
                if idx + 1 < items.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            push_indent(out, indent);
            out.push(']');
        }
        JsonValue::Object(map) if !map.is_empty() => {
            out.push_str("{\n");
            for (idx, (k, v)) in map.iter().enumerate() {
                push_indent(out, indent + 2);
                out.push('"');
                out.push_str(&escape_json_string(k));
                out.push_str("\": ");
                write_pretty(v, indent + 2, out);
                if idx + 1 < map.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            push_indent(out, indent);
            out.push('}');
        }
        other => write_compact(other, out),
    }
}

fn push_indent(out: &mut String, spaces: usize) {
    for _ in 0..spaces {
        out.push(' ');
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_quotes_backslashes_and_control_characters() {
        let escaped = escape_json_string("he said \"hi\" \\\n\t\u{08}\u{0c}\u{01}λ");
        assert_eq!(escaped, "he said \\\"hi\\\" \\\\\\n\\t\\b\\f\\u0001λ");
    }

    #[test]
    fn object_keys_are_sorted_deterministically() {
        let v = JsonValue::object([
            ("zeta", JsonValue::Int(1)),
            ("alpha", JsonValue::Bool(true)),
            ("nan", JsonValue::Float(f64::NAN)),
            ("inf", JsonValue::Float(f64::INFINITY)),
            ("word", JsonValue::Str("a\"b".to_string())),
        ]);
        assert_eq!(
            v.to_json_string(),
            r#"{"alpha":true,"inf":null,"nan":null,"word":"a\"b","zeta":1}"#
        );
    }

    #[test]
    fn pretty_output_is_indented_and_balanced() {
        let v = JsonValue::object([
            (
                "items",
                JsonValue::Array(vec![JsonValue::Uint(1), JsonValue::Uint(2)]),
            ),
            ("empty", JsonValue::Array(vec![])),
        ]);
        let s = v.to_json_pretty();
        assert!(s.contains("\n  \"items\": [\n"));
        assert!(s.contains("\"empty\": []"));
    }
}
