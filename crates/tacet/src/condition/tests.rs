// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::Values;

fn clauses(condition: &Condition) -> Vec<Vec<(&str, Compare, i32)>> {
    condition.clauses().iter().map(|c| c.iter().map(|t| (t.variable.as_str(), t.compare, t.value)).collect()).collect()
}

fn state(pairs: &[(&str, i32)]) -> BTreeMap<String, i32> {
    pairs.iter().map(|(k, v)| ((*k).into(), *v)).collect()
}

fn term(variable: &str, compare: Compare, value: i32) -> Condition {
    Condition::term(variable, compare, value)
}

pub(super) fn eq(variable: &str, value: i32) -> Condition {
    term(variable, Compare::Eq, value)
}

#[test]
fn one_empty_clause_is_true_and_no_clauses_is_false() {
    assert!(Condition::always().is_always());
    assert!(!Condition::always().is_never());
    assert!(Condition::never().is_never());
    assert!(!Condition::never().is_always());
}

#[test]
fn an_equality_makes_a_different_inequality_redundant() {
    let simplified = eq("top", 1).and(&term("top", Compare::Ne, 0));
    assert_eq!(clauses(&simplified), [[("top", Compare::Eq, 1)]]);
}

#[test]
fn a_clause_that_contradicts_itself_is_dropped() {
    assert!(eq("top", 1).and(&eq("top", 2)).is_never());
    assert!(eq("top", 1).and(&term("top", Compare::Ne, 1)).is_never());
}

#[test]
fn a_duplicate_term_is_not_kept_twice() {
    assert_eq!(clauses(&eq("top", 1).and(&eq("top", 1))), [[("top", Compare::Eq, 1)]]);
}

#[test]
fn anded_with_always_is_unchanged_and_with_never_is_never() {
    let top = eq("top", 1);
    assert_eq!(clauses(&top.and(&Condition::always())), clauses(&top));
    assert!(top.and(&Condition::never()).is_never());
    assert_eq!(clauses(&top.or(&Condition::never())), clauses(&top));
    assert!(top.or(&Condition::always()).is_always());
}

#[test]
fn the_variables_are_reported_once_each_in_order() {
    let condition = eq("top", 1).and(&eq("shoe", 2).or(&eq("shoe", 3))).and(&term("scarf", Compare::Ne, 0));
    assert_eq!(condition.variables(), ["scarf", "shoe", "top"]);
    assert!(Condition::always().variables().is_empty());
}

#[test]
fn a_clause_asking_for_less_absorbs_one_asking_for_more() {
    let wide = eq("a", 0).and(&eq("b", 1));
    let narrow = eq("a", 0);
    assert_eq!(clauses(&narrow.or(&wide)), [[("a", Compare::Eq, 0)]]);
    assert_eq!(clauses(&wide.or(&narrow)), [[("a", Compare::Eq, 0)]]);
}

#[test]
fn absorbing_never_changes_which_states_hold() {
    let left = eq("a", 0).or(&eq("b", 1));
    let right = eq("a", 0).and(&eq("b", 1)).or(&eq("c", 2));
    let both = left.and(&right);
    for a in 0..3 {
        for b in 0..3 {
            for c in 0..3 {
                let at = state(&[("a", a), ("b", b), ("c", c)]);
                assert_eq!(both.holds(&at), left.holds(&at) && right.holds(&at), "a {a} b {b} c {c}");
                assert_eq!(left.or(&right).holds(&at), left.holds(&at) || right.holds(&at), "a {a} b {b} c {c}");
            }
        }
    }
}

#[test]
fn an_order_no_value_satisfies_contradicts_like_two_values_do_whatever_the_names_case() {
    assert!(term("x", Compare::Gt, 2).and(&term("x", Compare::Lt, 1)).is_never());
    assert!(eq("Hair", 1).and(&eq("hair", 2)).is_never());
    let raw = Condition::from_clauses(vec![vec![Term { variable: "x".into(), compare: Compare::Ge, value: 1 }, Term { variable: "x".into(), compare: Compare::Le, value: 1 }, Term { variable: "x".into(), compare: Compare::Ne, value: 1 }]]);
    assert!(raw.is_never());
    assert!(eq("x", 2).and(&term("x", Compare::Gt, 1).not()).is_never());
}

#[test]
fn clauses_that_leave_no_value_out_between_them_are_always() {
    assert!(term("x", Compare::Lt, 3).or(&term("x", Compare::Ge, 3)).is_always());
    assert!(eq("top", 0).or(&term("top", Compare::Ne, 0)).is_always());
    assert!(!eq("top", 0).or(&eq("top", 1)).is_always());
}

#[test]
fn a_meaning_is_spelled_as_a_cover_no_term_or_clause_of_which_can_be_dropped() {
    let underwear = Condition::term("underwear", Compare::Eq, 0);
    let legs = Condition::term("legs", Compare::Lt, 3);
    let thighs = Condition::term("thighstrap", Compare::Eq, 0);
    let either = underwear.or(&legs).or(&thighs);
    let spelled = Condition::of(either.meaning());
    assert_eq!(spelled, either);
    let mut clauses: Vec<Vec<Term>> = spelled.clauses().to_vec();
    clauses.sort_by(|a, b| a[0].variable.cmp(&b[0].variable));
    assert_eq!(clauses, [legs.clauses()[0].clone(), thighs.clauses()[0].clone(), underwear.clauses()[0].clone()]);
}

