// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

use tacet::Compare;

use crate::engine::Engine;

/// Made-up numbers, the same in every run and for both libraries.
pub struct Chance(u64);

impl Chance {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn below(&mut self, below: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mixed = (self.0 ^ self.0 >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mixed = (mixed ^ mixed >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((mixed ^ mixed >> 31) % below as u64) as usize
    }

    fn some(&mut self, count: usize, of: usize) -> Vec<usize> {
        let mut all: Vec<usize> = (0..of).collect();
        (0..count).map(|_| all.swap_remove(self.below(all.len()))).collect()
    }
}

/// What a piece of work gives back. Functions are compared at the same states, off the clock.
pub enum Answer<F> {
    Count(usize),
    Functions(Vec<F>),
}

/// The variables a piece of work has and the bits each needs.
#[derive(Clone, Copy)]
pub struct Shape {
    pub variables: usize,
    pub bits: usize,
}

type Prepared<'e, E> = Box<dyn Fn() -> Answer<<E as Engine>::F> + 'e>;

/// Work over one engine: all that is measured is what `prepare` hands back.
pub trait Work {
    fn shape(&self) -> Shape;
    fn prepare<'e, E: Engine>(&self, engine: &'e E) -> Prepared<'e, E>;
}

const KINDS: [Compare; 6] = [Compare::Eq, Compare::Ne, Compare::Lt, Compare::Le, Compare::Gt, Compare::Ge];

/// Rules of `least` to `least + 2` comparisons, each on another variable.
#[derive(Clone, Copy)]
pub struct Rules {
    pub count: usize,
    pub least: usize,
    pub shape: Shape,
}

impl Rules {
    fn terms<E: Engine>(&self, engine: &E) -> Vec<Vec<E::F>> {
        let (mut chance, last) = (Chance::new(1), (1 << self.shape.bits) - 2);
        let mut rule = || {
            let count = self.least + chance.below(3);
            let on = chance.some(count, self.shape.variables);
            on.into_iter().map(|variable| engine.compare(variable, KINDS[chance.below(6)], 1 + chance.below(last) as i32)).collect()
        };
        (0..self.count).map(|_| rule()).collect()
    }

    pub fn whole<E: Engine>(&self, engine: &E) -> Vec<E::F> {
        self.terms(engine).iter().map(|terms| joined(engine, terms)).collect()
    }
}

fn joined<E: Engine>(engine: &E, terms: &[E::F]) -> E::F {
    terms[1..].iter().fold(terms[0].clone(), |all, one| engine.and(&all, one))
}

pub struct Join(pub Rules);
pub struct Overlaps(pub Rules);
pub struct Anywhere(pub Rules);
pub struct Ask(pub Rules);

impl Work for Join {
    fn shape(&self) -> Shape {
        self.0.shape
    }

    fn prepare<'e, E: Engine>(&self, engine: &'e E) -> Prepared<'e, E> {
        let terms = self.0.terms(engine);
        Box::new(move || Answer::Functions(terms.iter().map(|terms| joined(engine, terms)).collect()))
    }
}

impl Work for Overlaps {
    fn shape(&self) -> Shape {
        self.0.shape
    }

    fn prepare<'e, E: Engine>(&self, engine: &'e E) -> Prepared<'e, E> {
        let rules = self.0.whole(engine);
        Box::new(move || Answer::Count(engine.overlaps(&rules, 0..rules.len())))
    }
}

impl Work for Anywhere {
    fn shape(&self) -> Shape {
        self.0.shape
    }

    fn prepare<'e, E: Engine>(&self, engine: &'e E) -> Prepared<'e, E> {
        let rules = self.0.whole(engine);
        Box::new(move || Answer::Functions(vec![engine.any(&rules)]))
    }
}

impl Work for Ask {
    fn shape(&self) -> Shape {
        self.0.shape
    }

    fn prepare<'e, E: Engine>(&self, engine: &'e E) -> Prepared<'e, E> {
        let rules = self.0.whole(engine);
        let states: Vec<E::State> = states(self.0.shape, 100).iter().map(|values| engine.state(values)).collect();
        Box::new(move || Answer::Count(engine.asked(&rules, &states).filter(|&holds| holds).count()))
    }
}

