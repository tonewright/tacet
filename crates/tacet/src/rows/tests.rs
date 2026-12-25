// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use crate::{limited, Compare, Condition, Term};

use super::{first_holding, first_holding_numbered, Rows};

fn is(n: i32) -> Condition {
    Condition::term("hair", Compare::Eq, n)
}

#[test]
fn rows_of_different_values_that_meet_are_refused_and_of_one_value_are_not() {
    let over = Condition::term("hair", Compare::Ge, 1);
    assert!(Rows::of(vec![(is(1), 'a'), (over.clone(), 'b')]).is_none());
    assert!(Rows::of(vec![(is(1), 'a'), (over, 'a'), (is(0), 'b')]).is_some());
}

#[test]
fn a_state_takes_the_number_of_the_first_row_giving_its_value_and_none_holding_takes_0() {
    let numbered = first_holding_numbered([(is(0).meaning().clone(), &'a'), (is(1).meaning().clone(), &'b'), (is(2).meaning().clone(), &'a')]);
    let at = |n: i32| *numbered.at(|_| n);
    assert_eq!([at(0), at(1), at(2), at(3)], [1, 2, 1, 0]);
}

#[test]
fn a_mapped_row_holds_where_it_held_and_a_failed_map_fails_the_rows() {
    let rows = Rows::of(vec![(is(0), 1), (is(1), 2)]).unwrap();
    let doubled = rows.try_map(|n| Ok::<_, ()>(n * 2)).unwrap();
    assert_eq!(doubled.rows().iter().map(|(when, n)| (when.clone(), *n)).collect::<Vec<_>>(), [(is(0), 2), (is(1), 4)]);
    assert_eq!(rows.map(|n| n * 2), doubled);
    assert_eq!(rows.try_map(|n| if *n == 2 { Err(*n) } else { Ok(*n) }), Err(2));
}

#[test]
fn a_state_reads_the_value_of_the_first_row_holding_there_none_where_none_holds_and_one_value_holds_everywhere() {
    let rows = Rows::of(vec![(is(1), 'a'), (is(2), 'b')]).unwrap();
    let at = |n: i32| rows.at(&BTreeMap::from([(String::from("hair"), n)])).copied();
    assert_eq!([at(1), at(2), at(3)], [Some('a'), Some('b'), None]);
    assert_eq!(Rows::always('c').at(&BTreeMap::from([(String::from("hair"), 7)])), Some(&'c'));
}

#[test]
fn ways_of_one_value_join_into_one_row_holding_everywhere_only_where_every_way_gives_it() {
    let joined = Rows::by_way([(is(0), 'a'), (is(1), 'a'), (is(2), 'b')], true).unwrap();
    assert_eq!(joined.rows(), [(is(0).or(&is(1)), 'a'), (is(2), 'b')]);
    assert_eq!(Rows::by_way([(is(0), 'a'), (is(1), 'a')], true), Some(Rows::always('a')));
    assert_eq!(Rows::by_way([(is(0), 'a')], false).unwrap().rows(), [(is(0), 'a')]);
    assert!(Rows::by_way([(is(0), 'a'), (is(0), 'b')], true).is_none());
}

#[test]
fn rows_within_a_condition_leave_out_those_it_never_meets_and_one_holding_all_through_it_holds_everywhere() {
    let rows = Rows::of(vec![(is(0), 'a'), (is(1), 'b'), (is(2), 'c')]).unwrap();
    let within = |when: Condition| rows.within(when.meaning());
    assert_eq!(within(is(0).or(&is(1))).rows(), [(is(0), 'a'), (is(1), 'b')]);
    assert_eq!(within(is(1)), Rows::always('b'));
    assert_eq!(within(is(1).or(&is(3))).rows(), [(is(1), 'b')]);
}

#[test]
fn rows_and_clauses_an_answer_already_covers_cost_next_to_nothing_however_many() {
    let is = |name: String| Term { variable: name, compare: Compare::Eq, value: 1 };
    let pairs: Vec<Vec<Term>> = (0..40).map(|i| vec![is(format!("a{i}")), is(format!("b{i}"))]).collect();
    let rows = || first_holding(pairs.iter().map(|pair| (Condition::from_clauses(vec![pair.clone()]).meaning().clone(), 0)), 0).size();
    assert_eq!(limited(1000, rows), Some(0));
    let covered = || Condition::from_clauses(std::iter::once(vec![is("x".into())]).chain(pairs.iter().map(|pair| [&[is("x".into())], &pair[..]].concat())).collect()).meaning().size();
    assert_eq!(limited(1000, covered), Some(1));
}
