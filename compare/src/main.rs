// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Tacet beside OxiDD. `docs/OXIDD.md` says how to run it and what it found.

mod engine;
mod work;

use std::hint::black_box;
use std::time::Instant;

use engine::{Asked, Engine, Oxi, Tacet};
use oxidd::bdd::{new_manager, BDDFunction};
use work::{states, Answer, Anywhere, Ask, Clauses, Forget, Join, Large, Overlaps, Queens, Rules, Shape, Work};

const NODES: usize = 1 << 24;
const CACHES: [usize; 4] = [1 << 10, 1 << 14, 1 << 18, 1 << 22];
const RUNS: usize = 9;
const THREADS: usize = 8;

const SMALL: Shape = Shape { variables: 16, bits: 4 };
const FEW: Shape = Shape { variables: 8, bits: 4 };
const WIDE: Shape = Shape { variables: 8, bits: 20 };

fn oxi(shape: Shape, cache: usize, workers: usize, asked: Asked) -> Oxi<BDDFunction> {
    Oxi::new(new_manager(NODES, cache, workers as u32), shape.variables, shape.bits, asked)
}

/// An answer in a form both libraries share: a count, or what each function is at the same states, and the functions' tests.
#[derive(PartialEq)]
struct Told {
    count: usize,
    held: Vec<bool>,
    tests: usize,
}

/// `leaves` is how many nodes of a function are leaves and not tests.
fn told<E: Engine>(engine: &E, shape: Shape, answer: &Answer<E::F>, leaves: usize) -> Told {
    match answer {
        Answer::Count(count) => Told { count: *count, held: Vec::new(), tests: 0 },
        Answer::Functions(each) => {
            let states: Vec<E::State> = states(shape, 2_000).iter().map(|values| engine.state(values)).collect();
            Told { count: 0, held: engine.asked(each, &states).collect(), tests: each.iter().map(|one| engine.size(one) - leaves).sum() }
        }
    }
}

