// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The states some variables reach: each held to its values, every other free.

use fx_hash::FxMap;

use crate::{Diagram, Values};

/// Each variable held to its values: a question of a diagram is answered over these states alone.
#[derive(Debug, Default, Clone)]
pub struct Reach(FxMap<String, Values>);

impl Reach {
    /// Each `(variable, values)` holds that variable to those values, whatever the case of its name; a later entry for one
    /// variable replaces it.
    pub fn new<V: IntoIterator<Item = i32>>(held: impl IntoIterator<Item = (String, V)>) -> Self {
        Self(held.into_iter().map(|(variable, values)| (variable.to_ascii_lowercase(), Values::of(values))).collect())
    }

    /// Whether `a` tests a variable this holds.
    pub fn bears(&self, a: &Diagram<bool>) -> bool {
        !self.0.is_empty() && a.tests(|v| self.0.contains_key(v))
    }

    /// The states reached over `variables` alone. Each variable is held apart from the rest, so a question about
    /// diagrams has the same answer over the variables they test.
    pub fn over<S: AsRef<str>>(&self, variables: impl IntoIterator<Item = S>) -> Diagram<bool> {
        let held = variables.into_iter().filter_map(|name| {
            let name = name.as_ref().to_ascii_lowercase();
            self.0.get(&name).map(|values| Diagram::within(&name, values))
        });
        held.fold(Diagram::always(), |all, within| all.and(&within))
    }

    /// Whether `a` holds at no state reached, each variable held apart from the rest.
    pub fn never(&self, a: &Diagram<bool>) -> bool {
        !a.holds_within(|v| self.0.get(v))
    }
}
