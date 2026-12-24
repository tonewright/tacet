// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{from_cover, Condition, Term};
use crate::Values;

#[cfg(test)]
mod tests;

impl Serialize for Condition {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        let mut out = out.serialize_struct("Condition", 1)?;
        match self.by_meaning {
            true => out.serialize_field("clauses", &from_cover(self.meaning(), Values::ranged))?,
            false => out.serialize_field("clauses", self.clauses())?,
        }
        out.end()
    }
}

#[derive(Deserialize)]
struct Spelled {
    clauses: Vec<Vec<Term>>,
}

impl<'de> Deserialize<'de> for Condition {
    fn deserialize<D: Deserializer<'de>>(read: D) -> Result<Self, D::Error> {
        Spelled::deserialize(read).map(|spelled| Self::from_clauses(spelled.clauses))
    }
}
