//! Native N-API bindings for `vscode-core`.
//!
//! Loaded directly by the real VS Code Electron main process as a `.node`
//! addon, replacing the previous WASM glue with a native Rust shared library.
//! Every exported function delegates to the hand-ported `vscode-core` crate.

use napi::bindgen_prelude::Uint8Array;
use napi_derive::napi;
use serde_json::{json, Value};
use vscode_core::common::{
    char_code, config_variables, env, feature_helpers as fh, filters, glob, json_error_messages,
    jsonc, linked_text, numbers, objects, ports, range, severity, strings, types, uint, uuid,
};

#[napi(object)]
pub struct ParsedVariable {
    pub id: String,
    pub name: String,
    pub inner: String,
    pub arg: Option<String>,
    pub end: u32,
}

fn bytes16(bytes: Uint8Array) -> napi::Result<[u8; 16]> {
    let slice: &[u8] = &bytes;
    if slice.len() != 16 {
        return Err(napi::Error::from_reason("expected exactly 16 bytes"));
    }
    let mut out = [0u8; 16];
    out.copy_from_slice(slice);
    Ok(out)
}

#[napi(js_name = "coreInfo")]
pub fn core_info() -> String {
    "vscode-core-napi 0.1.0 (native Rust / N-API, vscode-core)".to_string()
}

#[napi(js_name = "isUUID")]
pub fn is_uuid(value: String) -> bool {
    uuid::is_uuid(&value)
}

#[napi(js_name = "generateUuid")]
pub fn generate_uuid(bytes: Uint8Array) -> napi::Result<String> {
    Ok(uuid::generate_uuid(bytes16(bytes)?))
}

#[napi(js_name = "formatUuid")]
pub fn format_uuid(bytes: Uint8Array) -> napi::Result<String> {
    Ok(uuid::format_uuid(&bytes16(bytes)?))
}

#[napi(js_name = "prefixedUuid")]
pub fn prefixed_uuid(namespace: String, uuid_value: String) -> String {
    uuid::prefixed_uuid(&namespace, &uuid_value)
}

#[napi(js_name = "clamp")]
pub fn clamp(value: f64, min: f64, max: f64) -> f64 {
    numbers::clamp(value, min, max)
}

#[napi(js_name = "formatTokenCount")]
pub fn format_token_count(count: f64) -> String {
    numbers::format_token_count(count)
}

#[napi(js_name = "rot")]
pub fn rot(index: i64, modulo: i64) -> napi::Result<i64> {
    if modulo == 0 {
        return Err(napi::Error::from_reason("modulo must not be 0"));
    }
    Ok(numbers::rot(index, modulo))
}

#[napi(js_name = "toUint8")]
pub fn to_uint8(value: f64) -> u32 {
    uint::to_uint8(value)
}

#[napi(js_name = "toUint32")]
pub fn to_uint32(value: f64) -> f64 {
    uint::to_uint32(value)
}

#[napi(js_name = "safeStringify")]
pub fn safe_stringify(value: Value) -> String {
    objects::safe_stringify(&value)
}

#[napi(js_name = "stableStringify")]
pub fn stable_stringify(value: Value) -> String {
    objects::stable_stringify(&value)
}

#[napi(js_name = "equals")]
pub fn equals(one: Value, other: Value) -> bool {
    objects::equals(&one, &other)
}

#[napi(js_name = "deepClone")]
pub fn deep_clone(value: Value) -> Value {
    objects::deep_clone(&value)
}

#[napi(js_name = "mixin")]
pub fn mixin(destination: Value, source: Value, overwrite: Option<bool>) -> Value {
    let mut destination = destination;
    objects::mixin(&mut destination, &source, overwrite.unwrap_or(true));
    destination
}

#[napi(js_name = "distinct")]
pub fn distinct(base: Value, target: Value) -> Value {
    objects::distinct(&base, &target)
}

#[napi(js_name = "getCaseInsensitive")]
pub fn get_case_insensitive(target: Value, key: String) -> Option<Value> {
    objects::get_case_insensitive(&target, &key)
}

#[napi(js_name = "isStringArray")]
pub fn is_string_array(value: Value) -> bool {
    types::is_string_array(&value)
}