pub fn states(shape: Shape, count: usize) -> Vec<Vec<i32>> {
    let mut chance = Chance::new(2);
    (0..count).map(|_| (0..shape.variables).map(|_| chance.below(1 << shape.bits) as i32).collect()).collect()
}

fn on<E: Engine>(engine: &E, variable: usize) -> E::F {
    engine.compare(variable, Compare::Eq, 1)
}

/// Every way to place as many queens on a board of that side, one variable for each square.
pub struct Queens(pub usize);

impl Work for Queens {
    fn shape(&self) -> Shape {
        Shape { variables: self.0 * self.0, bits: 1 }
    }

    fn prepare<'e, E: Engine>(&self, engine: &'e E) -> Prepared<'e, E> {
        let side = self.0;
        let square: Vec<E::F> = (0..side * side).map(|at| on(engine, at)).collect();
        let empty: Vec<E::F> = square.iter().map(|one| engine.not(one)).collect();
        Box::new(move || {
            let alone = |at: usize| {
                let (row, column) = (at / side, at % side);
                let struck = |&other: &usize| {
                    let (r, c) = (other / side, other % side);
                    other != at && (r == row || c == column || r.abs_diff(row) == c.abs_diff(column))
                };
                (0..side * side).rev().filter(struck).fold(square[at].clone(), |all, other| engine.and(&empty[other], &all))
            };
            let rows = (0..side).map(|row| engine.any(&(0..side).map(|column| alone(row * side + column)).collect::<Vec<_>>()));
            Answer::Functions(vec![rows.reduce(|all, row| engine.and(&all, &row)).unwrap()])
        })
    }
}

/// Clauses of three true-or-false variables each, all of which must hold.
pub struct Clauses {
    pub count: usize,
    pub variables: usize,
}

impl Work for Clauses {
    fn shape(&self) -> Shape {
        Shape { variables: self.variables, bits: 1 }
    }

    fn prepare<'e, E: Engine>(&self, engine: &'e E) -> Prepared<'e, E> {
        let mut chance = Chance::new(3);
        let mut literal = |variable| if chance.below(2) == 0 { on(engine, variable) } else { engine.not(&on(engine, variable)) };
        let mut picked = Chance::new(4);
        let clauses: Vec<Vec<E::F>> = (0..self.count).map(|_| picked.some(3, self.variables).into_iter().map(&mut literal).collect()).collect();
        Box::new(move || {
            let each = clauses.iter().map(|clause| engine.or(&engine.or(&clause[0], &clause[1]), &clause[2]));
            Answer::Functions(vec![each.reduce(|all, one| engine.and(&all, &one)).unwrap()])
        })
    }
}

/// Variable `i` with `count + (i + by) % count`, any pair of which is on: about 2^(count + 1) tests, as a pair is far apart.
fn pairs<E: Engine>(engine: &E, count: usize, by: usize) -> E::F {
    engine.any(&(0..count).map(|i| engine.and(&on(engine, i), &on(engine, count + (i + by) % count))).collect::<Vec<_>>())
}

/// One AND of two large functions.
pub struct Large(pub usize);

impl Work for Large {
    fn shape(&self) -> Shape {
        Shape { variables: self.0 * 2, bits: 1 }
    }

    fn prepare<'e, E: Engine>(&self, engine: &'e E) -> Prepared<'e, E> {
        let (one, other) = (pairs(engine, self.0, 0), pairs(engine, self.0, 1));
        Box::new(move || Answer::Functions(vec![engine.and(&one, &other)]))
    }
}

/// A large function without four of its variables.
pub struct Forget(pub usize);

impl Work for Forget {
    fn shape(&self) -> Shape {
        Shape { variables: self.0 * 2, bits: 1 }
    }

    fn prepare<'e, E: Engine>(&self, engine: &'e E) -> Prepared<'e, E> {
        let whole = pairs(engine, self.0, 0);
        let vars = engine.vars(&[1, self.0 / 2, self.0 + 2, self.0 + self.0 / 2 + 1]);
        Box::new(move || Answer::Functions(vec![engine.forget(&whole, &vars)]))
    }
}
