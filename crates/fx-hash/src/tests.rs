// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::hash::BuildHasher;

use super::*;

#[test]
fn names_that_differ_only_in_later_bytes_fill_a_map_s_low_bits() {
    let fx = FxBuild::default();
    let low: FxSet<u64> = (0..4096).map(|i| fx.hash_one(format!("key{i}")) & 4095).collect();
    assert!(low.len() > 2048, "{} of 4096 buckets", low.len());
}
