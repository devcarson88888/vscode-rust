//! Rust implementations of pure, non-UI feature helpers ported from VS Code's
//! `src/vs/base/common/{strings,extpath,uri,hash,platform,color}.ts`.
//!
//! These functions operate on primitives (strings, numbers, booleans) so they
//! can be called directly from the Electron main, pty host, extension host and
//! shared processes through the N-API bridge without crossing serialization
//! boundaries that would alter JS object identity.

use crate::common::strings;
use regex::Regex;
use std::sync::OnceLock;

fn utf16_units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn utf16_unit_at(s: &str, index: usize) -> u16 {
    s.encode_utf16().nth(index).unwrap_or(0)
}

fn code_unit_slice(s: &str, start: usize, end: usize) -> String {
    let units = utf16_units(s);
    let start = start.min(units.len());
    let end = end.min(units.len()).max(start);
    String::from_utf16_lossy(&units[start..end])
}

// ===== base/common/strings.ts =====

pub fn html_attribute_encode_value(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '&' => out.push_str("&amp;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn compare_substring(
    a: &str, b: &str, a_start: i64, a_end: Option<i64>, b_start: i64, b_end: Option<i64>,
) -> i32 {
    let au = utf16_units(a);
    let bu = utf16_units(b);
    let mut i = a_start.max(0) as usize;
    let mut j = b_start.max(0) as usize;
    let ae = a_end.unwrap_or(au.len() as i64).max(0) as usize;
    let be = b_end.unwrap_or(bu.len() as i64).max(0) as usize;
    while i < ae && j < be {
        let ca = au.get(i).copied().unwrap_or(0);
        let cb = bu.get(j).copied().unwrap_or(0);
        if ca < cb {
            return -1;
        } else if ca > cb {
            return 1;
        }
        i += 1;
        j += 1;
    }
    let a_len = ae.saturating_sub(i) as i64;
    let b_len = be.saturating_sub(j) as i64;
    if a_len < b_len {
        -1
    } else if a_len > b_len {
        1
    } else {
        0
    }
}

pub fn compare_substring_ignore_case(
    a: &str, b: &str, a_start: i64, a_end: Option<i64>, b_start: i64, b_end: Option<i64>,
) -> i32 {
    let au = utf16_units(a);
    let bu = utf16_units(b);
    let mut i = a_start.max(0) as usize;
    let mut j = b_start.max(0) as usize;
    let ae = a_end.unwrap_or(au.len() as i64).max(0) as usize;
    let be = b_end.unwrap_or(bu.len() as i64).max(0) as usize;
    while i < ae && j < be {
        let mut ca = au.get(i).copied().unwrap_or(0);
        let mut cb = bu.get(j).copied().unwrap_or(0);
        if ca == cb {
            i += 1;
            j += 1;
            continue;
        }
        if ca >= 128 || cb >= 128 {
            let a_sub = code_unit_slice(a, i, ae).to_lowercase();
            let b_sub = code_unit_slice(b, j, be).to_lowercase();
            return strings::compare(&a_sub, &b_sub);
        }
        if (97..=122).contains(&ca) {
            ca -= 32;
        }
        if (97..=122).contains(&cb) {
            cb -= 32;
        }
        if ca != cb {
            return (ca as i32) - (cb as i32);
        }
        i += 1;
        j += 1;
    }
    let a_len = ae.saturating_sub(i) as i64;
    let b_len = be.saturating_sub(j) as i64;
    if a_len < b_len {
        -1
    } else if a_len > b_len {
        1
    } else {
        0
    }
}

pub fn is_lower_ascii_letter(code: i64) -> bool {
    (97..=122).contains(&code)
}

pub fn is_upper_ascii_letter(code: i64) -> bool {
    (65..=90).contains(&code)
}

pub fn is_ascii_digit(code: i64) -> bool {
    (48..=57).contains(&code)
}

pub fn is_high_surrogate(code: i64) -> bool {
    (0xD800..=0xDBFF).contains(&code)
}

pub fn is_low_surrogate(code: i64) -> bool {
    (0xDC00..=0xDFFF).contains(&code)
}

pub fn compute_code_point(high_surrogate: i64, low_surrogate: i64) -> i32 {
    (((high_surrogate - 0xD800) << 10) + (low_surrogate - 0xDC00) + 0x10000) as i32
}

pub fn starts_with_utf8_bom(s: &str) -> bool {
    utf16_unit_at(s, 0) == 0xFEFF
}

pub fn strip_utf8_bom(s: &str) -> String {
    if starts_with_utf8_bom(s) {
        code_unit_slice(s, 1, utf16_units(s).len())
    } else {
        s.to_string()
    }
}

pub fn truncate_middle(value: &str, max_length: i64, suffix: &str) -> String {
    let units = utf16_units(value);
    if units.len() as i64 <= max_length {
        return value.to_string();
    }
    let su = utf16_units(suffix);
    let mut prefix_length = ((max_length as f64 / 2.0).ceil() - su.len() as f64 / 2.0).floor() as i64;
    let suffix_length = (((max_length as f64 / 2.0).floor() as i64) as f64 - su.len() as f64 / 2.0).ceil() as i64;
    let mut suffix_start = units.len() as i64 - suffix_length;
    if prefix_length > 0
        && is_high_surrogate(units[(prefix_length - 1) as usize] as i64)
        && is_low_surrogate(units[prefix_length as usize] as i64)
    {
        prefix_length -= 1;
    }
    if suffix_start > 0
        && is_high_surrogate(units[(suffix_start - 1) as usize] as i64)
        && is_low_surrogate(units[suffix_start as usize] as i64)
    {
        suffix_start += 1;
    }
    let mut out = code_unit_slice(value, 0, prefix_length.max(0) as usize);
    out.push_str(suffix);
    out.push_str(&code_unit_slice(value, suffix_start.max(0) as usize, units.len()));
    out
}

pub fn truncate_long_lines(value: &str, max_line_length: i64, suffix: &str) -> String {
    if utf16_units(value).len() as i64 <= max_line_length {
        return value.to_string();
    }
    let units = utf16_units(value);
    let mut result = String::new();
    let mut has_result = false;
    let mut copied_up_to = 0usize;
    let mut line_start = 0usize;
    while line_start < units.len() {
        let mut line_end = line_start;
        while line_end < units.len() && units[line_end] != 0x0A {
            line_end += 1;
        }
        let content_end = if line_end > line_start
            && line_end < units.len()
            && units[line_end - 1] == 0x0D
        {
            line_end - 1
        } else {
            line_end
        };
        if (content_end - line_start) as i64 > max_line_length {
            let head = code_unit_slice(value, copied_up_to, line_start);
            let truncated = strings::truncate(
                &code_unit_slice(value, line_start, content_end),
                max_line_length.max(0) as usize,
                suffix,
            );
            result.push_str(&head);
            result.push_str(&truncated);
            copied_up_to = content_end;
            has_result = true;
        }
        line_start = line_end + 1;
    }
    if !has_result {
        value.to_string()
    } else {
        result.push_str(&code_unit_slice(value, copied_up_to, units.len()));
        result
    }
}

pub fn uppercase_first_letter(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

pub fn fuzzy_contains(target: &str, query: &str) -> bool {
    if target.is_empty() || query.is_empty() {
        return false;
    }
    let target_lower = target.to_lowercase();
    let query_lower = query.to_lowercase();
    let mut last_index = -1i64;
    for ch in query_lower.chars() {
        let start = (last_index + 1).max(0) as usize;
        let found = target_lower[start..].find(ch);
        match found {
            Some(off) => last_index = (start + off) as i64,
            None => return false,
        }
    }
    true
}

pub fn contains_uppercase_character(target: &str, ignore_escaped_chars: bool) -> bool {
    if target.is_empty() {
        return false;
    }
    let cleaned = if ignore_escaped_chars {
        static ESCAPED: OnceLock<Regex> = OnceLock::new();
        let re = ESCAPED.get_or_init(|| Regex::new(r"\\.").unwrap());
        re.replace_all(target, "").into_owned()
    } else {
        target.to_string()
    };
    cleaned.to_lowercase() != cleaned
}

pub fn contains_unusual_line_terminators(s: &str) -> bool {
    s.contains('\u{2028}') || s.contains('\u{2029}')
}

pub fn equals_ignore_case_opt(a: Option<&str>, b: Option<&str>, ignore_case: bool) -> bool {
    if a == b {
        return true;
    }
    if !ignore_case {
        return false;
    }
    match (a, b) {
        (Some(a), Some(b)) => strings::equals_ignore_case(a, b),
        _ => false,
    }
}

// ===== base/common/path.ts / extpath.ts =====

pub fn is_path_separator(code: i64) -> bool {
    code == 47 || code == 92
}

pub fn is_posix_path_separator(code: i64) -> bool {
    code == 47
}

pub fn is_windows_device_root(code: i64) -> bool {
    is_upper_ascii_letter(code) || is_lower_ascii_letter(code)
}

pub fn format_ext(ext: &str) -> String {
    if ext.is_empty() {
        String::new()
    } else if ext.starts_with('.') {
        ext.to_string()
    } else {
        format!(".{ext}")
    }
}

pub fn to_slashes(os_path: &str) -> String {
    os_path.replace('\\', "/")
}

pub fn to_posix_path(os_path: &str) -> String {
    let mut path = if !os_path.contains('/') {
        to_slashes(os_path)
    } else {
        os_path.to_string()
    };
    static DRIVE: OnceLock<Regex> = OnceLock::new();
    let drive_re = DRIVE.get_or_init(|| Regex::new(r"^[a-zA-Z]:(/|$)").unwrap());
    if drive_re.is_match(&path) {
        path.insert(0, '/');
    }
    path
}

pub fn is_windows_drive_letter(char0: i64) -> bool {
    is_upper_ascii_letter(char0) || is_lower_ascii_letter(char0)
}

pub fn has_drive_letter(path: &str, is_windows: bool) -> bool {
    if !is_windows {
        return false;
    }
    let units = utf16_units(path);
    units.len() >= 2 && is_windows_drive_letter(units[0] as i64) && units[1] == 58
}

pub fn is_unc(path: &str) -> bool {
    let units = utf16_units(path);
    if units.len() < 5 || units[0] != 92 || units[1] != 92 {
        return false;
    }
    let mut pos = 2usize;
    while pos < units.len() && units[pos] != 92 {
        pos += 1;
    }
    if pos == 2 || pos + 1 >= units.len() || units[pos + 1] == 92 {
        return false;
    }
    true
}

pub fn is_valid_basename(name: &str, is_windows: bool) -> bool {
    if name.is_empty() || name.trim().is_empty() {
        return false;
    }
    if is_windows {
        static INVALID_CHARS: OnceLock<Regex> = OnceLock::new();
        static FORBIDDEN_NAMES: OnceLock<Regex> = OnceLock::new();
        let invalid = INVALID_CHARS.get_or_init(|| Regex::new(r#"[\\/:*?"<>|]"#).unwrap());
        let forbidden = FORBIDDEN_NAMES.get_or_init(|| {
            Regex::new(r"(?i)^(con|prn|aux|clock\$|nul|lpt[0-9]|com[0-9])(\.(.*?))?$").unwrap()
        });
        if invalid.is_match(name) || forbidden.is_match(name) {
            return false;
        }
        if name.ends_with('.') || name.trim() != name {
            return false;
        }
    } else if name.contains('/') {
        return false;
    }
    if name == "." || name == ".." || name.chars().count() > 255 {
        return false;
    }
    true
}

// ===== base/common/uri.ts =====

pub fn encode_uri_component_minimal(path: &str) -> String {
    let pos = path.find(['?', '#']);
    match pos {
        None => path.to_string(),
        Some(pos) => {
            let mut out = String::with_capacity(path.len() + 4);
            out.push_str(&path[..pos]);
            for ch in path[pos..].chars() {
                match ch {
                    '#' => out.push_str("%23"),
                    '?' => out.push_str("%3F"),
                    _ => out.push(ch),
                }
            }
            out
        }
    }
}

fn decode_uri_component_full(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let hi = (bytes[i + 1] as char).to_digit(16)?;
            let lo = (bytes[i + 2] as char).to_digit(16)?;
            out.push(((hi << 4) | lo) as u8);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

pub fn decode_uri_component_graceful(s: &str) -> String {
    if let Some(decoded) = decode_uri_component_full(s) {
        return decoded;
    }
    let units = utf16_units(s);
    if units.len() <= 3 {
        return s.to_string();
    }
    let head = code_unit_slice(s, 0, 3);
    let tail = code_unit_slice(s, 3, units.len());
    format!("{head}{}", decode_uri_component_graceful(&tail))
}

pub fn percent_decode(s: &str) -> String {
    static ENCODED_HEX: OnceLock<Regex> = OnceLock::new();
    let re = ENCODED_HEX.get_or_init(|| Regex::new(r"(%[0-9A-Za-z][0-9A-Za-z])+").unwrap());
    if !re.is_match(s) {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut last = 0usize;
    for m in re.find_iter(s) {
        out.push_str(&s[last..m.start()]);
        out.push_str(&decode_uri_component_graceful(m.as_str()));
        last = m.end();
    }
    out.push_str(&s[last..]);
    out
}

// ===== base/common/hash.ts =====

pub fn number_hash(val: f64, initial_hash_val: i64) -> i32 {
    let base = (initial_hash_val.wrapping_shl(5) as i32).wrapping_sub(initial_hash_val as i32);
    base.wrapping_add(val as i32)
}

pub fn boolean_hash(b: bool, initial_hash_val: i64) -> i32 {
    number_hash(if b { 433.0 } else { 863.0 }, initial_hash_val)
}

pub fn string_hash(s: &str, hash_val: i64) -> i32 {
    let mut h = number_hash(149417.0, hash_val);
    for unit in utf16_units(s) {
        h = number_hash(unit as f64, h as i64);
    }
    h
}

pub fn left_rotate(value: i64, bits: i64, total_bits: Option<i64>) -> u32 {
    let total_bits = total_bits.unwrap_or(32);
    let delta = total_bits - bits;
    let mask = !((1i32.wrapping_shl(delta as u32)) - 1);
    let v = value as i32;
    let shifted = (v.wrapping_shl(bits as u32) as u32)
        | (((mask & v) as u32).wrapping_shr(delta as u32));
    shifted
}

// ===== base/common/platform.ts / color.ts =====

pub fn platform_to_string(platform: i32) -> String {
    match platform {
        0 => "Web",
        1 => "Mac",
        2 => "Linux",
        3 => "Windows",
        _ => "",
    }
    .to_string()
}

pub fn round_float(number: f64, decimal_points: i32) -> f64 {
    let decimal = 10f64.powi(decimal_points);
    (number * decimal + 0.5).floor() / decimal
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_helpers() {
        assert_eq!(html_attribute_encode_value("<a href=\"x\" & 'y'>"), "&lt;a href=&quot;x&quot; &amp; &apos;y&apos;&gt;");
        assert_eq!(compare_substring("abcd", "abcf", 0, None, 0, None), -1);
        assert_eq!(compare_substring_ignore_case("AbC", "aBd", 0, None, 0, None), -1);
        assert!(is_lower_ascii_letter(97));
        assert!(is_upper_ascii_letter(65));
        assert!(is_ascii_digit(57));
        assert!(is_high_surrogate(0xD83D));
        assert!(is_low_surrogate(0xDE00));
        assert_eq!(compute_code_point(0xD83D, 0xDE00), 0x1F600);
        assert!(starts_with_utf8_bom("\u{feff}abc"));
        assert_eq!(strip_utf8_bom("\u{feff}abc"), "abc");
        assert_eq!(uppercase_first_letter("hello"), "Hello");
        assert!(fuzzy_contains("Hello World", "hwo"));
        assert!(!fuzzy_contains("Hello", "xyz"));
        assert!(contains_uppercase_character("Hello", false));
        assert!(!contains_uppercase_character("\\H", true));
        assert!(contains_unusual_line_terminators("a\u{2028}b"));
        assert!(equals_ignore_case_opt(Some("AbC"), Some("aBc"), true));
    }

    #[test]
    fn truncate_helpers() {
        assert_eq!(truncate_middle("abcdefghij", 6, "…"), "ab…hij");
        assert_eq!(truncate_long_lines("abc\ndefghij\nkl", 5, "…"), "abc\ndefgh…\nkl");
    }

    #[test]
    fn path_helpers() {
        assert!(is_path_separator(92));
        assert!(is_posix_path_separator(47));
        assert!(is_windows_device_root(90));
        assert_eq!(format_ext("ts"), ".ts");
        assert_eq!(format_ext(".ts"), ".ts");
        assert_eq!(format_ext(""), "");
        assert_eq!(to_slashes("a\\b\\c"), "a/b/c");
        assert_eq!(to_posix_path("C:\\Users\\me"), "/C:/Users/me");
        assert_eq!(to_posix_path("a\\b"), "a/b");
        assert!(has_drive_letter("C:\\a", true));
        assert!(!has_drive_letter("C:\\a", false));
        assert!(is_unc(r"\\server\share"));
        assert!(!is_unc(r"\\server"));
        assert!(is_valid_basename("file.txt", true));
        assert!(!is_valid_basename("CON", true));
        assert!(!is_valid_basename("a/b", false));
    }

    #[test]
    fn uri_helpers() {
        assert_eq!(encode_uri_component_minimal("a/b?c#d"), "a/b%3Fc%23d");
        assert_eq!(decode_uri_component_graceful("a%20b"), "a b");
        assert_eq!(decode_uri_component_graceful("%E0%A4%A"), "%E0%A4%A");
        assert_eq!(percent_decode("a%20b%E0%A4%A"), "a b%E0%A4%A");
    }

    #[test]
    fn hash_and_misc() {
        assert_eq!(number_hash(5.0, 0), 5);
        assert_eq!(boolean_hash(true, 0), 433);
        assert_eq!(string_hash("a", 0), 149417 * 31 + 97);
        assert_eq!(platform_to_string(3), "Windows");
        assert_eq!(round_float(-1.235, 2), -1.24);
        assert_eq!(round_float(-1.234, 2), -1.23);
    }
}
