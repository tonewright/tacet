// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

use std::collections::hash_map::DefaultHasher;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

use fx_hash::FxSet;

use super::*;
use crate::{first_holding, limited, Condition, Term};

pub(super) const VARIABLES: [&str; 4] = ["a", "b", "c", "d"];
const COMPARES: [Compare; 6] = [Compare::Eq, Compare::Ne, Compare::Lt, Compare::Le, Compare::Gt, Compare::Ge];

pub(super) struct Random(pub(super) u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub(super) fn value(&mut self) -> i32 {
        self.below(6) as i32 - 2
    }

    pub(super) fn condition(&mut self) -> Condition {
        let clauses = (0..1 + self.below(3))
            .map(|_| {
                (0..1 + self.below(3))
                    .map(|_| Term { variable: VARIABLES[self.below(4)].to_uppercase(), compare: COMPARES[self.below(6)], value: self.value() })
                    .collect()
            })
            .collect();
        Condition::from_clauses(clauses)
    }

    fn state(&mut self) -> BTreeMap<String, i32> {
        let mut out = BTreeMap::new();
        for v in VARIABLES {
            if self.below(5) > 0 {
                out.insert(v.to_string(), self.below(10) as i32 - 4);
            }
        }
        out
    }
}

fn written(condition: &Condition, state: &BTreeMap<String, i32>) -> bool {
    let value = |name: &str| state.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map_or(0, |(_, v)| *v);
    condition.clauses().iter().any(|clause| clause.iter().all(|t| t.compare.holds(value(&t.variable), t.value)))
}

fn hashed<T: Hash>(value: &T) -> u64 {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    h.finish()
}

pub(super) fn eq(var: &str, value: i32) -> Diagram<bool> {
    Diagram::compare(var, Compare::Eq, value)
}

#[test]
fn one_meaning_built_two_ways_is_one_value_with_one_hash() {
    let (a, b) = (eq("a", 1), eq("b", 2));
    let pairs = [
        (eq("a", 0), Diagram::compare("a", Compare::Ne, 0).not()),
        (Diagram::within("a", &Values::of([0, 1])), Diagram::compare("a", Compare::Ge, 0).and(&Diagram::compare("a", Compare::Lt, 2))),
        (a.or(&b), b.or(&a)),
        (a.and(&b).not(), a.not().or(&b.not())),
        (Diagram::compare("a", Compare::Lt, 3).or(&Diagram::compare("a", Compare::Ge, 3)), Diagram::always()),
    ];
    for (one, other) in pairs {
        assert_eq!(one, other);
        assert_eq!(hashed(&one), hashed(&other));
    }
    assert_ne!(eq("a", 0), eq("a", 1));
    let worn = |blocks: &[(i32, u8)]| blocks.iter().fold(Diagram::leaf(None), |under, &(v, file)| eq("a", v).apply(&under, |holds, below| if *holds { Some(file) } else { *below }));
    let (forward, backward) = (worn(&[(0, 7), (1, 8)]), worn(&[(1, 8), (0, 7)]));
    assert_eq!(forward, backward);
    assert_eq!(hashed(&forward), hashed(&backward));
    assert_eq!(forward.map(|_| 1), Diagram::leaf(1));
    let ranks = |var: &str| (1..12).rev().fold(Diagram::leaf(0), |rest, v| eq(var, v).select(&Diagram::leaf(v), &rest));
    let (sum, flipped) = (ranks("a").apply(&ranks("b"), |x, y| x + y), ranks("b").apply(&ranks("a"), |y, x| x + y));
    assert_eq!(sum, flipped);
    assert_eq!(sum.leaves().count(), 23);
    assert_eq!(sum.bind(|n| Diagram::leaf(n % 5)), sum.map(|n| n % 5));
}

#[test]
fn a_variable_is_one_whatever_case_it_is_spelled_in() {
    assert_eq!(eq("Hair", 1), eq("hair", 1));
    assert_eq!(eq("HAIR", 1).support(), ["hair"]);
    let state = [("Hair", 1), ("hat", 1)].map(|(name, value)| (String::from(name), value)).into();
    let of = eq("coat", 0).and(&eq("HAIR", 1)).and(&eq("hat", 1));
    assert!(*of.at_state(&state));
}

