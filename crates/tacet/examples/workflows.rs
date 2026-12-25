// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Six small workflows. Run with cargo run --locked --example workflows.

use std::collections::BTreeMap;

use tacet::{first_holding, limited, Compare, Condition, Diagram, Reach, Rows};

fn is(name: &str, value: i32) -> Condition {
    Condition::term(name, Compare::Eq, value)
}

fn state(pairs: &[(&str, i32)]) -> BTreeMap<String, i32> {
    pairs.iter().map(|&(name, value)| (name.to_string(), value)).collect()
}

fn ask_at_a_state() {
    let open = is("day", 6).not().and(&Condition::term("hour", Compare::Ge, 9)).and(&Condition::term("hour", Compare::Lt, 17));
    assert!(open.holds(&state(&[("day", 1), ("hour", 9)])));
    assert!(!open.holds(&state(&[("day", 6), ("hour", 9)])));
}

fn compare_two_spellings() {
    let one = is("day", 1).or(&is("day", 2)).not();
    let other = Condition::term("day", Compare::Ne, 1).and(&Condition::term("day", Compare::Ne, 2));
    assert_eq!(one, other);
}

fn choose_a_value() {
    let weekend = is("day", 6).or(&is("day", 7));
    let price = first_holding([(is("member", 1).meaning(), 0), (weekend.meaning(), 12)], 8);
    assert_eq!(*price.at_state(&state(&[("day", 6)])), 12);
    assert_eq!(*price.at_state(&state(&[("day", 6), ("member", 1)])), 0);
    let member = price.fixed("member", 1);
    assert_eq!(member.constant(), Some(&0));
}

fn find_a_conflict() {
    let late = Condition::term("hour", Compare::Ge, 17);
    assert!(Rows::of(vec![(is("day", 1), "open"), (late.clone(), "closed")]).is_none());
    assert!(Rows::of(vec![(is("day", 1).and(&late.not()), "open"), (late, "closed")]).is_some());
}

fn simplify_for_what_can_happen() {
    let days = Reach::new([("day".to_string(), 1..=7)]);
    let weekday = Condition::term("day", Compare::Le, 5).and(&Condition::term("day", Compare::Ge, 1));
    let short = Condition::within(weekday.meaning(), &days.over(["day"])).unwrap();
    assert_eq!(short, is("day", 6).or(&is("day", 7)).not());
    assert!(days.never(is("day", 8).meaning()));
}

fn give_up_on_too_much() {
    let pair = |i: u32| is(&format!("a{i}"), 1).and(&is(&format!("b{i}"), 1));
    let any = |pairs: u32| (0..pairs).fold(Diagram::never(), |any, i| any.or(pair(i).meaning()));
    assert!(limited(10_000, || any(4)).is_some());
    assert!(limited(10_000, || any(40)).is_none());
}

fn main() {
    ask_at_a_state();
    compare_two_spellings();
    choose_a_value();
    find_a_conflict();
    simplify_for_what_can_happen();
    give_up_on_too_much();
    println!("All workflows passed");
}