#[napi(js_name = "isEmptyObject")]
pub fn is_empty_object(value: Value) -> bool {
    types::is_empty_object(&value)
}

// ===== Feature-level Rust integrations (terminal / extensions / editor config) =====

/// Terminal: redact secrets from environment maps before logging.
#[napi(js_name = "sanitizeEnvForLogging")]
pub fn sanitize_env_for_logging(env_value: Value) -> Value {
    env::sanitize_env_for_logging(&env_value)
}

/// Extensions / terminal: parse `.env` content into ordered `[key, value]` pairs.
#[napi(js_name = "parseEnvFile")]
pub fn parse_env_file(src: String) -> Vec<Vec<String>> {
    env::parse_env_file(&src)
        .into_iter()
        .map(|(k, v)| vec![k, v])
        .collect()
}

/// Editor / configuration: parse a `${...}` variable at `start`.
#[napi(js_name = "parseConfigurationVariable")]
pub fn parse_configuration_variable(value: String, start: u32) -> Option<ParsedVariable> {
    config_variables::parse_configuration_variable(&value, start as usize).map(|v| ParsedVariable {
        id: v.id,
        name: v.name,
        inner: v.inner,
        arg: v.arg,
        end: v.end as u32,
    })
}

// ===== Feature-level Rust implementations (non-UI core logic) =====

// --- base/common/jsonc.ts (settings / tasks / launch JSONC) ---

#[napi(js_name = "stripComments")]
pub fn strip_comments(content: String) -> String {
    jsonc::strip_comments(&content)
}

#[napi(js_name = "parseJsonc")]
pub fn parse_jsonc(content: String) -> napi::Result<Value> {
    jsonc::parse(&content).map_err(napi::Error::from_reason)
}

// --- base/common/strings.ts ---

#[napi(js_name = "isFalsyOrWhitespace")]
pub fn is_falsy_or_whitespace(value: Option<String>) -> bool {
    strings::is_falsy_or_whitespace(value.as_deref())
}

#[napi(js_name = "escapeRegExpCharacters")]
pub fn escape_reg_exp_characters(value: String) -> String {
    strings::escape_reg_exp_characters(&value)
}

#[napi(js_name = "escapeHtml")]
pub fn escape_html(value: String) -> String {
    strings::escape_html(&value)
}

#[napi(js_name = "strCount")]
pub fn str_count(value: String, substr: String) -> u32 {
    strings::count(&value, &substr) as u32
}

#[napi(js_name = "truncate")]
pub fn truncate(value: String, max_length: u32, suffix: String) -> String {
    strings::truncate(&value, max_length as usize, &suffix)
}

#[napi(js_name = "strTrim")]
pub fn str_trim(haystack: String, needle: String) -> String {
    strings::trim(&haystack, &needle)
}

#[napi(js_name = "ltrim")]
pub fn ltrim(haystack: String, needle: String) -> String {
    strings::ltrim(&haystack, &needle)
}

#[napi(js_name = "rtrim")]
pub fn rtrim(haystack: String, needle: String) -> String {
    strings::rtrim(&haystack, &needle)
}

#[napi(js_name = "convertSimple2RegExpPattern")]
pub fn convert_simple2_reg_exp_pattern(pattern: String) -> String {
    strings::convert_simple2_reg_exp_pattern(&pattern)
}

#[napi(js_name = "splitLines")]
pub fn split_lines(s: String) -> Vec<String> {
    strings::split_lines(&s)
}

#[napi(js_name = "splitLinesIncludeSeparators")]
pub fn split_lines_include_separators(s: String) -> Vec<String> {
    strings::split_lines_include_separators(&s)
}

#[napi(js_name = "firstNonWhitespaceIndex")]
pub fn first_non_whitespace_index(s: String) -> i32 {
    strings::first_non_whitespace_index(&s)
}

#[napi(js_name = "lastNonWhitespaceIndex")]
pub fn last_non_whitespace_index(s: String, start_index: Option<i32>) -> i32 {
    strings::last_non_whitespace_index(&s, start_index)
}

