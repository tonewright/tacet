// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::Diagram;

/// Where any of many diagrams holds, gathered one at a time: each is joined with one gathered of as many as it is, so no
/// join is of one way to all the ways before it.
#[derive(Debug, Clone, Default)]
pub struct Union(Vec<(usize, Diagram<bool>)>);

impl Union {
    /// Where `one` holds too.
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

    /// Where any of those gathered holds.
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

/// Where each of many keys holds, gathered one diagram at a time, in the order each key was first met.
#[derive(Debug, Clone)]
pub struct Unions<K>(Vec<(K, Union)>);

impl<K> Default for Unions<K> {
    fn default() -> Self {
        Unions(Vec::new())
    }
}

impl<K: PartialEq> Unions<K> {
    /// Where `one` holds, `key` does too.
    pub fn add(&mut self, key: K, one: &Diagram<bool>) {
        let at = self.0.iter().position(|(had, _)| *had == key).unwrap_or_else(|| {
            self.0.push((key, Union::default()));
            self.0.len() - 1
        });
        self.0[at].1.add(one);
    }

    /// Each key and where it holds.
    pub fn whole(self) -> Vec<(K, Diagram<bool>)> {
        self.0.into_iter().map(|(key, when)| (key, when.whole())).collect()
    }
}
