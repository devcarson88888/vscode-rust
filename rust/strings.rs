//! Faithful Rust port of the core pure helpers in `src/vs/base/common/strings.ts`.
//! Indices follow JavaScript UTF-16 code units so behavior matches on all Unicode input.

use regex::Regex;

pub const ELLIPSIS: &str = "\u{2026}";

fn utf16_units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// Convert a JS UTF-16 code-unit offset into a Rust byte offset.
/// Returns the byte offset of the unit, or s.len() if out of range.
fn byte_at_unit(s: &str, unit: usize) -> usize {
    let mut u = 0usize;
    for (idx, ch) in s.char_indices() {
        if u == unit {
            return idx;
        }
        u += ch.len_utf16();
    }
    if u == unit { s.len() } else { s.len() }
}

fn is_ascii_digit(code: u16) -> bool {
    code >= 48 && code <= 57
}
fn is_lower_ascii_letter(code: u16) -> bool {
    code >= 97 && code <= 122
}
fn is_upper_ascii_letter(code: u16) -> bool {
    code >= 65 && code <= 90
}
fn is_high_surrogate(code: u16) -> bool {
    (0xD800..=0xDBFF).contains(&code)
}
fn is_low_surrogate(code: u16) -> bool {
    (0xDC00..=0xDFFF).contains(&code)
}

pub fn is_falsy_or_whitespace(s: Option<&str>) -> bool {
    match s {
        None => true,
        Some(v) => v.chars().all(|c| c.is_whitespace()),
    }
}

/// Escape characters with special meaning in a regular expression.
pub fn escape_reg_exp_characters(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        if "\\{}*+?|^$.[]()".contains(ch) {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

pub fn escape_html(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn count(value: &str, substr: &str) -> usize {
    if substr.is_empty() {
        return value.chars().count() + 1;
    }
    value.matches(substr).count()
}

pub fn truncate(value: &str, max_length: usize, suffix: &str) -> String {
    let units = utf16_units(value);
    if units.len() <= max_length {
        return value.to_string();
    }
    let mut end = max_length;
    if end > 0 && is_high_surrogate(units[end - 1]) && end < units.len() && is_low_surrogate(units[end]) {
        end -= 1;
    }
    format!("{}{}", &value[..byte_at_unit(value, end)], suffix)
}

pub fn trim(haystack: &str, needle: &str) -> String {
    rtrim(&ltrim(haystack, needle), needle)
}

pub fn ltrim(haystack: &str, needle: &str) -> String {
    if haystack.is_empty() || needle.is_empty() {
        return haystack.to_string();
    }
    let units = utf16_units(haystack);
    let n = utf16_units(needle);
    let mut offset = 0usize;
    if n.len() == 1 {
        while offset < units.len() && units[offset] == n[0] {
            offset += 1;
        }
    } else {
        while offset + n.len() <= units.len() && units[offset..offset + n.len()] == n[..] {
            offset += n.len();
        }
    }
    haystack[byte_at_unit(haystack, offset)..].to_string()
}

pub fn rtrim(haystack: &str, needle: &str) -> String {
    if haystack.is_empty() || needle.is_empty() {
        return haystack.to_string();
    }
    let units = utf16_units(haystack);
    let n = utf16_units(needle);
    let mut offset = units.len();
    if n.len() == 1 {
        while offset > 0 && units[offset - 1] == n[0] {
            offset -= 1;
        }
    } else {
        while offset >= n.len() && units[offset - n.len()..offset] == n[..] {
            offset -= n.len();
        }
    }
    haystack[..byte_at_unit(haystack, offset)].to_string()
}

pub fn convert_simple2_reg_exp_pattern(pattern: &str) -> String {
    let mut out = String::with_capacity(pattern.len());
    for ch in pattern.chars() {
        if "-\\{}+?|^$.,[]()# \t\r\n".contains(ch) {
            out.push('\\');
            out.push(ch);
        } else if ch == '*' {
            out.push_str(".*");
        } else {
            out.push(ch);
        }
    }
    out
}

/// Byte scanner for `\r\n`, `\r`, `\n` (none of these bytes occur inside UTF-8
/// multibyte sequences), avoiding regex compilation on every call.
pub fn split_lines(s: &str) -> Vec<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'\r' => {
                out.push(s[start..i].to_string());
                i += if i + 1 < bytes.len() && bytes[i + 1] == b'\n' { 2 } else { 1 };
                start = i;
            }
            b'\n' => {
                out.push(s[start..i].to_string());
                i += 1;
                start = i;
            }
            _ => i += 1,
        }
    }
    out.push(s[start..].to_string());
    out
}

pub fn split_lines_include_separators(s: &str) -> Vec<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'\r' => {
                let sep = if i + 1 < bytes.len() && bytes[i + 1] == b'\n' { 2 } else { 1 };
                out.push(s[start..i + sep].to_string());
                i += sep;
                start = i;
            }
            b'\n' => {
                out.push(s[start..i + 1].to_string());
                i += 1;
                start = i;
            }
            _ => i += 1,
        }
    }
    out.push(s[start..].to_string());
    out
}

pub fn first_non_whitespace_index(s: &str) -> i32 {
    let units = utf16_units(s);
    for (i, u) in units.iter().enumerate() {
        if *u != 32 && *u != 9 {
            return i as i32;
        }
    }
    -1
}

pub fn last_non_whitespace_index(s: &str, start_index: Option<i32>) -> i32 {
    let units = utf16_units(s);
    let mut i = start_index.unwrap_or(units.len() as i32 - 1);
    while i >= 0 {
        let u = units[i as usize];
        if u != 32 && u != 9 {
            return i;
        }
        i -= 1;
    }
    -1
}

