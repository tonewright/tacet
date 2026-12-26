// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! Times the work of `benches/work` on this tree and on an older one, turn by turn in one process.

use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::Instant;

mod new {
    pub extern crate tacet;
    pub mod work;
}

mod old {
    pub extern crate oldtacet as tacet;
    pub mod work;
}

const ROUNDS: usize = 15;
const BATCH_MS: u128 = 4;

fn timed(run: &dyn Fn() -> u64) -> (f64, u64) {
    let answer = run();
    let (start, mut count) = (Instant::now(), 0u32);
    while start.elapsed().as_millis() < BATCH_MS {
        black_box(run());
        count += 1;
    }
    (start.elapsed().as_secs_f64() * 1e6 / f64::from(count), answer)
}

struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

type Spelled = Vec<Vec<(usize, usize, i32)>>;

macro_rules! said {
    ($side:ident, $given:expr) => {{
        use $side::tacet::{first_holding, Compare, Condition, Diagram, Term};
        const NAMES: [&str; 6] = ["Hat", "hat", "coat", "shoe", "GLOVE", "belt"];
        const COMPARES: [Compare; 6] = [Compare::Eq, Compare::Ne, Compare::Lt, Compare::Le, Compare::Gt, Compare::Ge];
        let made = |spelled: &Spelled| {
            let term = |&(name, compare, value): &(usize, usize, i32)| Term { variable: NAMES[name].into(), compare: COMPARES[compare], value };
            Condition::from_clauses(spelled.iter().map(|clause| clause.iter().map(term).collect()).collect())
        };
        let (a, b): &(Spelled, Spelled) = $given;
        let (a, b) = (made(a), made(b));
        let (x, y) = (a.meaning(), b.meaning());
        let paths = |d: &Diagram<bool>| format!("{:?}", d.paths());
        let ranges = |d: &Diagram<bool>| format!("{:?}", d.cover(y).iter().map(|cube| cube.iter().map(|(name, values)| (name.clone(), values.ranges())).collect::<Vec<_>>()).collect::<Vec<_>>());
        let gone = x.exists(|name| name == "hat" || name == "shoe");
        let many = first_holding((0..5).map(|n| (Diagram::compare("coat", Compare::Eq, n), n)), 5);
        let counted = many.apply(x, |n, &on| n * 2 + i32::from(on));
        let bound = counted.bind(|&n| if n % 3 == 0 { y.map(|&on| i32::from(on)) } else { many.clone() });
        [
            format!("{:?}", (counted.paths(), x.select(&many, &counted).paths(), bound.paths())),
            format!("{:?}", (a.and(&b), a.or(&b), a.not(), Condition::of(x))),
            paths(x), paths(&x.and(y)), paths(&x.or(y)), paths(&gone), ranges(x),
            paths(&Diagram::any_of(&x.cover(&Diagram::always()))),
            paths(&x.fixed("coat", 1)),
        ]
    }};
}

fn same(rounds: usize) {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    for _ in 0..rounds {
        let mut spelled = || -> Spelled {
            (0..random.below(5)).map(|_| (0..random.below(5)).map(|_| (random.below(6) as usize, random.below(6) as usize, random.below(5) as i32 - 1)).collect()).collect()
        };
        let given = (spelled(), spelled());
        assert_eq!(said!(new, &given), said!(old, &given), "{given:?}");
    }
    println!("{rounds} random pairs answer alike, spelling and cubes included");
}

fn main() {
    same(200_000);
    let mut names: Vec<String> = Vec::new();
    let mut times: BTreeMap<(String, bool), Vec<f64>> = BTreeMap::new();
    let mut answers: BTreeMap<String, u64> = BTreeMap::new();
    for round in 0..ROUNDS {
        for side in [round % 2 == 0, round % 2 != 0] {
            let mut one = |name: &str, run: &dyn Fn() -> u64| {
                let (time, answer) = timed(run);
                if !names.iter().any(|had| had == name) {
                    names.push(name.into());
                }
                assert_eq!(*answers.entry(name.into()).or_insert(answer), answer, "{name} answers differ");
                times.entry((name.into(), side)).or_default().push(time);
            };
            match side {
                true => new::work::each(&mut one),
                false => old::work::each(&mut one),
            }
        }
    }
    println!("{:40} {:>12} {:>12} {:>8}", "median us", "before", "now", "before/now");
    for name in names {
        let median = |side: bool| {
            let mut all = times[&(name.clone(), side)].clone();
            all.sort_by(f64::total_cmp);
            all[all.len() / 2]
        };
        let (before, now) = (median(false), median(true));
        println!("{name:40} {before:12.3} {now:12.3} {:7.2}x", before / now);
    }
}
