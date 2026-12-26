// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

use std::hash::{Hash, Hasher};
use std::ops::Deref;

// Two leaves are held in place. A `SmallVec` would make a diagram of a borrowed leaf impossible to shorten or to drop after it.
pub(super) enum Leaves<T> {
    Two([T; 2]),
    Many(Box<[T]>),
}

impl<T> Leaves<T> {
    pub(super) fn of(all: impl IntoIterator<Item = T, IntoIter: ExactSizeIterator>) -> Self {
        let mut all = all.into_iter();
        match all.len() {
            2 => match (all.next(), all.next()) {
                (Some(one), Some(other)) => Self::Two([one, other]),
                _ => unreachable!("two were promised"),
            },
            _ => Self::Many(all.collect()),
        }
    }
}

impl<T> Deref for Leaves<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        match self {
            Self::Two(two) => two,
            Self::Many(many) => many,
        }
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for Leaves<T> {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        (**self).fmt(out)
    }
}

impl<T: PartialEq> PartialEq for Leaves<T> {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl<T: Eq> Eq for Leaves<T> {}

impl<T: Hash> Hash for Leaves<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (**self).hash(state);
    }
}