#[napi(js_name = "getLeadingWhitespace")]
pub fn get_leading_whitespace(s: String, start: u32, end: Option<u32>) -> String {
    strings::get_leading_whitespace(&s, start as usize, end.map(|v| v as usize))
}

#[napi(js_name = "getIndentationLength")]
pub fn get_indentation_length(s: String) -> u32 {
    strings::get_indentation_length(&s) as u32
}

#[napi(js_name = "strCompare")]
pub fn str_compare(a: String, b: String) -> i32 {
    strings::compare(&a, &b)
}

#[napi(js_name = "compareIgnoreCase")]
pub fn compare_ignore_case(a: String, b: String) -> i32 {
    strings::compare_ignore_case(&a, &b)
}

#[napi(js_name = "equalsIgnoreCase")]
pub fn equals_ignore_case(a: String, b: String) -> bool {
    strings::equals_ignore_case(&a, &b)
}

#[napi(js_name = "startsWithIgnoreCase")]
pub fn starts_with_ignore_case(s: String, candidate: String) -> bool {
    strings::starts_with_ignore_case(&s, &candidate)
}

#[napi(js_name = "endsWithIgnoreCase")]
pub fn ends_with_ignore_case(s: String, candidate: String) -> bool {
    strings::ends_with_ignore_case(&s, &candidate)
}

#[napi(js_name = "commonPrefixLength")]
pub fn common_prefix_length(a: String, b: String) -> u32 {
    strings::common_prefix_length(&a, &b) as u32
}

#[napi(js_name = "commonSuffixLength")]
pub fn common_suffix_length(a: String, b: String) -> u32 {
    strings::common_suffix_length(&a, &b) as u32
}

#[napi(js_name = "isBasicASCII")]
pub fn is_basic_ascii(s: String) -> bool {
    strings::is_basic_ascii(&s)
}

#[napi(js_name = "containsRTL")]
pub fn contains_rtl(s: String) -> bool {
    strings::contains_rtl(&s)
}

#[napi(js_name = "joinStrings")]
pub fn join_strings(items: Vec<Option<String>>, separator: String) -> String {
    strings::join_strings(&items, &separator)
}

#[napi(js_name = "formatString")]
pub fn format_string(template: String, args: Vec<Value>) -> String {
    strings::format(&template, &args)
}

// --- base/common/filters.ts (Quick Open / IntelliSense filtering) ---

#[napi(js_name = "matchesContiguousSubString")]
pub fn matches_contiguous_sub_string(word: String, target: String) -> Option<Vec<Vec<u32>>> {
    filters::matches_contiguous_sub_string(&word, &target)
        .map(|m| m.into_iter().map(|(a, b)| vec![a, b]).collect())
}

#[napi(js_name = "matchesSubString")]
pub fn matches_sub_string(word: String, target: String) -> Option<Vec<Vec<u32>>> {
    filters::matches_sub_string(&word, &target)
        .map(|m| m.into_iter().map(|(a, b)| vec![a, b]).collect())
}

#[napi(js_name = "matchesFuzzy")]
pub fn matches_fuzzy(word: String, target: String, separate: Option<bool>) -> Option<Vec<Vec<u32>>> {
    filters::matches_fuzzy(&word, &target, separate.unwrap_or(false))
        .map(|m| m.into_iter().map(|(a, b)| vec![a, b]).collect())
}

// --- base/common/glob.ts (file search / excludes) ---

#[napi(js_name = "parseGlob")]
pub fn parse_glob(pattern: String) -> String {
    glob::parse(&pattern)
}

#[napi(js_name = "matchGlob")]
pub fn match_glob(pattern: String, path: String, case_sensitive: Option<bool>) -> bool {
    glob::match_glob(&pattern, &path, case_sensitive.unwrap_or(true))
}

// --- base/common/linkedText.ts ---

#[napi(js_name = "parseLinkedText")]
pub fn parse_linked_text(text: String) -> Value {
    let lt = linked_text::parse_linked_text(&text);
    let nodes: Vec<Value> = lt.nodes.into_iter().map(|n| match n {
        linked_text::LinkedTextNode::Text(s) => json!({ "type": "text", "value": s }),
        linked_text::LinkedTextNode::Link(l) => json!({
            "type": "link",
            "label": l.label,
            "href": l.href,
            "title": l.title,
        }),
    }).collect();
    json!({ "nodes": nodes })
}

