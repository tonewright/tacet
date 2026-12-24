// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::limit::Steps;

use super::build::zip;
use super::ops::{first, parted, Seen};
use super::{Diagram, Src, Values, View};

impl Diagram<bool> {
    /// Whether this holds at some state with each variable `held` gives values for at one of them, each apart from the
    /// rest: found without making the diagram of those states.
    pub fn holds_within<'v>(&self, held: impl Fn(&str) -> Option<&'v Values>) -> bool {
        let src = self.src();
        let mut open: Vec<bool> = Vec::with_capacity(src.len() as usize);
        for at in 0..src.len() {
            let here = match src.node(at) {
                View::Leaf(holds) => *holds,
                View::Test { var, cuts, kids } => {
                    let live = |k: usize| open[kids[k] as usize];
                    match held(var.0) {
                        None => (0..kids.len()).any(live),
                        Some(values) => (0..kids.len()).any(|k| live(k) && values.meet(k.checked_sub(1).map(|k| cuts[k]), cuts.get(k).copied())),
                    }
                }
            };
            open.push(here);
        }
        open.last() == Some(&true)
    }

    /// Whether this and `other` hold together at some state, found without making the diagram of both.
    pub fn meets(&self, other: &Self) -> bool {
        struct Run<'a> {
            a: Src<'a, bool>,
            b: Src<'a, bool>,
            apart: Seen,
            steps: Steps,
        }
        impl Run<'_> {
            fn go(&mut self, i: u32, j: u32) -> bool {
                match (self.a.node(i), self.b.node(j)) {
                    (View::Leaf(false), _) | (_, View::Leaf(false)) => return false,
                    (View::Leaf(true), _) | (_, View::Leaf(true)) => return true,
                    _ => {}
                }
                if self.apart.holds(i, j) {
                    return false;
                }
                let Some(on) = first(self.a.var(i), self.b.var(j)) else { unreachable!() };
                let own = ([i], [j]);
                let (ca, ka) = parted(self.a, i, on).unwrap_or((&[], &own.0));
                let (cb, kb) = parted(self.b, j, on).unwrap_or((&[], &own.1));
                let pairs = zip(ca, cb).1;
                self.steps.down(pairs.len());
                let met = pairs.into_iter().any(|(x, y)| self.go(ka[x], kb[y]));
                self.steps.up();
                if !met {
                    self.apart.add(i, j);
                }
                met
            }
        }
        Run { a: self.src(), b: other.src(), apart: Seen::taken(), steps: Steps::begin() }.go(self.root(), other.root())
    }
}
