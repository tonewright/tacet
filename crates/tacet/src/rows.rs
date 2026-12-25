// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A value given by rows of conditions, the first row that holds giving it.

use std::borrow::Borrow;
use std::collections::BTreeMap;
use std::hash::Hash;

use super::{Condition, Diagram};

/// The value `rows` give at every state: the first row whose diagram holds there gives its value, and `otherwise`
/// is the value where none holds.
pub fn first_holding<T: Clone + Eq + Hash, D: Borrow<Diagram<bool>>>(rows: impl IntoIterator<Item = (D, T)>, otherwise: T) -> Diagram<T> {
    let rows: Vec<(D, T)> = rows.into_iter().collect();
    rows.into_iter().rev().fold(Diagram::leaf(otherwise), |below, (holds, value)| holds.borrow().select(&Diagram::leaf(value), &below))
}

/// [`first_holding`] of `rows` with each value numbered by the first row giving an equal one, from 1, and 0 where none
/// holds: what tells the values a state takes apart without hashing them.
pub fn first_holding_numbered<'t, T: PartialEq + 't, D: Borrow<Diagram<bool>>>(rows: impl IntoIterator<Item = (D, &'t T)>) -> Diagram<u32> {
    let rows: Vec<(D, &T)> = rows.into_iter().collect();
    let numbers: Vec<u32> = rows.iter().enumerate().map(|(at, (_, value))| rows.iter().position(|(_, other)| other == value).unwrap_or(at) as u32 + 1).collect();
    first_holding(rows.into_iter().zip(numbers).map(|((holds, _), number)| (holds, number)), 0)
}

/// A value by rows of conditions: the first row that holds gives it, none holding leaves it unstated. No two rows of
/// different values hold at one state, so their order never decides a value.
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
    /// `rows` as rows, `None` where two of different values hold at one state.
    pub fn of(rows: Vec<(Condition, T)>) -> Option<Self> {
        let meet = |(at, (holds, value)): (usize, &(Condition, T))| rows[at..].iter().any(|(other, had)| had != value && holds.meets(other));
        (!rows.iter().enumerate().any(meet)).then_some(Self(rows))
    }

    /// The value each way gives, the ways of one value joined, `None` where two of different values hold at one state. Where the caller says
    /// `every` way there is gives a value and all give one, it is that value everywhere.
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

    /// The value each state takes as a number: rows of one value share one, and none holding is 0.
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

    /// The rows as `when` meets them: those holding at none of its states are left out, and one holding at all of them
    /// is one row that always holds.
    pub fn within(&self, when: &Diagram<bool>) -> Self
    where
        T: Clone,
    {
        if let [(holds, _)] = &self.0[..] {
            if holds.is_always() {
                return self.clone();
            }
        }
        let met: Vec<&(Condition, T)> = self.0.iter().filter(|(holds, _)| !when.and(holds.meaning()).is_never()).collect();
        match met[..] {
            [(holds, value)] if when.and(&holds.meaning().not()).is_never() => Self(vec![(Condition::always(), value.clone())]),
            _ => Rows(met.into_iter().cloned().collect()),
        }
    }

    /// The rows whose value `keep` holds for, the others left unstated where they held.
    pub fn kept(&self, keep: impl Fn(&T) -> bool) -> Self
    where
        T: Clone,
    {
        Rows(self.0.iter().filter(|(_, value)| keep(value)).cloned().collect())
    }

    /// Each value mapped by `f`, where it holds as before.
    pub fn map<U>(&self, mut f: impl FnMut(&T) -> U) -> Rows<U> {
        Rows(self.0.iter().map(|(holds, value)| (holds.clone(), f(value))).collect())
    }

    /// Each value mapped by `f`, where it holds as before: mapping cannot make two rows of different values meet.
    pub fn try_map<U, E>(&self, mut f: impl FnMut(&T) -> Result<U, E>) -> Result<Rows<U>, E> {
        self.0.iter().map(|(holds, value)| Ok((holds.clone(), f(value)?))).collect::<Result<Vec<_>, E>>().map(Rows)
    }
}

#[cfg(test)]
mod tests;
