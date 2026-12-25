// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::Diagram;

/// Where any of many diagrams holds, gathered one at a time. Each join is of two parts gathered from about as many, which costs
/// less than joining each to all before it where they have little in common. Where an early one covers most that follow,
/// [`Diagram::or`] in a loop is better.
///
/// ```
/// use tacet::{Compare, Diagram, Union, Values};
///
/// let each: Vec<_> = (0..9).map(|value| Diagram::compare("hat", Compare::Eq, value)).collect();
/// assert_eq!(each.iter().collect::<Union>().whole(), Diagram::within("hat", &Values::of(0..9)));
/// ```
#[derive(Debug, Clone, Default)]
pub struct Union(Vec<(usize, Diagram<bool>)>);

impl Union {
    /// Adds where `one` holds.
    pub fn add(&mut self, one: &Diagram<bool>) {
        if self.0.last().is_some_and(|(_, last)| last == one) {
            return;
        }
        self.0.push((1, one.clone()));
        while let [.., (below, _), (above, _)] = self.0[..] {
            if below > above {
                break;
            }
            self.join();
        }
    }

    /// Where any of those added holds: nowhere if none was.
    pub fn whole(mut self) -> Diagram<bool> {
        while self.0.len() > 1 {
            self.join();
        }
        self.0.pop().map_or_else(Diagram::never, |(_, whole)| whole)
    }

    fn join(&mut self) {
        let (Some((n, above)), Some((had, below))) = (self.0.pop(), self.0.pop()) else { return };
        self.0.push((had + n, below.or(&above)));
    }
}

impl<'a> FromIterator<&'a Diagram<bool>> for Union {
    fn from_iter<I: IntoIterator<Item = &'a Diagram<bool>>>(each: I) -> Self {
        let mut out = Union::default();
        each.into_iter().for_each(|one| out.add(one));
        out
    }
}

/// A [`Union`] for each of a few keys, in the order each key was first added. A key is found by comparing it to each.
#[derive(Debug, Clone)]
pub struct Unions<K>(Vec<(K, Union)>);

impl<K> Default for Unions<K> {
    fn default() -> Self {
        Unions(Vec::new())
    }
}

impl<K: PartialEq> Unions<K> {
    /// Adds where `one` holds to `key`.
    pub fn add(&mut self, key: K, one: &Diagram<bool>) {
        let at = self.0.iter().position(|(had, _)| *had == key).unwrap_or_else(|| {
            self.0.push((key, Union::default()));
            self.0.len() - 1
        });
        self.0[at].1.add(one);
    }

    /// Each key with where any diagram added to it holds.
    pub fn whole(self) -> Vec<(K, Diagram<bool>)> {
        self.0.into_iter().map(|(key, when)| (key, when.whole())).collect()
    }
}
