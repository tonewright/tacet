// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use smallvec::SmallVec;

use super::build::zip;
use crate::{Compare, Term};

const FEW: i64 = 64;

/// A set of `i32` values, held as ranges.
///
/// ```
/// use tacet::{Compare, Values};
///
/// let set = Values::of([1, 2, 3]).union(&Values::compare(Compare::Gt, 9));
/// assert_eq!(set.ranges(), [(1, 4), (10, i64::MAX)]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Values {
    cuts: SmallVec<[i64; 2]>,
    lowest: bool,
}

impl Values {
    /// Every integer.
    pub fn all() -> Self {
        Self { cuts: SmallVec::new(), lowest: true }
    }

    /// No integer.
    pub fn none() -> Self {
        Self { cuts: SmallVec::new(), lowest: false }
    }

    /// Every integer that compares to `value` this way, as [`Compare::Lt`] and 3 give every one below 3.
    pub fn compare(compare: Compare, value: i32) -> Self {
        let v = i64::from(value);
        let (cuts, lowest): (&[i64], bool) = match compare {
            Compare::Eq => (&[v, v + 1], false),
            Compare::Ne => (&[v, v + 1], true),
            Compare::Lt => (&[v], true),
            Compare::Le => (&[v + 1], true),
            Compare::Gt => (&[v + 1], false),
            Compare::Ge => (&[v], false),
        };
        Self::turning(cuts.iter().copied(), lowest)
    }

    /// Exactly these integers.
    pub fn of(values: impl IntoIterator<Item = i32>) -> Self {
        let mut listed: Vec<i64> = values.into_iter().map(i64::from).collect();
        listed.sort_unstable();
        listed.dedup();
        let mut cuts: Vec<i64> = Vec::with_capacity(2 * listed.len());
        for v in listed {
            match cuts.last_mut().filter(|end| **end == v) {
                Some(end) => *end = v + 1,
                None => cuts.extend([v, v + 1]),
            }
        }
        Self::turning(cuts, false)
    }

    /// Those in either set.
    pub fn union(&self, other: &Self) -> Self {
        self.merge(other, |a, b| a || b)
    }

    /// Those in both sets.
    pub fn intersect(&self, other: &Self) -> Self {
        self.merge(other, |a, b| a && b)
    }

    /// Those not in this set.
    pub fn complement(&self) -> Self {
        Self { cuts: self.cuts.clone(), lowest: !self.lowest }
    }

    /// Whether `value` is one of the set.
    pub fn contains(&self, value: i32) -> bool {
        self.inside(self.cuts.partition_point(|&c| c <= i64::from(value)))
    }

    pub(super) fn cuts(&self) -> &[i64] {
        &self.cuts
    }

    pub(super) fn ranged_as(&self, yes: u32, no: u32) -> SmallVec<[u32; 8]> {
        (0..=self.cuts.len()).map(|k| if self.inside(k) { yes } else { no }).collect()
    }

    fn inside(&self, range: usize) -> bool {
        self.lowest != (range % 2 == 1)
    }

    pub(super) fn meet(&self, from: Option<i64>, to: Option<i64>) -> bool {
        let first = from.map_or(0, |from| self.cuts.partition_point(|&cut| cut <= from));
        let last = to.map_or(self.cuts.len(), |to| self.cuts.partition_point(|&cut| cut < to));
        first < last || self.inside(first)
    }

    /// Whether the set holds no integer.
    pub fn is_empty(&self) -> bool {
        self.cuts.is_empty() && !self.lowest
    }

    /// Whether the set holds every integer.
    pub fn is_all(&self) -> bool {
        self.cuts.is_empty() && self.lowest
    }

    /// The set as half-open ranges `[from, to)` in order, `i64::MIN` and `i64::MAX` standing for no bound.
    pub fn ranges(&self) -> Vec<(i64, i64)> {
        let from = |at: usize| at.checked_sub(1).map_or(i64::MIN, |at| self.cuts[at]);
        let to = |at: usize| self.cuts.get(at).copied().unwrap_or(i64::MAX);
        (0..=self.cuts.len()).filter(|&at| self.inside(at)).map(|at| (from(at), to(at))).collect()
    }

    /// The integers this set leaves out, where they are 1 to 64 and neither the lowest nor the highest
    /// `i32` is among them: such a set is shortest written with `!=`.
    pub fn holes(&self) -> Option<Vec<i64>> {
        let missing = self.complement().ranges();
        let bounded = missing.iter().all(|(from, to)| *from != i64::MIN && *to != i64::MAX);
        (!missing.is_empty() && bounded && missing.iter().map(|(from, to)| to - from).sum::<i64>() <= FEW).then(|| missing.iter().flat_map(|(from, to)| *from..*to).collect())
    }

    /// The set as clauses about `variable`, any of which may hold. All but a few integers are one clause of `!=`
    /// ([`Self::holes`]), a range of up to 64 is a clause of `==` for each, and a wider one is `<`, `>=` or both. Every
    /// integer is one empty clause, and no integer is no clause.
    pub fn spelled(&self, variable: &str) -> Vec<Vec<Term>> {
        self.spelled_by(variable, FEW)
    }

    #[cfg(feature = "serde")]
    pub(crate) fn ranged(&self, variable: &str) -> Vec<Vec<Term>> {
        self.spelled_by(variable, 1)
    }

    fn spelled_by(&self, variable: &str, few: i64) -> Vec<Vec<Term>> {
        let term = |compare, value: i64| Term { variable: variable.to_string(), compare, value: clipped(value) };
        if let Some(holes) = self.holes() {
            return vec![holes.into_iter().map(|v| term(Compare::Ne, v)).collect()];
        }
        let mut out = Vec::new();
        for (from, to) in self.ranges() {
            match (from, to) {
                (i64::MIN, i64::MAX) => out.push(Vec::new()),
                (i64::MIN, to) => out.push(vec![term(Compare::Lt, to)]),
                (from, i64::MAX) => out.push(vec![term(Compare::Ge, from)]),
                (from, to) if to - from <= few => out.extend((from..to).map(|v| vec![term(Compare::Eq, v)])),
                (from, to) => out.push(vec![term(Compare::Ge, from), term(Compare::Lt, to)]),
            }
        }
        out
    }

    pub(super) fn from_parts(cuts: &[i64], inside: impl Fn(usize) -> bool) -> Self {
        let turns = cuts.iter().enumerate().filter(|&(k, _)| inside(k) != inside(k + 1)).map(|(_, &cut)| cut);
        Self::turning(turns, inside(0))
    }

    fn turning(cuts: impl IntoIterator<Item = i64>, mut lowest: bool) -> Self {
        let mut held = SmallVec::new();
        for cut in cuts {
            match cut {
                _ if cut <= i64::from(i32::MIN) => lowest = !lowest,
                _ if cut <= i64::from(i32::MAX) => held.push(cut),
                _ => {}
            }
        }
        Self { cuts: held, lowest }
    }

    fn merge(&self, other: &Self, f: impl Fn(bool, bool) -> bool) -> Self {
        let (cuts, pairs) = zip(&self.cuts, &other.cuts);
        Self::from_parts(&cuts, |k| f(self.inside(pairs[k].0), other.inside(pairs[k].1)))
    }
}

fn clipped(value: i64) -> i32 {
    i32::try_from(value.clamp(i64::from(i32::MIN), i64::from(i32::MAX))).unwrap_or_default()
}