fn middle(mut times: Vec<f64>) -> f64 {
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

fn timed<A>(run: impl Fn() -> A) -> (f64, A) {
    let start = Instant::now();
    let answer = black_box(run());
    (start.elapsed().as_secs_f64() * 1e6, answer)
}

/// The median of runs that each start with nothing kept, and of runs that repeat the one before.
fn over<E: Engine>(engine: &E, work: &impl Work, leaves: usize) -> (f64, f64, Told) {
    let run = work.prepare(engine);
    let (mut first, mut again, mut last) = (Vec::new(), Vec::new(), None);
    for _ in 0..RUNS {
        drop(last.take());
        engine.rest();
        let (time, kept) = timed(&run);
        first.push(time);
        again.push(timed(&run).0);
        last = Some(kept);
    }
    (middle(first), middle(again), told(engine, work.shape(), &last.unwrap(), leaves))
}

/// The least median over the sizes of cache, and the tests in the answer.
fn least(name: &str, work: &impl Work, workers: usize, asked: Asked, answer: &Told) -> (f64, f64, usize) {
    CACHES.iter().fold((f64::INFINITY, f64::INFINITY, 0), |(first, again, _), &cache| {
        let (one, repeated, same) = over(&oxi(work.shape(), cache, workers, asked), work, 2);
        assert!(answer.count == same.count && answer.held == same.held, "{name}");
        // On true-or-false variables in one order both must hold the same least diagram.
        assert!(work.shape().bits > 1 || answer.tests == same.tests, "{name}: {} and {} tests", answer.tests, same.tests);
        (first.min(one), again.min(repeated), same.tests)
    })
}

fn row(name: &str, work: &impl Work) {
    let (tacet, tacet_again, answer) = over(&Tacet, work, 0);
    let (oxidd, oxidd_again, tests) = least(name, work, 1, Asked::AsGiven, &answer);
    let share = answer.held.iter().filter(|&&holds| holds).count() * 100 / answer.held.len().max(1);
    println!("{name:40} {tacet:11.1} {oxidd:11.1} {tacet_again:11.1} {oxidd_again:11.1} {:9} {tests:9} {share:5}%", answer.tests);
}

fn by_hand(name: &str, work: &impl Work) {
    let (tacet, _, answer) = over(&Tacet, work, 0);
    let (given, hand) = (least(name, work, 1, Asked::AsGiven, &answer).0, least(name, work, 1, Asked::ByHand, &answer).0);
    println!("{name:40} {tacet:11.1} {given:11.1} {hand:11.1}");
}

fn workers(name: &str, work: &impl Work) {
    let (tacet, _, answer) = over(&Tacet, work, 0);
    let [one, many] = [1, THREADS].map(|workers| least(name, work, workers, Asked::AsGiven, &answer).0);
    println!("{name:40} {tacet:11.1} {one:11.1} {many:11.1}");
}

/// Splits the pairs of rules over threads that share one engine.
fn on_threads<E: Engine + Sync>(engine: &E, rules: Rules, threads: usize) -> (f64, usize) {
    let rules = &rules.whole(engine);
    let run = || {
        std::thread::scope(|scope| {
            let hands: Vec<_> = (0..threads).map(|i| scope.spawn(move || engine.overlaps(rules, (i..rules.len()).step_by(threads)))).collect();
            hands.into_iter().map(|hand| hand.join().unwrap()).sum()
        })
    };
    let (mut times, mut found) = (Vec::new(), 0);
    for _ in 0..RUNS {
        engine.rest();
        let (time, answer) = timed(run);
        times.push(time);
        found = answer;
    }
    (middle(times), found)
}

fn threaded(rules: Rules) {
    for threads in [1, 2, 4, THREADS] {
        let (tacet, answer) = on_threads(&Tacet, rules, threads);
        let [given, hand] = [Asked::AsGiven, Asked::ByHand].map(|asked| {
            let one = |&cache: &usize| {
                let (time, same) = on_threads(&oxi(rules.shape, cache, 1, asked), rules, threads);
                assert_eq!(answer, same);
                time
            };
            CACHES.iter().map(one).fold(f64::INFINITY, f64::min)
        });
        println!("{:40} {tacet:11.1} {given:11.1} {hand:11.1}", format!("on {threads} threads"));
    }
}

fn main() {
    let rules = |count, least, shape| Rules { count, least, shape };
    println!("{:40} {:>11} {:>11} {:>11} {:>11} {:>9} {:>9} {:>6}", "median us", "Tacet", "OxiDD", "T again", "O again", "T tests", "O tests", "holds");
    row("join the comparisons of 1,000 rules", &Join(rules(1000, 2, SMALL)));
    row("where any of 20 rules holds", &Anywhere(rules(20, 3, FEW)));
    row("the same, numbers up to a million", &Anywhere(rules(20, 3, WIDE)));
    row("6 queens", &Queens(6));
    row("8 queens", &Queens(8));
    row("60 clauses of 3 of 24 variables", &Clauses { count: 60, variables: 24 });
    row("one AND of two of 16,383 tests", &Large(13));
    row("forget 4 of 32 variables", &Forget(16));

    println!("\n{:40} {:>11} {:>11} {:>11}", "asked, not built", "Tacet", "OxiDD", "by hand");
    by_hand("ask 44,850 pairs for an overlap", &Overlaps(rules(300, 2, SMALL)));
    by_hand("ask 1,000 rules at 100 states", &Ask(rules(1000, 2, SMALL)));

    println!("\n{:40} {:>11} {:>11} {:>11}", "large, one operation", "Tacet", "1 worker", "8 workers");
    workers("one AND of two of 131,071 tests", &Large(16));
    workers("one AND of two of 1,048,575 tests", &Large(19));
    workers("forget 4 of 32 variables", &Forget(16));

    println!("\n{:40} {:>11} {:>11} {:>11}", "ask 499,500 pairs for an overlap", "Tacet", "OxiDD", "by hand");
    threaded(rules(1000, 2, SMALL));
}

#[cfg(test)]
mod tests;