#[test]
fn a_diagram_holds_wherever_its_normal_form_does_and_so_do_their_and_or_not_and_one_variable_fixed() {
    let mut r = Random(0x9e37_79b9_7f4a_7c15);
    for _ in 0..400 {
        let (x, y) = (r.condition(), r.condition());
        let (dx, dy) = (of_clauses(x.clauses()), of_clauses(y.clauses()));
        let (and, or, not) = (dx.and(&dy), dx.or(&dy), dx.not());
        assert_eq!(dx.meets(&dy), !and.is_never(), "{x:?} and {y:?}");
        for _ in 0..20 {
            let s = r.state();
            assert_eq!(*dx.at_state(&s), written(&x, &s), "{x:?} at {s:?}");
            assert_eq!(*and.at_state(&s), written(&x.and(&y), &s));
            assert_eq!(*or.at_state(&s), written(&x.or(&y), &s));
            assert_eq!(*not.at_state(&s), !written(&x, &s));
            let held = r.value();
            let fixed = dx.fixed("a", held);
            let mut at = s.clone();
            at.insert(String::from("a"), held);
            assert_eq!(*fixed.at_state(&s), written(&x, &at));
            assert!(!fixed.support().contains(&"a"));
        }
    }
}

#[test]
fn rows_give_what_the_first_holding_row_gives() {
    let mut r = Random(0xd1b5_4a32_d192_ed03);
    for _ in 0..100 {
        let blocks: Vec<(Condition, u8)> = (0..1 + r.below(40)).map(|n| (r.condition(), n as u8)).collect();
        let worn = crate::first_holding(blocks.iter().map(|(when, file)| (when.meaning(), Some(*file))), None);
        for _ in 0..20 {
            let s = r.state();
            let first = blocks.iter().find(|(when, _)| written(when, &s)).map(|(_, file)| *file);
            assert_eq!(*worn.at_state(&s), first);
        }
    }
}

#[test]
fn values_hold_what_membership_says_through_union_intersection_complement_and_their_ranges() {
    let mut r = Random(0xbb67_ae85_84ca_a73b);
    let values = |r: &mut Random| Values::compare(COMPARES[r.below(6)], r.value()).union(&Values::of([r.value(), r.value()]));
    for _ in 0..300 {
        let (x, y) = (values(&mut r), values(&mut r));
        let (both, either, outside) = (x.intersect(&y), x.union(&y), x.complement());
        for v in -8..=8 {
            assert_eq!(both.contains(v), x.contains(v) && y.contains(v));
            assert_eq!(either.contains(v), x.contains(v) || y.contains(v));
            assert_eq!(outside.contains(v), !x.contains(v));
            assert_eq!(x.ranges().iter().any(|&(from, to)| from <= v.into() && i64::from(v) < to), x.contains(v));
        }
    }
    assert!(Values::all().complement().is_empty() && Values::none().complement().is_all());
}

#[test]
fn every_state_lies_on_exactly_one_path_and_one_cube_of_its_leaf_and_its_leaf_is_what_the_diagram_gives() {
    let mut r = Random(0x3c6e_f372_fe94_f82b);
    for _ in 0..200 {
        let d = r.condition().meaning().apply(r.condition().meaning(), |a, b| (*a, *b));
        let paths = d.paths();
        let cubes = d.cubes(|(a, _)| *a);
        for _ in 0..10 {
            let s = r.state();
            let value = |name: &str| i64::from(s.get(name).copied().unwrap_or(0));
            let on: Vec<_> = paths.iter().filter(|(taken, _)| taken.iter().all(|&(var, from, to)| from <= value(var) && value(var) < to)).collect();
            assert_eq!(on.len(), 1);
            assert_eq!(on[0].1, d.at_state(&s));
            let inside = cubes.iter().filter(|cube| cube.iter().all(|(var, set)| set.contains(value(var) as i32))).count();
            assert_eq!(inside, usize::from(d.at_state(&s).0));
            assert!(d.leaves().any(|leaf| leaf == d.at_state(&s)));
        }
    }
}

#[test]
fn comparisons_at_the_ends_of_i32_hold_where_the_integers_say() {
    assert!(Diagram::compare("a", Compare::Le, i32::MAX).is_always());
    assert!(Diagram::compare("a", Compare::Gt, i32::MAX).is_never());
    assert!(Diagram::compare("a", Compare::Ge, i32::MIN).is_always());
    assert!(Diagram::compare("a", Compare::Lt, i32::MIN).is_never());
}

