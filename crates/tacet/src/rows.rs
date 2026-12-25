// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A value given by rows of conditions, the first row that holds giving it.

use std::borrow::Borrow;
use std::collections::BTreeMap;
use std::hash::Hash;

use super::{Condition, Diagram};

/// The value of the first row that holds at each state, and `otherwise` where none does.
///
/// ```
/// use tacet::{first_holding, Compare, Diagram};
///
/// let hat = |compare, value| Diagram::compare("hat", compare, value);
/// let name = first_holding([(hat(Compare::Eq, 1), "red"), (hat(Compare::Ge, 1), "other")], "none");
/// assert_eq!([0, 1, 5].map(|value| *name.at(|_| value)), ["none", "red", "other"]);
/// ```
pub fn first_holding<T: Clone + Eq + Hash, D: Borrow<Diagram<bool>>>(rows: impl IntoIterator<Item = (D, T)>, otherwise: T) -> Diagram<T> {
    let rows: Vec<(D, T)> = rows.into_iter().collect();
    rows.into_iter().rev().fold(Diagram::leaf(otherwise), |below, (holds, value)| holds.borrow().select(&Diagram::leaf(value), &below))
}

/// [`first_holding`] with a number for each value, for values that cannot be hashed: 1 more than the place of the first
/// row with an equal value, and 0 where no row holds.
pub fn first_holding_numbered<'t, T: PartialEq + 't, D: Borrow<Diagram<bool>>>(rows: impl IntoIterator<Item = (D, &'t T)>) -> Diagram<u32> {
    let rows: Vec<(D, &T)> = rows.into_iter().collect();
    let numbers: Vec<u32> = rows.iter().enumerate().map(|(at, (_, value))| rows.iter().position(|(_, other)| other == value).unwrap_or(at) as u32 + 1).collect();
    first_holding(rows.into_iter().zip(numbers).map(|((holds, _), number)| (holds, number)), 0)
}

/// A value given by rows of conditions, and none where no row holds. Two rows with different values never hold at one
/// state, so the order of the rows does not matter.
///
/// ```
/// use tacet::{Compare, Condition, Rows};
///
/// let hat = |value| Condition::term("hat", Compare::Eq, value);
/// let rows = Rows::of(vec![(hat(1), "red"), (hat(2), "blue")]).unwrap();
/// assert_eq!(rows.at(&[("hat".to_string(), 2)].into()), Some(&"blue"));
/// assert!(Rows::of(vec![(hat(1), "red"), (Condition::always(), "blue")]).is_none());
/// ```
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Rows<T>(Vec<(Condition, T)>);

impl<T> Default for Rows<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

/// Read back as written; refused where two rows of different values hold at one state.
#[cfg(feature = "serde")]
impl<'de, T: serde::Deserialize<'de> + PartialEq> serde::Deserialize<'de> for Rows<T> {
    fn deserialize<D: serde::Deserializer<'de>>(read: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(rename = "Rows")]
        struct Read<T>(Vec<(Condition, T)>);
        Self::of(Read::deserialize(read)?.0).ok_or_else(|| serde::de::Error::custom("rows that meet"))
    }
}

impl<T: PartialEq> Rows<T> {
    /// These rows, or `None` where two with different values hold at one state.
    pub fn of(rows: Vec<(Condition, T)>) -> Option<Self> {
        let meet = |(at, (holds, value)): (usize, &(Condition, T))| rows[at..].iter().any(|(other, had)| had != value && holds.meets(other));
        (!rows.iter().enumerate().any(meet)).then_some(Self(rows))
    }

    /// Rows from `ways` with the conditions of equal values joined by OR, or `None` where two different values hold at one
    /// state. Pass `every` as true where `ways` are known to cover every state: a single value is then given everywhere.
    pub fn by_way(ways: impl IntoIterator<Item = (Condition, T)>, every: bool) -> Option<Self> {
        let mut rows: Vec<(Condition, T)> = Vec::new();
        for (when, value) in ways {
            match rows.iter_mut().find(|(_, had)| *had == value) {
                Some((holds, _)) => *holds = holds.or(&when),
                None => rows.push((when, value)),
            }
        }
        match rows.len() {
            1 if every => Some(Self::always(rows.remove(0).1)),
            _ => Self::of(rows),
        }
    }

    /// The value at each state as a number, as [`first_holding_numbered`] gives it.
    pub fn numbered(&self) -> Diagram<u32> {
        first_holding_numbered(self.0.iter().map(|(holds, value)| (holds.meaning(), value)))
    }
}

impl<T> Rows<T> {
    /// `value` as one row that holds at every state.
    pub fn always(value: T) -> Self {
        Self(vec![(Condition::always(), value)])
    }

    /// The value at `state`: the first row that holds there gives it, `None` where none holds.
    pub fn at(&self, state: &BTreeMap<String, i32>) -> Option<&T> {
        self.0.iter().find(|(holds, _)| holds.holds(state)).map(|(_, value)| value)
    }

    /// Each row: where it holds, and the value it gives there.
    pub fn rows(&self) -> &[(Condition, T)] {
        &self.0
    }

    /// The rows that matter where `when` holds: a row that never holds there is left out, and a row that is the only one
    /// left and holds everywhere there becomes one that always holds.
    pub fn within(&self, when: &Diagram<bool>) -> Self
    where
        T: Clone,
    {
        if let [(holds, _)] = &self.0[..] {
            if holds.is_always() {
                return self.clone();
            }
        }
        let met: Vec<&(Condition, T)> = self.0.iter().filter(|(holds, _)| when.meets(holds.meaning())).collect();
        match met[..] {
            [(holds, value)] if !when.meets(&holds.meaning().not()) => Self(vec![(Condition::always(), value.clone())]),
            _ => Rows(met.into_iter().cloned().collect()),
        }
    }

    /// The rows whose value `keep` is true of. Where the others held, there is no value.
    pub fn kept(&self, keep: impl Fn(&T) -> bool) -> Self
    where
        T: Clone,
    {
        Rows(self.0.iter().filter(|(_, value)| keep(value)).cloned().collect())
    }

    /// Each value replaced by `f` of it, under the same condition.
    pub fn map<U>(&self, mut f: impl FnMut(&T) -> U) -> Rows<U> {
        Rows(self.0.iter().map(|(holds, value)| (holds.clone(), f(value))).collect())
    }

    /// Each value replaced by `f` of it, under the same condition, or the first error `f` gives.
    pub fn try_map<U, E>(&self, mut f: impl FnMut(&T) -> Result<U, E>) -> Result<Rows<U>, E> {
        self.0.iter().map(|(holds, value)| Ok((holds.clone(), f(value)?))).collect::<Result<Vec<_>, E>>().map(Rows)
    }
}

#[cfg(test)]
mod tests;
