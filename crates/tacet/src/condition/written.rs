// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{from_cover, Condition, Term};
use crate::{Diagram, Values};

#[cfg(test)]
mod tests;

/// For people, its clauses. In a form no person reads, a newtype `Condition` of what it was made from, its clauses or its
/// meaning, so that it is read back spelled as it was.
impl Serialize for Condition {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        if !out.is_human_readable() {
            return out.serialize_newtype_struct("Condition", &if self.by_meaning { Made::Of(self.meaning()) } else { Made::Clauses(self.clauses()) });
        }
        let mut out = out.serialize_struct("Condition", 1)?;
        match self.by_meaning {
            true => out.serialize_field("clauses", &from_cover(self.meaning(), Values::ranged))?,
            false => out.serialize_field("clauses", self.clauses())?,
        }
        out.end()
    }
}

#[derive(Serialize)]
enum Made<'a> {
    Clauses(&'a [Vec<Term>]),
    Of(&'a Diagram<bool>),
}

#[derive(Deserialize)]
enum From {
    Clauses(Vec<Vec<Term>>),
    Of(Diagram<bool>),
}

#[derive(Deserialize)]
#[serde(rename = "Condition")]
struct Read(From);

#[derive(Deserialize)]
struct Spelled {
    clauses: Vec<Vec<Term>>,
}

impl<'de> Deserialize<'de> for Condition {
    fn deserialize<D: Deserializer<'de>>(read: D) -> Result<Self, D::Error> {
        if read.is_human_readable() {
            return Spelled::deserialize(read).map(|spelled| Self::from_clauses(spelled.clauses));
        }
        Ok(match Read::deserialize(read)?.0 {
            From::Clauses(clauses) => Self::from_clauses(clauses),
            From::Of(meaning) => Self::of(&meaning),
        })
    }
}
