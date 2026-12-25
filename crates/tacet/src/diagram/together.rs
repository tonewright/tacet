// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use super::{Diagram, Var, View};

const BITS: usize = 64;

/// Many conditions to be asked in pairs whether they meet, faster than [`Diagram::meets`] on each pair: most pairs that
/// do not meet are told apart by one variable, which a bit test answers.
///
/// ```
/// use tacet::{Compare, Diagram, Together};
///
/// let hat = |value| Diagram::compare("hat", Compare::Eq, value);
/// let (one, two, any) = (hat(1), hat(2), Diagram::always());
/// let together = Together::of(vec![&one, &two, &any]);
/// assert!(!together.meet(0, 1) && together.meet(1, 2));
/// ```
pub struct Together<'a> {
    all: Vec<&'a Diagram<bool>>,
    variables: usize,
    can: Vec<u64>,
}

impl<'a> Together<'a> {
    /// Prepares `all`. Each is then named by its place in it.
    pub fn of(all: Vec<&'a Diagram<bool>>) -> Self {
        let mut cuts: BTreeMap<Var, Vec<i64>> = BTreeMap::new();
        for one in &all {
            for set in one.sets() {
                cuts.entry(set.var).or_default().extend(one.cuts(*set));
            }
        }
        for cuts in cuts.values_mut() {
            cuts.sort_unstable();
            cuts.dedup();
        }
        let cuts: Vec<(Var, Vec<i64>)> = cuts.into_iter().collect();
        let can = all.iter().flat_map(|one| can(one, &cuts)).collect();
        Self { all, variables: cuts.len(), can }
    }

    /// Whether the two at places `a` and `b` both hold at some state.
    ///
    /// # Panics
    ///
    /// Where either place is past the end.
    pub fn meet(&self, a: usize, b: usize) -> bool {
        let can = |at: usize| &self.can[at * self.variables..(at + 1) * self.variables];
        can(a).iter().zip(can(b)).all(|(a, b)| a & b != 0) && self.all[a].meets(self.all[b])
    }
}

// The ranges past the last bit share it, so two of them read as one that may meet, never as two that cannot.
fn can(one: &Diagram<bool>, cuts: &[(Var, Vec<i64>)]) -> Vec<u64> {
    let (src, count) = (one.src(), cuts.len());
    let mut held = vec![0u64; src.len() as usize * count];
    for at in 0..src.len() {
        let (below, here) = held.split_at_mut(at as usize * count);
        let here = &mut here[..count];
        match src.node(at) {
            View::Leaf(holds) => here.fill(if *holds { u64::MAX } else { 0 }),
            View::Test { var, cuts: own, kids } => {
                let v = cuts.binary_search_by(|(had, _)| had.cmp(&var)).expect("a variable it tests");
                let place = |cut: i64| cuts[v].1.partition_point(|&c| c <= cut).min(BITS - 1);
                let mut can = 0;
                for (k, &kid) in kids.iter().enumerate() {
                    let kid = &below[kid as usize * count..][..count];
                    if kid[v] == 0 {
                        continue;
                    }
                    here.iter_mut().zip(kid).for_each(|(here, kid)| *here |= kid);
                    let from = k.checked_sub(1).map_or(0, |k| place(own[k]));
                    let to = own.get(k).map_or(BITS - 1, |&cut| (cuts[v].1.partition_point(|&c| c <= cut) - 1).min(BITS - 1));
                    can |= (u64::MAX >> (BITS - 1 - to)) & (u64::MAX << from);
                }
                here[v] = can;
            }
        }
    }
    held.split_off((src.len() as usize - 1) * count)
}
