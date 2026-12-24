// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::build::zip;
use crate::{Compare, Term};

const FEW: i64 = 64;

/// A set of integers: the values a variable may hold for a test to pass, as ranges between cuts.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Values {
    pub(super) cuts: Vec<i64>,
    pub(super) inside: Vec<bool>,
}

impl Values {
    /// Every integer.
    pub fn all() -> Self {
        Self { cuts: Vec::new(), inside: vec![true] }
    }

    /// No integer.
    pub fn none() -> Self {
        Self { cuts: Vec::new(), inside: vec![false] }
    }

    /// The integers `compare` holds for against `value`, as `x < 3` holds for every `x` below 3.
    pub fn compare(compare: Compare, value: i32) -> Self {
        let v = i64::from(value);
        let (cuts, inside) = match compare {
            Compare::Eq => (vec![v, v + 1], vec![false, true, false]),
            Compare::Ne => (vec![v, v + 1], vec![true, false, true]),
            Compare::Lt => (vec![v], vec![true, false]),
            Compare::Le => (vec![v + 1], vec![true, false]),
            Compare::Gt => (vec![v + 1], vec![false, true]),
            Compare::Ge => (vec![v], vec![false, true]),
        };
        Self { cuts, inside }.held()
    }

    /// Exactly these integers.
    pub fn of(values: impl IntoIterator<Item = i32>) -> Self {
        let mut listed: Vec<i64> = values.into_iter().map(i64::from).collect();
        listed.sort_unstable();
        listed.dedup();
        let mut out = Self::none();
        for v in listed {
            match out.cuts.last_mut().filter(|end| **end == v) {
                Some(end) => *end = v + 1,
                None => {
                    out.cuts.extend([v, v + 1]);
                    out.inside.extend([true, false]);
                }
            }
        }
        out.held()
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
        Self { cuts: self.cuts.clone(), inside: self.inside.iter().map(|i| !i).collect() }
    }

    /// Whether `value` is one of the set.
    pub fn contains(&self, value: i32) -> bool {
        self.inside[self.cuts.partition_point(|&c| c <= i64::from(value))]
    }

    pub(super) fn meet(&self, from: Option<i64>, to: Option<i64>) -> bool {
        let first = from.map_or(0, |from| self.cuts.partition_point(|&cut| cut <= from));
        let last = to.map_or(self.cuts.len(), |to| self.cuts.partition_point(|&cut| cut < to));
        self.inside[first..=last].contains(&true)
    }

    /// Whether the set holds no integer.
    pub fn is_empty(&self) -> bool {
        self.inside == [false]
    }

    /// Whether the set holds every integer.
    pub fn is_all(&self) -> bool {
        self.inside == [true]
    }

    /// The set as half-open ranges `[from, to)` in order, `i64::MIN` and `i64::MAX` standing for no bound.
    pub fn ranges(&self) -> Vec<(i64, i64)> {
        let bounds: Vec<i64> = std::iter::once(i64::MIN).chain(self.cuts.iter().copied()).chain(std::iter::once(i64::MAX)).collect();
        self.inside.iter().enumerate().filter(|(_, inside)| **inside).map(|(at, _)| (bounds[at], bounds[at + 1])).collect()
    }

    /// The integers this set leaves out, where it is every integer but a few: what a writer spells as one clause of
    /// `!=`, since a set of several ranges spelled a range at a time multiplies with every other variable of its clause.
    pub fn holes(&self) -> Option<Vec<i64>> {
        let missing = self.complement().ranges();
        let bounded = missing.iter().all(|(from, to)| *from != i64::MIN && *to != i64::MAX);
        (!missing.is_empty() && bounded && missing.iter().map(|(from, to)| to - from).sum::<i64>() <= FEW).then(|| missing.iter().flat_map(|(from, to)| *from..*to).collect())
    }

    /// The set as terms on `variable`, as alternatives: every integer but a few one clause of `!=` ([`Self::holes`]),
    /// a few values one `==` each, and a wider range `<`, `>=` or both. Every integer is one empty alternative, and no
    /// integer none.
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

    pub(super) fn from_parts(cuts: Vec<i64>, inside: Vec<bool>) -> Self {
        Self { cuts, inside }.held()
    }

    fn held(self) -> Self {
        let (lowest, highest) = (i64::from(i32::MIN), i64::from(i32::MAX));
        let mut out = Self { cuts: Vec::new(), inside: vec![self.inside[self.cuts.partition_point(|&c| c <= lowest)]] };
        for (k, &cut) in self.cuts.iter().enumerate().filter(|(_, &c)| c > lowest && c <= highest) {
            if out.inside.last() != Some(&self.inside[k + 1]) {
                out.cuts.push(cut);
                out.inside.push(self.inside[k + 1]);
            }
        }
        out
    }

    fn merge(&self, other: &Self, f: impl Fn(bool, bool) -> bool) -> Self {
        let (cuts, pairs) = zip(&self.cuts, &other.cuts);
        let mut out = Self { cuts: Vec::with_capacity(cuts.len()), inside: vec![f(self.inside[pairs[0].0], other.inside[pairs[0].1])] };
        for (&cut, &(x, y)) in cuts.iter().zip(&pairs[1..]) {
            let inside = f(self.inside[x], other.inside[y]);
            if out.inside.last() != Some(&inside) {
                out.cuts.push(cut);
                out.inside.push(inside);
            }
        }
        out
    }
}

fn clipped(value: i64) -> i32 {
    i32::try_from(value.clamp(i64::from(i32::MIN), i64::from(i32::MAX))).unwrap_or_default()
}