pub fn get_leading_whitespace(s: &str, start: usize, end: Option<usize>) -> String {
    let units = utf16_units(s);
    let end = end.unwrap_or(units.len()).min(units.len());
    let start = start.min(end);
    let mut i = start;
    while i < end {
        if units[i] != 32 && units[i] != 9 {
            break;
        }
        i += 1;
    }
    s[byte_at_unit(s, start)..byte_at_unit(s, i)].to_string()
}

pub fn get_indentation_length(s: &str) -> usize {
    let idx = first_non_whitespace_index(s);
    if idx == -1 { utf16_units(s).len() } else { idx as usize }
}

pub fn compare(a: &str, b: &str) -> i32 {
    match a.cmp(b) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Greater => 1,
        std::cmp::Ordering::Equal => 0,
    }
}

pub fn compare_substring_ignore_case(
    a: &str, b: &str, a_start: usize, a_end: Option<usize>, b_start: usize, b_end: Option<usize>,
) -> i32 {
    let au = utf16_units(a);
    let bu = utf16_units(b);
    let a_end = a_end.unwrap_or(au.len()).min(au.len());
    let b_end = b_end.unwrap_or(bu.len()).min(bu.len());
    let mut i = a_start.min(a_end);
    let mut j = b_start.min(b_end);
    while i < a_end && j < b_end {
        let mut ca = au[i];
        let mut cb = bu[j];
        if ca == cb {
            i += 1;
            j += 1;
            continue;
        }
        if ca >= 128 || cb >= 128 {
            let sa = a[byte_at_unit(a, i)..byte_at_unit(a, a_end)].to_lowercase();
            let sb = b[byte_at_unit(b, j)..byte_at_unit(b, b_end)].to_lowercase();
            return compare(&sa, &sb);
        }
        if is_lower_ascii_letter(ca) { ca -= 32; }
        if is_lower_ascii_letter(cb) { cb -= 32; }
        if ca != cb {
            return ca as i32 - cb as i32;
        }
        i += 1;
        j += 1;
    }
    let alen = a_end - i;
    let blen = b_end - j;
    if alen < blen { -1 } else if alen > blen { 1 } else { 0 }
}

pub fn compare_ignore_case(a: &str, b: &str) -> i32 {
    compare_substring_ignore_case(a, b, 0, None, 0, None)
}

pub fn equals_ignore_case(a: &str, b: &str) -> bool {
    utf16_units(a).len() == utf16_units(b).len() && compare_ignore_case(a, b) == 0
}

pub fn starts_with_ignore_case(s: &str, candidate: &str) -> bool {
    let len = utf16_units(candidate).len();
    len <= utf16_units(s).len() && compare_substring_ignore_case(s, candidate, 0, Some(len), 0, None) == 0
}

pub fn ends_with_ignore_case(s: &str, candidate: &str) -> bool {
    let su = utf16_units(s);
    let len = utf16_units(candidate).len();
    let start = su.len().saturating_sub(len);
    start + len == su.len() && compare_substring_ignore_case(s, candidate, start, Some(su.len()), 0, None) == 0
}

pub fn common_prefix_length(a: &str, b: &str) -> usize {
    let au = utf16_units(a);
    let bu = utf16_units(b);
    let len = au.len().min(bu.len());
    let mut i = 0;
    while i < len && au[i] == bu[i] { i += 1; }
    i
}

pub fn common_suffix_length(a: &str, b: &str) -> usize {
    let au = utf16_units(a);
    let bu = utf16_units(b);
    let len = au.len().min(bu.len());
    let mut i = 0;
    while i < len && au[au.len() - 1 - i] == bu[bu.len() - 1 - i] { i += 1; }
    i
}

pub fn is_basic_ascii(s: &str) -> bool {
    s.chars().all(|c| {
        let code = c as u32;
        (32..=126).contains(&code) || code == 10 || code == 13 || code == 9
    })
}

pub fn contains_rtl(s: &str) -> bool {
    s.chars().any(|c| {
        let code = c as u32;
        (0x0590..=0x08FF).contains(&code)
            || (0xFB1D..=0xFDFF).contains(&code)
            || (0xFE70..=0xFEFF).contains(&code)
            || (0x10800..=0x10FFF).contains(&code)
            || (0x1E800..=0x1EFFF).contains(&code)
    })
}

pub fn join_strings(items: &[Option<String>], separator: &str) -> String {
    items.iter().flatten().cloned().collect::<Vec<_>>().join(separator)
}

pub fn format(template: &str, args: &[serde_json::Value]) -> String {
    let mut out = String::with_capacity(template.len());
    let bytes = template.as_bytes();
    let mut i = 0;
    let mut arg_idx = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' && i + 1 < bytes.len() && bytes[i + 1] == b'}' {
            if let Some(v) = args.get(arg_idx) {
                out.push_str(&value_to_string(v));
                arg_idx += 1;
                i += 2;
                continue;
            }
        }
        let ch = template[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn value_to_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Null => String::new(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_and_trim() {
        assert_eq!(escape_reg_exp_characters("a.b*c"), r"a\.b\*c");
        assert_eq!(trim("..hello..", "."), "hello");
        assert_eq!(ltrim("aabb", "a"), "bb");
        assert_eq!(rtrim("abba", "a"), "abb");
    }

    #[test]
    fn ignore_case_and_lines() {
        assert!(starts_with_ignore_case("HelloWorld", "hello"));
        assert!(ends_with_ignore_case("HelloWorld", "WORLD"));
        assert_eq!(split_lines("a\r\nb\rc\nd"), vec!["a", "b", "c", "d"]);
        assert_eq!(first_non_whitespace_index("  \tx"), 3);
        assert_eq!(common_prefix_length("abcd", "abef"), 2);
        assert_eq!(common_suffix_length("abcd", "efcd"), 2);
    }
}
