// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The states some variables reach: each held to its values, every other free.

use std::collections::BTreeMap;

use fx_hash::FxMap;

use crate::diagram::{folded, known, Var};
use crate::{Diagram, Values};

/// The values some variables can take, each apart from the rest. A variable it does not name is free.
///
/// ```
/// use tacet::{Compare, Diagram, Reach};
///
/// let reach = Reach::new([("hat".to_string(), [0, 1])]);
/// assert!(reach.never(&Diagram::compare("hat", Compare::Eq, 2)));
/// assert!(!reach.never(&Diagram::compare("coat", Compare::Eq, 2)));
/// ```
#[derive(Default, Clone)]
pub struct Reach(FxMap<Var, Values>);

impl std::fmt::Debug for Reach {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let held: BTreeMap<&str, &Values> = self.0.iter().map(|(var, values)| (var.name(), values)).collect();
        f.debug_tuple("Reach").field(&held).finish()
    }
}

impl Reach {
    /// Limits each variable to its values. A name may be in any case, and a later entry for one variable replaces an
    /// earlier one.
    pub fn new<V: IntoIterator<Item = i32>>(held: impl IntoIterator<Item = (String, V)>) -> Self {
        Self(held.into_iter().map(|(variable, values)| (folded(&variable), Values::of(values))).collect())
    }

    /// Whether `a` depends on a variable this limits.
    pub fn bears(&self, a: &Diagram<bool>) -> bool {
        !self.0.is_empty() && a.vars().any(|var| self.0.contains_key(&var))
    }

    /// Where each of `variables` has one of its values. The others are left out: a question about some diagrams needs only
    /// the variables they depend on.
    pub fn over<S: AsRef<str>>(&self, variables: impl IntoIterator<Item = S>) -> Diagram<bool> {
        let held = variables.into_iter().filter_map(|name| {
            let name = name.as_ref();
            self.0.get(&known(name)?).map(|values| Diagram::within(name, values))
        });
        held.fold(Diagram::always(), |all, within| all.and(&within))
    }

    /// Whether `a` holds at no state this allows.
    pub fn never(&self, a: &Diagram<bool>) -> bool {
        !a.holds_where(|var| self.0.get(&var))
    }
}
