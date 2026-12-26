// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use super::tacet::{first_holding, Compare, Condition, Diagram, Reach, Rows, Term, Together, Union};

type Run<'a> = &'a dyn Fn() -> u64;

fn name(i: usize) -> String {
    format!("$\\mods\\author\\outfit\\part{i:03}")
}

fn eq(i: usize, value: i32) -> Diagram<bool> {
    Diagram::compare(&name(i), Compare::Eq, value)
}

fn term(i: usize, compare: Compare, value: i32) -> Term {
    Term { variable: name(i), compare, value }
}

fn pairs(count: usize) -> Diagram<bool> {
    (0..count).map(|i| eq(1 + i, 1).and(&eq(1 + count + i, 1))).reduce(|any, one| any.or(&one)).unwrap()
}

fn all(vars: std::ops::Range<usize>, value: i32) -> Diagram<bool> {
    vars.rev().fold(Diagram::always(), |all, i| eq(i, value).and(&all))
}

fn size<T>(d: &Diagram<T>) -> u64 {
    d.size() as u64
}

/// Each measured piece of work under its name, answering a number that depends on all of what it made.
pub fn each(run: &mut dyn FnMut(&str, Run)) {
    let (a, b) = (eq(1, 1), eq(2, 3));
    run("one term", &|| size(&eq(1, 1)));
    run("and of two terms", &|| size(&a.and(&b)));
    run("not of a term", &|| size(&a.not()));

    run("1,000 terms on each of 8 threads", &|| {
        std::thread::scope(|scope| {
            let hands: Vec<_> = (0..8).map(|_| scope.spawn(|| (0..1000).map(|i| size(&eq(i % 50, 1))).sum::<u64>())).collect();
            hands.into_iter().map(|hand| hand.join().unwrap()).sum()
        })
    });

    let (low, high) = (all(0..40, 1), all(40..80, 1));
    run("and of 40 and 40 terms", &|| size(&low.and(&high)));
    let (wide, one) = (pairs(9), eq(0, 1));
    run("and of a term and 1,022 tests", &|| size(&one.and(&wide)));
    let again = one.and(&wide);
    run("a condition applied again to 1,022 tests", &|| size(&again.and(&one)));
    let (some, other) = (pairs(8), all(4..12, 1).not());
    run("or of two wide diagrams", &|| size(&some.or(&other)));
    run("whether two wide diagrams meet", &|| u64::from(some.meets(&other)));
    run("select by a wide diagram", &|| size(&some.select(&other.map(|&x| u32::from(x)), &wide.map(|&x| 2 + u32::from(x)))));

    let mut shuffled: Vec<usize> = (0..120).collect();
    shuffled.sort_by_key(|i| i * 77 % 211);
    let clauses: Vec<Vec<Term>> = shuffled.iter().map(|&i| vec![term(i % 6, Compare::Eq, (i / 6) as i32), term(10 + i % 2, Compare::Ne, (i % 3) as i32)]).collect();
    run("meaning of 120 clauses", &|| size(Condition::from_clauses(clauses.clone()).meaning()));
    let many: Vec<Diagram<bool>> = clauses.iter().map(|clause| Condition::from_clauses(vec![clause.clone()]).meaning().clone()).collect();
    run("union of 120", &|| size(&many.iter().collect::<Union>().whole()));

    let rows: Vec<(Diagram<bool>, u32)> = (0..100).map(|i| (eq(1, i % 10).and(&eq(2, i / 10)), i as u32)).collect();
    run("first holding of 4 rows", &|| size(&first_holding(rows[..4].iter().map(|(when, value)| (when, *value)), 1000)));
    run("first holding of 12 rows", &|| size(&first_holding(rows[..12].iter().map(|(when, value)| (when, *value)), 1000)));
    run("first holding of 100 rows", &|| size(&first_holding(rows.iter().map(|(when, value)| (when, *value)), 1000)));

    run("forgetting 4 of 16 variables", &|| size(&some.exists(|name| name.ends_with('3'))));
    let long = all(0..120, 1);
    run("forgetting 1 of 120 variables", &|| size(&long.exists(|name| name.ends_with("060"))));
    run("one variable fixed", &|| size(&some.fixed(&name(4), 1)));
    let ways = (0..6).fold(Diagram::leaf(0u32), |sum, i| sum.apply(&eq(i, 1), move |n, &on| n * 2 + u32::from(on)));
    run("64 leaves bound", &|| size(&ways.bind(|&n| eq(3 + n as usize % 5, (n % 4) as i32).map(|&on| n * 2 + u32::from(on)))));
    let held = |i: usize, below: i32| first_holding((1..below).map(|value| (eq(i, value), value)), 0);
    let many = held(0, 60).apply(&held(1, 50), |tens, units| tens * 50 + units);
    run("3,000 leaves bound to two answers", &|| size(&many.bind(|&n| if n % 50 < 25 { b.clone() } else { Diagram::never() })));
    run("64 regions", &|| ways.regions().iter().map(|(_, region)| size(region)).sum());
    run("cover of 8 pairs", &|| some.cover(&Diagram::always()).len() as u64);
    run("a cover read back", &{
        let cubes = pairs(6).cover(&Diagram::always());
        move || size(&Diagram::any_of(&cubes))
    });
    let mixed = Condition::from_clauses(clauses[..60].to_vec()).meaning().clone();
    run("cover of 60 clauses", &|| mixed.cover(&Diagram::always()).len() as u64);

    let apart: Vec<Diagram<bool>> = (0..60).map(|i| eq(i % 6, (i / 6) as i32).and(&eq(6 + i % 4, 1))).collect();
    run("60 conditions met in pairs", &|| {
        let together = Together::of(apart.iter().collect());
        (0..60).map(|a| (0..60).filter(|&b| together.meet(a, b)).count() as u64).sum()
    });
    let reach = Reach::new((0..16).map(|i| (name(i), [0, 1])));
    run("whether a reach meets it", &|| u64::from(reach.never(&some)));

    let state: BTreeMap<String, i32> = (0..200).map(|i| (name(i), 1)).collect();
    run("asked at a state", &|| u64::from(*some.at_state(&state)));
    let absent: BTreeMap<String, i32> = (200..400).map(|i| (name(i), 1)).collect();
    run("asked at a state without its names", &|| u64::from(*some.at_state(&absent)));

    let clause = |i: usize| vec![term(i % 5, Compare::Eq, i as i32), term(5 + i % 3, Compare::Ne, 1)];
    let (left, right) = (Condition::from_clauses((0..20).map(clause).collect()), Condition::from_clauses((20..40).map(|i| vec![term(8 + i % 6, Compare::Eq, i as i32)]).collect()));
    run("clauses of 20 and 20 joined", &|| left.and(&right).clauses().len() as u64);
    run("clauses of 20 or 20", &|| left.or(&right).clauses().len() as u64);
    run("clauses of not 20", &|| left.not().clauses().len() as u64);

    run("a condition of 20 clauses cloned", &|| u64::from(std::hint::black_box(left.clone()).is_never()));

    let rowed = Rows::of((0..30).map(|i| (Condition::from_clauses(vec![vec![term(0, Compare::Eq, i), term(1 + i as usize % 4, Compare::Eq, 1)]]), i)).collect()).unwrap();
    let when = eq(0, 3).or(&eq(0, 4)).and(&some);
    run("30 rows within a condition", &|| rowed.within(&when).rows().len() as u64);
}
