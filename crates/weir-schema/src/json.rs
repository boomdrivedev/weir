//! JSON as weir writes it: two spaces to each level, and every object's
//! keys in sorted order, by its own writing, so no feature of `serde_json`
//! that another crate turns on, such as keeping the order keys were read
//! in, reaches the output (design 3).

use serde_json::Value;

/// `value` as JSON text, every object's keys sorted, ending in a newline.
pub(crate) fn write(value: &Value) -> String {
    let mut out = String::new();
    write_value(value, 0, &mut out);
    out.push('\n');
    out
}

fn write_value(value: &Value, depth: usize, out: &mut String) {
    match value {
        Value::Array(items) if !items.is_empty() => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                out.push_str(if index == 0 { "\n" } else { ",\n" });
                indent(depth + 1, out);
                write_value(item, depth + 1, out);
            }
            out.push('\n');
            indent(depth, out);
            out.push(']');
        }
        Value::Object(members) if !members.is_empty() => {
            let mut keys: Vec<&String> = members.keys().collect();
            keys.sort();
            out.push('{');
            for (index, key) in keys.into_iter().enumerate() {
                out.push_str(if index == 0 { "\n" } else { ",\n" });
                indent(depth + 1, out);
                out.push_str(&scalar(&Value::String(key.clone())));
                out.push_str(": ");
                write_value(&members[key], depth + 1, out);
            }
            out.push('\n');
            indent(depth, out);
            out.push('}');
        }
        Value::Array(_) => out.push_str("[]"),
        Value::Object(_) => out.push_str("{}"),
        _ => out.push_str(&scalar(value)),
    }
}

/// A text, a number, true, false or null, as JSON.
fn scalar(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

fn indent(depth: usize, out: &mut String) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}