// --- base/common/jsonErrorMessages.ts ---

#[napi(js_name = "getParseErrorMessage")]
pub fn get_parse_error_message(code: u32) -> String {
    let parsed = match code {
        1 => json_error_messages::ParseErrorCode::InvalidSymbol,
        2 => json_error_messages::ParseErrorCode::InvalidNumberFormat,
        3 => json_error_messages::ParseErrorCode::PropertyNameExpected,
        4 => json_error_messages::ParseErrorCode::ValueExpected,
        5 => json_error_messages::ParseErrorCode::ColonExpected,
        6 => json_error_messages::ParseErrorCode::CommaExpected,
        7 => json_error_messages::ParseErrorCode::CloseBraceExpected,
        8 => json_error_messages::ParseErrorCode::CloseBracketExpected,
        9 => json_error_messages::ParseErrorCode::EndOfFileExpected,
        10 => json_error_messages::ParseErrorCode::InvalidCommentToken,
        11 => json_error_messages::ParseErrorCode::UnexpectedEndOfComment,
        12 => json_error_messages::ParseErrorCode::UnexpectedEndOfString,
        13 => json_error_messages::ParseErrorCode::UnexpectedEndOfNumber,
        14 => json_error_messages::ParseErrorCode::InvalidUnicode,
        15 => json_error_messages::ParseErrorCode::InvalidEscapeCharacter,
        _ => json_error_messages::ParseErrorCode::InvalidCharacter,
    };
    json_error_messages::get_parse_error_message(parsed).to_string()
}

// --- base/common/range.ts ---

#[napi(js_name = "rangeIntersect")]
pub fn range_intersect(one_start: i64, one_end: i64, other_start: i64, other_end: i64) -> Vec<i64> {
    let r = range::intersect(range::IRange::new(one_start, one_end), range::IRange::new(other_start, other_end));
    vec![r.start, r.end]
}

#[napi(js_name = "rangeIntersects")]
pub fn range_intersects(one_start: i64, one_end: i64, other_start: i64, other_end: i64) -> bool {
    range::intersects(range::IRange::new(one_start, one_end), range::IRange::new(other_start, other_end))
}

#[napi(js_name = "rangeIsEmpty")]
pub fn range_is_empty(start: i64, end: i64) -> bool {
    range::is_empty(range::IRange::new(start, end))
}

#[napi(js_name = "rangeRelativeComplement")]
pub fn range_relative_complement(one_start: i64, one_end: i64, other_start: i64, other_end: i64) -> Vec<Vec<i64>> {
    range::relative_complement(range::IRange::new(one_start, one_end), range::IRange::new(other_start, other_end))
        .into_iter().map(|r| vec![r.start, r.end]).collect()
}

// --- base/common/severity.ts ---

#[napi(js_name = "severityFromValue")]
pub fn severity_from_value(value: String) -> i32 {
    severity::Severity::from_value(&value) as i32
}

#[napi(js_name = "severityToString")]
pub fn severity_to_string(value: i32) -> String {
    let sev = match value {
        1 => severity::Severity::Info,
        2 => severity::Severity::Warning,
        3 => severity::Severity::Error,
        _ => severity::Severity::Ignore,
    };
    severity::Severity::as_str(sev).to_string()
}

// --- base/common/numbers, ports, types, objects ---

#[napi(js_name = "isPointWithinTriangle")]
pub fn is_point_within_triangle(
    x: f64, y: f64, ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64,
) -> bool {
    numbers::is_point_within_triangle(x, y, ax, ay, bx, by, cx, cy)
}

#[napi(js_name = "randomPort")]
pub fn random_port(random: f64) -> u32 {
    ports::random_port(random)
}

#[napi(js_name = "isString")]
pub fn is_string(value: Value) -> bool {
    types::is_string(&value)
}

#[napi(js_name = "isObject")]
pub fn is_object(value: Value) -> bool {
    types::is_object(&value)
}

