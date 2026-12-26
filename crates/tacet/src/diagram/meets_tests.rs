// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::tests::{eq, Random, VARIABLES};
use super::{of_clauses, Together};
use crate::{Diagram, Reach};

#[test]
fn many_conditions_asked_in_pairs_meet_where_the_two_alone_do_however_many_numbers_they_are_told_apart_by() {
    let mut r = Random(0x2545_f491_4f6c_dd1d);
    let mut all: Vec<Diagram<bool>> = (0..60).map(|_| of_clauses(r.condition().clauses())).collect();
    all.extend((0..80).map(|value| eq("a", value).and(&eq("b", value % 3))));
    all.extend([Diagram::always(), Diagram::never()]);
    let together = Together::of(all.iter().collect());
    for (a, first) in all.iter().enumerate() {
        for (b, second) in all.iter().enumerate() {
            assert_eq!(together.meet(a, b), first.meets(second), "{first:?} and {second:?}");
        }
    }
}

#[test]
fn a_condition_is_never_reached_where_no_values_the_variables_are_held_to_reach_it() {
    let mut r = Random(0x9e37_79b9_7f4a_7c15);
    for _ in 0..300 {
        let held = [vec![r.value(), r.value()], vec![r.value()]];
        let reach = Reach::new(VARIABLES.into_iter().map(str::to_uppercase).zip(held.clone()));
        let within = VARIABLES.iter().zip(&held).fold(Diagram::always(), |all, (name, values)| all.and(&values.iter().fold(Diagram::never(), |any, &value| any.or(&eq(name, value)))));
        assert_eq!(reach.over(["A", "b", "c"]), within);
        let d = of_clauses(r.condition().clauses());
        assert_eq!(reach.never(&d), d.and(&within).is_never(), "{d:?} within {held:?}");
    }
}

#[test]
fn two_that_differ_in_every_part_meet_only_where_one_state_is_added_however_many_parts_there_are() {
    let names: Vec<String> = (0..16).map(|i| format!("v{i:02}")).collect();
    let even = names.iter().fold(Diagram::always(), |even, name| even.apply(&eq(name, 1), |a, b| a ^ b));
    let every = names.iter().fold(Diagram::always(), |all, name| all.and(&eq(name, 1)));
    let odd = even.not();
    assert_eq!((even.meets(&odd), even.meets(&odd.or(&every)), odd.meets(&even.or(&every.not()))), (false, true, true));
}
