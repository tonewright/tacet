// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

use crate::limit::Steps;

use super::build::zip;
use super::ops::{sole, Seen, Side};
use super::{Diagram, Src, Values, Var, View};

impl Diagram<bool> {
    /// Whether this holds at some state where each variable has one of the values `held` gives for its lower-case name.
    /// `None` leaves a variable free. No diagram is built.
    pub fn holds_within<'v>(&self, held: impl Fn(&str) -> Option<&'v Values>) -> bool {
        self.holds_where(|var| held(var.0))
    }

    pub(crate) fn holds_where<'v>(&self, held: impl Fn(Var) -> Option<&'v Values>) -> bool {
        let src = self.src();
        let mut open: Vec<bool> = Vec::with_capacity(src.len() as usize);
        for at in 0..src.len() {
            let here = match src.node(at) {
                View::Leaf(holds) => *holds,
                View::Test { var, cuts, kids } => {
                    let live = |k: usize| open[kids[k] as usize];
                    match held(var) {
                        None => (0..kids.len()).any(live),
                        Some(values) => (0..kids.len()).any(|k| live(k) && values.meet(k.checked_sub(1).map(|k| cuts[k]), cuts.get(k).copied())),
                    }
                }
            };
            open.push(here);
        }
        open.last() == Some(&true)
    }

    /// Whether this and `other` both hold at some state. No diagram is built, so this is faster than asking whether
    /// [`Self::and`] never holds.
    pub fn meets(&self, other: &Self) -> bool {
        struct Run<'a> {
            a: Src<'a, bool>,
            b: Src<'a, bool>,
            apart: Seen,
            steps: Steps,
        }
        impl Run<'_> {
            fn any(&mut self, mut pairs: impl ExactSizeIterator<Item = (u32, u32)>) -> bool {
                self.steps.down(pairs.len());
                let met = pairs.any(|(i, j)| self.go(i, j));
                self.steps.up();
                met
            }

            fn go(&mut self, i: u32, j: u32) -> bool {
                let (x, y) = (self.a.node(i), self.b.node(j));
                match (&x, &y) {
                    (View::Leaf(false), _) | (_, View::Leaf(false)) => return false,
                    (View::Leaf(true), _) | (_, View::Leaf(true)) => return true,
                    _ => {}
                }
                if self.apart.holds(i, j) {
                    return false;
                }
                let met = match sole(&x, &y) {
                    Some((Side::First, _, _, kids)) => self.any(kids.iter().map(|&k| (k, j))),
                    Some((Side::Second, _, _, kids)) => self.any(kids.iter().map(|&k| (i, k))),
                    None => {
                        let (View::Test { cuts: ca, kids: ka, .. }, View::Test { cuts: cb, kids: kb, .. }) = (&x, &y) else { unreachable!() };
                        self.any(zip(ca, cb).1.iter().map(|&(x, y)| (ka[x], kb[y])))
                    }
                };
                if !met {
                    self.apart.add(i, j);
                }
                met
            }
        }
        Run { a: self.src(), b: other.src(), apart: Seen::default(), steps: Steps::begin() }.go(self.root(), other.root())
    }
}