#[test]
fn a_condition_made_from_a_meaning_combines_by_meaning_after_it_is_read() {
    let x = Condition::of(eq("x", 1).meaning());
    let y = term("x", Compare::Ne, 1);
    let unread = x.or(&y).clauses().to_vec();
    let _ = format!("{x:?}");
    assert_eq!(x.or(&y).clauses(), unread);
    let pairs = Condition::from_clauses((0..13).map(|i| vec![Term { variable: format!("p{i}a"), compare: Compare::Eq, value: 1 }, Term { variable: format!("p{i}b"), compare: Compare::Eq, value: 1 }]).collect());
    let either = Condition::of(pairs.meaning());
    let _ = either.clauses();
    assert_eq!(either.not(), Condition::of(&pairs.meaning().not()));
    assert_eq!(pairs.not(), Condition::of(&pairs.meaning().not()));
}

#[test]
fn within_a_care_a_condition_is_written_in_the_fewest_variables_that_say_it() {
    let is = |variable: &str, compare: Compare, value: i32| Diagram::compare(variable, compare, value);
    let reach = Diagram::within("hair", &Values::of([0, 1, 2])).and(&Diagram::within("hat", &Values::of([0, 1])));
    let care = reach.and(&is("hat", Compare::Eq, 1));
    let wanted = is("hair", Compare::Ne, 1).and(&is("hat", Compare::Eq, 1));
    assert_eq!(Condition::within(&wanted, &care).unwrap().meaning(), &is("hair", Compare::Ne, 1));
    let color = is("color", Compare::Ne, 3);
    assert_eq!(Condition::within(&color, &care).unwrap().meaning(), &color);
    assert_eq!(Condition::within(&is("hat", Compare::Eq, 1), &care), None);
    assert_eq!(Condition::within(&is("hat", Compare::Eq, 0), &care), Some(Condition::never()));
}

#[test]
fn within_a_care_a_condition_holds_wherever_what_it_was_written_from_does() {
    let is = |variable: &str, compare: Compare, value: i32| Diagram::compare(variable, compare, value);
    let reach = Diagram::within("hair", &Values::of([0, 1, 2])).and(&Diagram::within("hat", &Values::of([0, 1])));
    let parts = [is("hair", Compare::Ge, 1), is("hat", Compare::Eq, 0), is("color", Compare::Lt, 2), is("hair", Compare::Eq, 0), is("color", Compare::Eq, 5)];
    for (a, x) in parts.iter().enumerate() {
        for y in &parts[a..] {
            for care in [reach.clone(), reach.and(y)] {
                for wanted in [x.or(y), x.and(&y.not()), x.not()] {
                    let said = Condition::within(&wanted, &care).map_or_else(Diagram::always, |c| c.meaning().clone());
                    assert!(said.apply(&wanted, |a, b| a != b).and(&care).is_never(), "{wanted:?} within {care:?}");
                }
            }
        }
    }
}

#[test]
fn pinning_a_variable_drops_the_clauses_it_fails_and_the_terms_it_satisfies_and_is_none_where_a_clause_is_left_true() {
    let either = eq("a", 1).or(&eq("b", 2).and(&eq("c", 3)));
    let fixed = |name: &str| (name == "a").then_some(0);
    assert_eq!(clauses(&either.pinned(fixed).unwrap()), vec![vec![("b", Compare::Eq, 2), ("c", Compare::Eq, 3)]]);
    assert!(either.pinned(|name| (name == "a").then_some(1)).is_none());
    assert!(eq("a", 1).pinned(|_| Some(0)).unwrap().is_never());
}

pub(super) fn woven(prefix: &str) -> Diagram<bool> {
    let within = |variable: &str, values: Values| Diagram::within(&format!("{prefix}{variable}"), &values);
    within("weave", Values::of(0..5)).and(&within("finish", Values::of(1..9))).and(&within("hat", Values::of([3])))
}

#[test]
fn a_condition_held_by_its_meaning_is_renamed_by_it() {
    let renamed = Condition::of(&woven("")).renamed(|name| format!("ns.{name}"));
    assert_eq!(renamed.meaning(), &woven("ns."));
    assert_eq!(renamed.variables(), ["ns.finish", "ns.hat", "ns.weave"]);
    let swapped = |name: &str| String::from(if name == "a" { "b" } else { "a" });
    let turned = Condition::of(eq("a", 1).and(&eq("b", 2)).meaning()).renamed(swapped);
    assert_eq!(turned.meaning(), eq("b", 1).and(&eq("a", 2)).meaning(), "names standing in another order");
}

#[test]
fn a_condition_held_by_its_meaning_renamed_to_a_name_with_capitals_keeps_them() {
    let cased = Condition::of(eq("hat", 3).meaning()).renamed(|name| format!("{name}|Some/Place"));
    assert_eq!(clauses(&cased), [[("hat|Some/Place", Compare::Eq, 3)]]);
}
