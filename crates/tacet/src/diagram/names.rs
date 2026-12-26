// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::sync::{LazyLock, Mutex};

use fx_hash::FxSet;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Var(pub(super) &'static str);

impl Var {
    pub(crate) fn name(self) -> &'static str {
        self.0
    }
}

impl PartialEq for Var {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl Eq for Var {}

impl Hash for Var {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_usize(self.0.as_ptr() as usize);
    }
}

impl PartialOrd for Var {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Var {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self == other {
            return std::cmp::Ordering::Equal;
        }
        self.0.cmp(other.0)
    }
}

static NAMES: LazyLock<Mutex<FxSet<&'static str>>> = LazyLock::new(Default::default);

thread_local! {
    // The names a thread has met, so that only a new one waits on the others.
    static MET: RefCell<FxSet<&'static str>> = RefCell::default();
}

/// A state asked by names in any case. Whether it holds one with a capital is found once, at the first name it lacks.
pub(crate) struct State<'a> {
    held: &'a BTreeMap<String, i32>,
    capitals: Cell<Option<bool>>,
}

impl<'a> State<'a> {
    pub(crate) fn of(held: &'a BTreeMap<String, i32>) -> Self {
        Self { held, capitals: Cell::new(None) }
    }

    pub(crate) fn read(&self, name: &str) -> i32 {
        let lower: Cow<'_, str> = match has_capitals(name) {
            true => name.to_ascii_lowercase().into(),
            false => name.into(),
        };
        if let Some(&value) = self.held.get(lower.as_ref()) {
            return value;
        }
        let capitals = self.capitals.get().unwrap_or_else(|| self.held.keys().any(|name| has_capitals(name)));
        self.capitals.set(Some(capitals));
        if !capitals {
            return 0;
        }
        self.held.iter().find(|(name, _)| name.eq_ignore_ascii_case(&lower)).map_or(0, |(_, &value)| value)
    }
}

fn has_capitals(name: &str) -> bool {
    name.bytes().any(|b| b.is_ascii_uppercase())
}

pub(crate) fn folded(name: &str) -> Var {
    let lower: Cow<'_, str> = match has_capitals(name) {
        true => name.to_ascii_lowercase().into(),
        false => name.into(),
    };
    MET.with_borrow_mut(|met| match met.get(lower.as_ref()) {
        Some(&held) => Var(held),
        None => {
            let held = kept(&lower);
            met.insert(held);
            Var(held)
        }
    })
}

pub(crate) fn known(name: &str) -> Option<Var> {
    let names = NAMES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    names.get(name.to_ascii_lowercase().as_str()).map(|&held| Var(held))
}

fn kept(name: &str) -> &'static str {
    let mut names = NAMES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(&held) = names.get(name) {
        return held;
    }
    let held: &'static str = Box::leak(name.into());
    names.insert(held);
    held
}
