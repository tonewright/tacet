// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::{Diagram, Values};
use super::{held, Cube};
use crate::{Compare, Condition, Term};

const VARIABLES: [&str; 3] = ["a", "b", "c"];
const COMPARES: [Compare; 6] = [Compare::Eq, Compare::Ne, Compare::Lt, Compare::Le, Compare::Gt, Compare::Ge];

struct Random(u64);

impl Random {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % 1_000_003) as usize
    }

    fn condition(&mut self) -> Condition {
        let clauses = (0..1 + self.next() % 3)
            .map(|_| (0..1 + self.next() % 3).map(|_| Term { variable: VARIABLES[self.next() % 3].to_string(), compare: COMPARES[self.next() % 6], value: (self.next() % 5) as i32 - 2 }).collect())
            .collect();
        Condition::from_clauses(clauses)
    }
}

fn union(cubes: &[Cube]) -> Diagram<bool> {
    cubes.iter().fold(Diagram::never(), |any, c| any.or(&held(c)))
}

fn wider(set: &Values) -> Vec<Values> {
    let mut out = Vec::new();
    for (from, to) in set.complement().ranges() {
        for v in [from, to.saturating_sub(1)] {
            if let Ok(v) = i32::try_from(v) {
                out.push(set.union(&Values::of([v])));
            }
        }
    }
    out
}

#[test]
fn a_cover_says_the_set_where_it_matters_and_no_cube_can_be_widened_or_dropped() {
    let mut r = Random(0x243f_6a88_85a3_08d3);
    for _ in 0..300 {
        let (on, care) = (r.condition().meaning().clone(), r.condition().meaning().or(r.condition().meaning()));
        let cubes = on.cover(&care);
        let said = union(&cubes);
        assert!(said.apply(&on, |a, b| a != b).and(&care).is_never());
        let forbidden = care.and(&on.not());
        for (at, cube) in cubes.iter().enumerate() {
            for (k, (_, set)) in cube.iter().enumerate() {
                for more in wider(set) {
                    let mut grown = cube.clone();
                    grown[k].1 = more;
                    assert!(!held(&grown).and(&forbidden).is_never(), "{cube:?} widens");
                }
            }
            let rest: Vec<Cube> = cubes.iter().enumerate().filter(|(i, _)| *i != at).map(|(_, c)| c.clone()).collect();
            assert!(!held(cube).and(&on).and(&care).and(&union(&rest).not()).is_never(), "{cube:?} is redundant");
        }
    }
}

#[test]
fn one_meaning_built_two_ways_has_one_cover() {
    let a = Condition::from_clauses(vec![vec![Term { variable: "hat".into(), compare: Compare::Eq, value: 1 }], vec![Term { variable: "HAIR".into(), compare: Compare::Lt, value: 2 }, Term { variable: "hat".into(), compare: Compare::Ne, value: 1 }]]);
    let b = Condition::from_clauses(vec![vec![Term { variable: "hair".into(), compare: Compare::Le, value: 1 }], vec![Term { variable: "Hat".into(), compare: Compare::Eq, value: 1 }]]);
    assert_eq!(a.meaning().cover(&Diagram::always()), b.meaning().cover(&Diagram::always()));
    assert_eq!(a.meaning().cover(&Diagram::always()).len(), 2);
}

#[test]
fn a_cover_of_many_independent_alternatives_is_one_cube_each_however_many_paths_the_diagram_has() {
    let pair = |i: usize, side: &str| Term { variable: format!("p{i:02}{side}"), compare: Compare::Eq, value: 1 };
    let any = Condition::from_clauses((0..24).map(|i| vec![pair(i, "a"), pair(i, "b")]).collect());
    let cubes = any.meaning().cover(&Diagram::always());
    assert_eq!(cubes.len(), 24);
    assert_eq!((any.meaning().covered_within(23), any.meaning().covered_within(24)), (false, true));
    assert_eq!([(1 << 24) - 2, (1 << 24) - 1].map(|most| any.meaning().cubes_within(most)), [false, true]);
    assert!(cubes.iter().all(|cube| cube.len() == 2));
}

#[test]
fn a_cover_of_one_variable_choosing_among_many_toggles_is_one_cube_each_however_many_sets_of_them_can_hold() {
    let chosen = |i: usize| vec![Term { variable: "a".into(), compare: Compare::Eq, value: i as i32 }, Term { variable: format!("b{i:02}"), compare: Compare::Eq, value: 1 }];
    let any = Condition::from_clauses((0..20).map(chosen).collect());
    let cubes = any.meaning().cover(&Diagram::always());
    assert_eq!(cubes.len(), 20);
    assert_eq!(Diagram::any_of(&cubes), *any.meaning());
}
