//! Lazily compiled regexes shared by regex-generation property tests.

// propkit::strategies::regex_props — compiled regex helpers
//
// Copyright 2026 Joseph O'Brien
// SPDX-License-Identifier: MIT OR Apache-2.0

use regex::Regex;
use std::sync::OnceLock;

/// Returns the anchored regex for one or more ASCII digits.
pub fn re_digits() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[0-9]+$").unwrap())
}

/// Returns the anchored regex for one or more Unicode word characters.
pub fn re_word() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\w+$").unwrap())
}

/// Returns the anchored regex for exactly eight hexadecimal digits.
pub fn re_hex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[0-9a-fA-F]{8}$").unwrap())
}

/// Returns the anchored regex used for generated lowercase email-like strings.
pub fn re_email() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[a-z]{1,10}@[a-z]{1,10}\.[a-z]{2,4}$").unwrap())
}

/// Returns the anchored regex for four dot-separated one-to-three-digit groups.
pub fn re_ipv4() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}$").unwrap())
}
