//! Faithful Rust port of `src/vs/base/common/jsonc.ts`.
//!
//! Strips JavaScript-style comments and trailing commas from JSONC content
//! (settings.json, tasks.json, launch.json, ...). No UI code.

use regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

/// Equivalent of the `regexp` constant in `jsonc.ts`:
/// 1: double-quoted string, 2: single-quoted string, 3: block comment,
/// 4: line comment, 5: trailing comma.
fn jsonc_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"("[^"\\]*(?:\\.[^"\\]*)*")|('[^'\\]*(?:\\.[^'\\]*)*')|(/\*[^\/\*]*(?:(?:\*|\/)[^\/\*]*)*?\*/)|(/{2,}.*?(?:(?:\r?\n)|$))|(,\s*[}\]])"#,
        )
        .expect("valid jsonc regex")
    })
}

fn trailing_comma_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r",\s*([}\]])").expect("valid trailing comma regex"))
}

/// Strip single-line and multi-line comments and trailing commas from JSON content.
/// String literals are preserved verbatim; line endings of single-line comments are kept.
pub fn strip_comments(content: &str) -> String {
    let re = jsonc_regex();
    re.replace_all(content, |caps: &regex::Captures| -> String {
        if let Some(m3) = caps.get(3) {
            let _ = m3; // block comment -> remove completely
            String::new()
        } else if let Some(m4) = caps.get(4) {
            let s = m4.as_str();
            if s.ends_with('\n') {
                if s.len() >= 2 && s.as_bytes()[s.len() - 2] == b'\r' {
                    "\r\n".to_string()
                } else {
                    "\n".to_string()
                }
            } else {
                String::new()
            }
        } else if let Some(m5) = caps.get(5) {
            // remove the leading comma only
            m5.as_str()[1..].to_string()
        } else {
            // matched a quoted string -> keep as-is
            caps.get(0).map(|m| m.as_str().to_string()).unwrap_or_default()
        }
    })
    .into_owned()
}

/// Drop-in replacement for `JSON.parse` on JSONC content.
pub fn parse(content: &str) -> Result<Value, String> {
    let stripped = strip_comments(content);
    if let Ok(value) = serde_json::from_str::<Value>(&stripped) {
        return Ok(value);
    }
    let trailing = trailing_comma_regex();
    let compact = trailing.replace_all(&stripped, "$1");
    serde_json::from_str::<Value>(&compact).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_comments_and_keeps_strings() {
        let src = "{\n  // line\n  \"url\": \"https://example.com/*\", /* block */\n  \"a\": 1,\n}";
        let out = strip_comments(src);
        assert!(out.contains("\"url\": \"https://example.com/*\""));
        assert!(!out.contains("// line"));
        assert!(!out.contains("/* block */"));
        assert!(out.contains("\n  \"a\": 1\n"));
    }

    #[test]
    fn parses_jsonc() {
        let v = parse("{\n // comment\n \"a\": [1, 2,],\n}").unwrap();
        assert_eq!(v["a"][1], 2);
    }

    #[test]
    fn preserves_line_endings() {
        assert_eq!(strip_comments("// hi\r\n{}"), "\r\n{}");
        assert_eq!(strip_comments("// hi\n{}"), "\n{}");
    }
}