#[test]
fn its_size_is_what_it_tests_not_how_many_clauses_spell_it() {
    let listed: Vec<Vec<Term>> = (0..100).map(|v| vec![Term { variable: "a".into(), compare: Compare::Eq, value: v }]).collect();
    assert_eq!(of_clauses(&listed).size(), 1);
    let crossed: Vec<Vec<Term>> = (0..8)
        .flat_map(|x| (0..20).map(move |y| vec![Term { variable: "a".into(), compare: Compare::Eq, value: x }, Term { variable: "b".into(), compare: Compare::Eq, value: y }]))
        .collect();
    assert_eq!(crossed.len(), 160);
    assert_eq!(of_clauses(&crossed).size(), 2);
}

#[test]
fn a_selection_gives_one_where_its_condition_holds_and_the_other_elsewhere_and_so_does_a_binding() {
    let mut r = Random(0x6a09_e667_bb67_ae85);
    for _ in 0..200 {
        let (c, a, b) = (r.condition(), r.condition(), r.condition());
        let (then, otherwise) = (a.meaning().map(|x| u8::from(*x)), b.meaning().map(|x| 2 + u8::from(*x)));
        let chosen = c.meaning().select(&then, &otherwise);
        let bound = c.meaning().bind(|held| if *held { then.clone() } else { otherwise.clone() });
        assert_eq!(chosen, bound);
        let which = c.meaning().apply(a.meaning(), |x, y| 2 * u8::from(*x) + u8::from(*y));
        let third = b.meaning().map(|x| 4 + u8::from(*x));
        let image = |way: u8, three: bool| match way {
            0 | 3 => then.clone(),
            1 => otherwise.clone(),
            _ if three => third.clone(),
            _ => otherwise.clone(),
        };
        let (two, three) = (which.bind(|way| image(*way, false)), which.bind(|way| image(*way, true)));
        for _ in 0..10 {
            let s = r.state();
            let want = if *c.meaning().at_state(&s) { then.at_state(&s) } else { otherwise.at_state(&s) };
            assert_eq!(chosen.at_state(&s), want);
            let way = *which.at_state(&s);
            assert_eq!(two.at_state(&s), image(way, false).at_state(&s));
            assert_eq!(three.at_state(&s), image(way, true).at_state(&s));
        }
    }
}

#[test]
fn forgetting_variables_holds_wherever_it_holds_for_some_value_of_them() {
    let mut r = Random(0x2545_f491_4f6c_dd1d);
    for _ in 0..300 {
        let d = of_clauses(r.condition().clauses());
        let gone = d.exists(|name| name == "a" || name == "b");
        assert!(gone.support().iter().all(|v| *v != "a" && *v != "b"));
        for _ in 0..20 {
            let s = r.state();
            let some = (-4..6).any(|a| {
                (-4..6).any(|b| {
                    let mut at = s.clone();
                    at.insert(String::from("a"), a);
                    at.insert(String::from("b"), b);
                    *d.at_state(&at)
                })
            });
            assert_eq!(*gone.at_state(&s), some);
        }
    }
    assert_eq!(eq("a", 1).and(&eq("b", 2)).exists(|name| name == "a"), eq("b", 2));
}

#[test]
fn each_tuple_of_leaves_met_where_a_diagram_holds_is_one_case_met_exactly_where_the_parts_give_it_and_each_leaf_holds_where_it_is_given() {
    let mut r = Random(0x9b05_688c_2b3e_6c1f);
    for _ in 0..200 {
        let (on, x, y) = (r.condition(), r.condition(), r.condition());
        let path = on.meaning();
        let (a, c) = (x.meaning().map(|x| u8::from(*x)), y.meaning().map(|y| 2 + u8::from(*y)));
        let fixed = Diagram::leaf(7u8);
        let (which, tuples) = path.cases(&[&a, &fixed, &c]);
        assert_eq!(tuples.iter().collect::<FxSet<_>>().len(), tuples.len());
        assert_eq!(which.leaves().flatten().count(), tuples.len());
        let regions = which.regions();
        assert!(regions.iter().map(|(leaf, _)| *leaf).eq(which.leaves()));
        regions.iter().for_each(|(leaf, region)| assert_eq!(*region, which.map(|way| way == *leaf)));
        for _ in 0..20 {
            let s = r.state();
            let met = which.at_state(&s).map(|at| &tuples[at as usize]);
            assert_eq!(met, path.at_state(&s).then(|| vec![*a.at_state(&s), 7, *c.at_state(&s)]).as_ref());
        }
    }
    assert_eq!(Diagram::leaf(3u8).regions(), [(&3, Diagram::always())]);
}

