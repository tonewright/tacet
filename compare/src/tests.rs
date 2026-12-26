// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

use oxidd::Function;
use tacet::Compare;

use super::*;

fn functions<E: Engine>(engine: &E, work: &impl Work) -> Vec<E::F> {
    match work.prepare(engine)() {
        Answer::Functions(each) => each,
        Answer::Count(count) => panic!("{count}"),
    }
}

/// Both hold the one least diagram in the same order, OxiDD with a node for each of two leaves.
fn as_large(work: &impl Work) {
    let engine = oxi(work.shape(), 1 << 14, 1, Asked::AsGiven);
    let (tacet, oxidd) = (functions(&Tacet, work), functions(&engine, work));
    assert!(!tacet.is_empty() && tacet.iter().zip(&oxidd).all(|(tacet, oxidd)| tacet.size() > 1 && tacet.size() + 2 == oxidd.node_count()));
}

#[test]
fn on_true_or_false_variables_both_make_the_same_diagram() {
    as_large(&Queens(5));
    as_large(&Clauses { count: 40, variables: 16 });
    as_large(&Large(6));
    as_large(&Forget(6));
}

#[test]
fn six_queens_stand_in_four_ways() {
    let engine = oxi(Queens(6).shape(), 1 << 14, 1, Asked::AsGiven);
    assert_eq!(functions(&engine, &Queens(6))[0].node_count(), functions(&Tacet, &Queens(6))[0].size() + 2);
    assert_eq!(functions(&Tacet, &Queens(6))[0].cubes(|&on| on).len(), 4);
}

#[test]
fn a_number_in_bits_compares_as_a_number() {
    let shape = Shape { variables: 2, bits: 3 };
    let engine = oxi(shape, 1 << 10, 1, Asked::AsGiven);
    for compare in [Compare::Eq, Compare::Ne, Compare::Lt, Compare::Le, Compare::Gt, Compare::Ge] {
        for (value, state) in (1..7).flat_map(|value| (0..8).map(move |state| (value, state))) {
            let made = engine.compare(1, compare, value);
            assert_eq!(engine.asked(&[made], &[engine.state(&[0, state])]).next(), Some(compare.holds(state, value)), "{state} {compare:?} {value}");
        }
    }
}

#[test]
fn both_answer_alike_at_every_state() {
    fn all<E: Engine>(engine: &E, shape: Shape) -> (Vec<bool>, usize) {
        let made: Vec<E::F> = functions(engine, &Join(Rules { count: 40, least: 2, shape })).into_iter().chain(functions(engine, &Anywhere(Rules { count: 5, least: 2, shape }))).collect();
        let every: Vec<E::State> = (0..4096).map(|n| engine.state(&[n & 7, n >> 3 & 7, n >> 6 & 7, n >> 9])).collect();
        (engine.asked(&made, &every).collect(), engine.overlaps(&made, 0..made.len()))
    }
    let shape = Shape { variables: 4, bits: 3 };
    let (held, overlaps) = all(&Tacet, shape);
    assert!(held.contains(&true) && held.contains(&false) && overlaps > 0 && overlaps < 45 * 44 / 2, "{overlaps}");
    for asked in [Asked::AsGiven, Asked::ByHand] {
        assert_eq!((held.clone(), overlaps), all(&oxi(shape, 1 << 10, 1, asked), shape));
    }
}
