// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

use super::{Diagram, Values, View};
use crate::limit::Steps;

/// One step of a path: a variable and the range `[from, to)` it lies in, `i64::MIN` and `i64::MAX` standing for no bound.
pub type Step<'a> = (&'a str, i64, i64);

impl<T> Diagram<T> {
    /// Every path to a leaf, with the leaf. Each state lies on exactly one path. There can be exponentially many: count
    /// on [`Self::cover`](Diagram::cover) or [`crate::limited`] where the size is not known.
    pub fn paths(&self) -> Vec<(Vec<Step<'_>>, &T)> {
        let mut out = Vec::new();
        self.walk(|taken, leaf| {
            out.push((taken, leaf));
            false
        });
        out
    }

    /// Each way to a leaf `wanted` is true of, as the values each variable may have there. Ranges that lead to the same
    /// place are one set, so there are at most as many as [`Self::paths`]. Each state whose leaf is wanted lies in exactly
    /// one.
    pub fn cubes(&self, wanted: impl Fn(&T) -> bool) -> Vec<Vec<(&str, Values)>> {
        let (mut out, mut steps) = (Vec::new(), Steps::begin());
        let src = self.src();
        let mut stack: Vec<(u32, Vec<(&str, Values)>)> = vec![(src.len() - 1, Vec::new())];
        while let Some((at, taken)) = stack.pop() {
            steps.took(1 + taken.len());
            match src.node(at) {
                View::Leaf(leaf) => {
                    if wanted(leaf) {
                        out.push(taken);
                    }
                }
                View::Test { var, cuts, kids } => {
                    let mut distinct: Vec<u32> = Vec::new();
                    for &kid in kids.iter() {
                        if !distinct.contains(&kid) {
                            distinct.push(kid);
                        }
                    }
                    for &kid in distinct.iter().rev() {
                        let set = Values::from_parts(cuts, |k| kids[k] == kid);
                        let mut next = taken.clone();
                        next.push((var.0, set));
                        stack.push((kid, next));
                    }
                }
            }
        }
        out
    }

    /// The first of [`Self::paths`] whose leaf is `wanted`, found without listing the rest.
    pub fn path_to(&self, wanted: impl Fn(&T) -> bool) -> Option<Vec<Step<'_>>> {
        let mut found = None;
        self.walk(|taken, leaf| {
            let stop = wanted(leaf);
            if stop {
                found = Some(taken);
            }
            stop
        });
        found
    }

    fn walk<'a>(&'a self, mut visit: impl FnMut(Vec<Step<'a>>, &'a T) -> bool) {
        let src = self.src();
        let mut stack: Vec<(u32, Vec<Step<'_>>)> = vec![(src.len() - 1, Vec::new())];
        let mut steps = Steps::begin();
        while let Some((at, taken)) = stack.pop() {
            steps.took(1 + taken.len());
            match src.node(at) {
                View::Leaf(leaf) => {
                    if visit(taken, leaf) {
                        return;
                    }
                }
                View::Test { var, cuts, kids } => {
                    for (k, &kid) in kids.iter().enumerate().rev() {
                        let from = if k == 0 { i64::MIN } else { cuts[k - 1] };
                        let to = cuts.get(k).copied().unwrap_or(i64::MAX);
                        let mut next = taken.clone();
                        next.push((var.0, from, to));
                        stack.push((kid, next));
                    }
                }
            }
        }
    }
}
