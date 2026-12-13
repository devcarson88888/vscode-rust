// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/severity.ts (VS Code 1.150).
// `strings.equalsIgnoreCase` on the ASCII literals below is equivalent to
// Rust's `str::eq_ignore_ascii_case`, so no separate strings port is needed.

/// Port of the `Severity` enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Severity {
    Ignore = 0,
    Info = 1,
    Warning = 2,
    Error = 3,
}

impl Severity {
    const ERROR: &'static str = "error";
    const WARNING: &'static str = "warning";
    const WARN: &'static str = "warn";
    const INFO: &'static str = "info";
    const IGNORE: &'static str = "ignore";

    /// Parses 'error', 'warning', 'warn', 'info' in all casings,
    /// falling back to `Ignore`.
    pub fn from_value(value: &str) -> Severity {
        if value.is_empty() {
            return Severity::Ignore;
        }
        if value.eq_ignore_ascii_case(Self::ERROR) {
            return Severity::Error;
        }
        if value.eq_ignore_ascii_case(Self::WARNING) || value.eq_ignore_ascii_case(Self::WARN) {
            return Severity::Warning;
        }
        if value.eq_ignore_ascii_case(Self::INFO) {
            return Severity::Info;
        }
        Severity::Ignore
    }

    /// Port of `Severity.toString`.
    pub fn as_str(severity: Severity) -> &'static str {
        match severity {
            Severity::Error => Self::ERROR,
            Severity::Warning => Self::WARNING,
            Severity::Info => Self::INFO,
            _ => Self::IGNORE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_values() {
        assert_eq!(Severity::from_value("ERROR"), Severity::Error);
        assert_eq!(Severity::from_value("Warning"), Severity::Warning);
        assert_eq!(Severity::from_value("wArN"), Severity::Warning);
        assert_eq!(Severity::from_value("Info"), Severity::Info);
        assert_eq!(Severity::from_value(""), Severity::Ignore);
        assert_eq!(Severity::from_value("bogus"), Severity::Ignore);
    }

    #[test]
    fn to_string_roundtrip() {
        assert_eq!(Severity::as_str(Severity::Error), "error");
        assert_eq!(Severity::as_str(Severity::Warning), "warning");
        assert_eq!(Severity::as_str(Severity::Info), "info");
        assert_eq!(Severity::as_str(Severity::Ignore), "ignore");
    }
}
