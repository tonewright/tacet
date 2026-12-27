// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Checks this repository against the rules of CLAUDE.md that a machine can check.

use metronome::{crates, docs, sources, tonewright, Check};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

#[test]
fn the_repository_holds_its_rules() {
    Check::new(ROOT, "tools/checks")
        .rule(crates::order(&["crates/fx-hash", "crates/tacet"]))
        .rule(crates::named("", &["crates"]))
        .rule(crates::size(5_000))
        .rule(sources::size(500))
        .rule(sources::licence("MIT"))
        .rule(docs::size(24_000))
        .rule(docs::links())
        .rule(tonewright::indexed())
        .hold();
}