#[test]
fn a_union_holds_wherever_one_gathered_does_however_many_are_gathered() {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    for many in 0..20 {
        let each: Vec<Diagram<bool>> = (0..many).map(|_| random.condition().meaning().clone()).collect();
        assert_eq!(each.iter().collect::<Union>().whole(), each.iter().fold(Diagram::never(), |all, one| all.or(one)));
    }
}

#[test]
fn keys_hold_where_any_diagram_added_to_them_does_in_the_order_they_were_first_added() {
    let mut unions = Unions::default();
    for (key, value) in [("odd", 1), ("even", 2), ("odd", 3)] {
        unions.add(key, &eq("a", value));
    }
    assert_eq!(unions.whole(), [("odd", eq("a", 1).or(&eq("a", 3))), ("even", eq("a", 2))]);
}

#[test]
fn the_first_path_to_a_leaf_is_the_first_listed_that_gives_it() {
    let mut r = Random(0x510e_527f_ade6_82d1);
    for _ in 0..200 {
        let d = r.condition().meaning().clone();
        let first = d.paths().into_iter().find(|(_, leaf)| **leaf).map(|(taken, _)| taken);
        assert_eq!(d.path_to(|leaf| *leaf), first);
    }
}

#[test]
fn a_diagram_of_borrowed_leaves_is_one_of_leaves_borrowed_for_less() {
    fn shorter<'a>(all: Diagram<&'static str>, one: &'a Diagram<&'a str>) -> bool {
        all == *one
    }
    let name = String::from("hat");
    assert!(shorter(Diagram::leaf("hat"), &Diagram::leaf(name.as_str())));
}

#[test]
fn a_leaf_met_again_is_held_once_however_many_are_held() {
    for many in 1..20 {
        let each = (0..2 * many).fold(Diagram::leaf(2 * many), |all, n| eq("a", n).select(&Diagram::leaf(n), &all));
        assert_eq!(each.map(|n| n % many).leaves().count(), many as usize);
    }
}

#[test]
fn a_question_asked_at_many_nodes_is_held_once() {
    let odd = VARIABLES.iter().fold(Diagram::never(), |odd, name| odd.apply(&Diagram::compare(name, Compare::Eq, 1), |a, b| a != b));
    let Body::Graph(repr) = &odd.body else { panic!("a leaf") };
    assert_eq!((odd.size(), repr.sets.len(), repr.cuts.len()), (7, 4, 8));
}

fn numbered(name: &str, below: i32) -> Diagram<i32> {
    first_holding((1..below).map(|i| (eq(name, i), i)), 0)
}

#[test]
fn a_condition_applied_again_and_a_binding_cost_what_differs_however_large_the_rest() {
    let large = (1..60).map(|i| eq(&format!("v{i:03}"), 1).and(&eq(&format!("v{:03}", i + 1), 1))).reduce(|any, one| any.or(&one)).unwrap();
    let (on, none) = (eq("v000", 1), Diagram::leaf(7));
    let (both, either, one) = (on.and(&large), on.or(&large), on.select(&large.map(|&held| i32::from(held)), &none));
    let unchanged = || (both.and(&on) == both, on.or(&either) == either, on.select(&one, &none) == one);
    assert_eq!(limited(50, unchanged), Some((true, true, true)));

    let many = numbered("a", 60).apply(&numbered("b", 50), |tens, units| tens * 50 + units);
    let bound = limited(4000, || many.bind(|&i| if i % 50 < 25 { on.clone() } else { Diagram::never() }));
    assert_eq!(bound, Some(on.and(&numbered("b", 50).map(|&i| i < 25))));

    // The image given twice holds little, and the one that is large is met only where it does not matter.
    let hidden = eq("a", 2).select(&none, &numbered("b", 50).apply(&numbered("c", 50), |b, c| b * 50 + c));
    let bound = limited(50, || numbered("a", 4).bind(|&i| if i == 2 { hidden.clone() } else { Diagram::leaf(i % 3) }));
    assert_eq!(bound.map(|bound| bound.size()), Some(1));
}

#[test]
fn a_binding_gives_each_leaf_its_own_answer_however_many_and_however_many_share_one() {
    let image = |i: i32| eq("b", i % 12).map(|&held| if held { i % 12 } else { 100 + i % 5 });
    let bound = numbered("a", 40).bind(|&i| image(i));
    for (a, b) in (0..42).flat_map(|a| (0..13).map(move |b| (a, b))) {
        let state = [(String::from("a"), a), (String::from("b"), b)].into();
        assert_eq!(bound.at_state(&state), image(if a < 40 { a } else { 0 }).at_state(&state), "{a} {b}");
    }
}
