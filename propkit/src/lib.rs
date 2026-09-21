//! Reusable proptest strategies for numeric, recursive, slice, and feature-gated domains.

// propkit -- reusable proptest property suites
// Ported from Hypothesis (hypothesis-python/tests/cover + nocover)
//
// Copyright 2026 Joseph O'Brien
// SPDX-License-Identifier: MIT OR Apache-2.0

#[cfg(feature = "strategies")]
pub mod strategies;