#[napi(js_name = "isNumber")]
pub fn is_number(value: Value) -> bool {
    types::is_number(&value)
}

#[napi(js_name = "isBoolean")]
pub fn is_boolean(value: Value) -> bool {
    types::is_boolean(&value)
}

#[napi(js_name = "isIterable")]
pub fn is_iterable(value: Value) -> bool {
    types::is_iterable(&value)
}

#[napi(js_name = "deepFreeze")]
pub fn deep_freeze(value: Value) -> Value {
    objects::deep_freeze(value)
}

#[napi(js_name = "isTypedArrayValue")]
pub fn is_typed_array_value(value: Value) -> bool {
    objects::is_typed_array_value(&value)
}

#[napi(js_name = "charCodeAt")]
pub fn char_code_at(s: String, index: u32) -> u32 {
    s.encode_utf16().nth(index as usize).unwrap_or(char_code::NULL) as u32
}

// ===== Extended feature helpers (strings / path / URI / hash / platform / color) =====

// --- base/common/strings.ts (additional) ---

#[napi(js_name = "htmlAttributeEncodeValue")]
pub fn html_attribute_encode_value(value: String) -> String {
    fh::html_attribute_encode_value(&value)
}

#[napi(js_name = "compareSubstring")]
pub fn compare_substring(
    a: String, b: String, a_start: i64, a_end: Option<i64>, b_start: i64, b_end: Option<i64>,
) -> i32 {
    fh::compare_substring(&a, &b, a_start, a_end, b_start, b_end)
}

#[napi(js_name = "compareSubstringIgnoreCase")]
pub fn compare_substring_ignore_case(
    a: String, b: String, a_start: i64, a_end: Option<i64>, b_start: i64, b_end: Option<i64>,
) -> i32 {
    fh::compare_substring_ignore_case(&a, &b, a_start, a_end, b_start, b_end)
}

#[napi(js_name = "isLowerAsciiLetter")]
pub fn is_lower_ascii_letter(code: i64) -> bool {
    fh::is_lower_ascii_letter(code)
}

#[napi(js_name = "isUpperAsciiLetter")]
pub fn is_upper_ascii_letter(code: i64) -> bool {
    fh::is_upper_ascii_letter(code)
}

#[napi(js_name = "isAsciiDigit")]
pub fn is_ascii_digit(code: i64) -> bool {
    fh::is_ascii_digit(code)
}

#[napi(js_name = "isHighSurrogate")]
pub fn is_high_surrogate(code: i64) -> bool {
    fh::is_high_surrogate(code)
}

#[napi(js_name = "isLowSurrogate")]
pub fn is_low_surrogate(code: i64) -> bool {
    fh::is_low_surrogate(code)
}

#[napi(js_name = "computeCodePoint")]
pub fn compute_code_point(high_surrogate: i64, low_surrogate: i64) -> i32 {
    fh::compute_code_point(high_surrogate, low_surrogate)
}

#[napi(js_name = "startsWithUTF8BOM")]
pub fn starts_with_utf8_bom(s: String) -> bool {
    fh::starts_with_utf8_bom(&s)
}

#[napi(js_name = "stripUTF8BOM")]
pub fn strip_utf8_bom(s: String) -> String {
    fh::strip_utf8_bom(&s)
}

#[napi(js_name = "truncateMiddle")]
pub fn truncate_middle(value: String, max_length: i64, suffix: String) -> String {
    fh::truncate_middle(&value, max_length, &suffix)
}

#[napi(js_name = "truncateLongLines")]
pub fn truncate_long_lines(value: String, max_line_length: i64, suffix: String) -> String {
    fh::truncate_long_lines(&value, max_line_length, &suffix)
}

#[napi(js_name = "uppercaseFirstLetter")]
pub fn uppercase_first_letter(s: String) -> String {
    fh::uppercase_first_letter(&s)
}

#[napi(js_name = "fuzzyContains")]
pub fn fuzzy_contains(target: String, query: String) -> bool {
    fh::fuzzy_contains(&target, &query)
}

#[napi(js_name = "containsUppercaseCharacter")]
pub fn contains_uppercase_character(target: String, ignore_escaped_chars: bool) -> bool {
    fh::contains_uppercase_character(&target, ignore_escaped_chars)
}

