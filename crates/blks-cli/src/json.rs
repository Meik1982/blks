//! Minimal JSON string escaping for machine-readable CLI output.

/// Escape a string for safe embedding in a JSON double-quoted string value.
///
/// Handles `"` and `\` plus C0 control characters per RFC 8259: the common
/// escapes `\n`, `\r`, `\t` are emitted short-form, all other characters
/// below U+0020 as `\u00XX`. Input is expected to be valid UTF-8 (file names
/// go through `Path::to_str`, falling back to `"?"`).
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