#[napi(js_name = "containsUnusualLineTerminators")]
pub fn contains_unusual_line_terminators(s: String) -> bool {
    fh::contains_unusual_line_terminators(&s)
}

#[napi(js_name = "strEqualsIgnoreCase")]
pub fn str_equals_ignore_case(a: Option<String>, b: Option<String>, ignore_case: bool) -> bool {
    fh::equals_ignore_case_opt(a.as_deref(), b.as_deref(), ignore_case)
}

// --- base/common/path.ts & extpath.ts ---

#[napi(js_name = "pathIsPathSeparator")]
pub fn path_is_path_separator(code: i64) -> bool {
    fh::is_path_separator(code)
}

#[napi(js_name = "pathIsPosixPathSeparator")]
pub fn path_is_posix_path_separator(code: i64) -> bool {
    fh::is_posix_path_separator(code)
}

#[napi(js_name = "pathIsWindowsDeviceRoot")]
pub fn path_is_windows_device_root(code: i64) -> bool {
    fh::is_windows_device_root(code)
}

#[napi(js_name = "pathFormatExt")]
pub fn path_format_ext(ext: String) -> String {
    fh::format_ext(&ext)
}

#[napi(js_name = "toSlashes")]
pub fn to_slashes(os_path: String) -> String {
    fh::to_slashes(&os_path)
}

#[napi(js_name = "toPosixPath")]
pub fn to_posix_path(os_path: String) -> String {
    fh::to_posix_path(&os_path)
}

#[napi(js_name = "isWindowsDriveLetter")]
pub fn is_windows_drive_letter(char0: i64) -> bool {
    fh::is_windows_drive_letter(char0)
}

#[napi(js_name = "hasDriveLetter")]
pub fn has_drive_letter(path: String, is_windows: bool) -> bool {
    fh::has_drive_letter(&path, is_windows)
}

#[napi(js_name = "isUNC")]
pub fn is_unc(path: String) -> bool {
    fh::is_unc(&path)
}

#[napi(js_name = "isValidBasename")]
pub fn is_valid_basename(name: String, is_windows: bool) -> bool {
    fh::is_valid_basename(&name, is_windows)
}

#[napi(js_name = "extpathIsEqual")]
pub fn extpath_is_equal(path_a: String, path_b: String, ignore_case: bool) -> bool {
    fh::equals_ignore_case_opt(Some(&path_a), Some(&path_b), ignore_case)
}

// --- base/common/uri.ts ---

#[napi(js_name = "encodeURIComponentMinimal")]
pub fn encode_uri_component_minimal(path: String) -> String {
    fh::encode_uri_component_minimal(&path)
}

#[napi(js_name = "decodeURIComponentGraceful")]
pub fn decode_uri_component_graceful(s: String) -> String {
    fh::decode_uri_component_graceful(&s)
}

#[napi(js_name = "percentDecode")]
pub fn percent_decode(s: String) -> String {
    fh::percent_decode(&s)
}

// --- base/common/hash.ts ---

#[napi(js_name = "numberHash")]
pub fn number_hash(val: f64, initial_hash_val: i64) -> i32 {
    fh::number_hash(val, initial_hash_val)
}

#[napi(js_name = "booleanHash")]
pub fn boolean_hash(b: bool, initial_hash_val: i64) -> i32 {
    fh::boolean_hash(b, initial_hash_val)
}

#[napi(js_name = "stringHash")]
pub fn string_hash(s: String, hash_val: i64) -> i32 {
    fh::string_hash(&s, hash_val)
}

#[napi(js_name = "leftRotate")]
pub fn left_rotate(value: i64, bits: i64, total_bits: Option<i64>) -> u32 {
    fh::left_rotate(value, bits, total_bits)
}

// --- base/common/platform.ts & color.ts ---

#[napi(js_name = "platformToString")]
pub fn platform_to_string(platform: i32) -> String {
    fh::platform_to_string(platform)
}

#[napi(js_name = "roundFloat")]
pub fn round_float(number: f64, decimal_points: i32) -> f64 {
    fh::round_float(number, decimal_points)
}
