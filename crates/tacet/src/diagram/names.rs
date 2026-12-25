// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cell::RefCell;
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

pub(crate) fn read(state: &BTreeMap<String, i32>, name: &str) -> i32 {
    let found = |name: &str| state.get(name).or_else(|| state.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v)).copied();
    match name.bytes().any(|b| b.is_ascii_uppercase()) {
        true => found(&name.to_ascii_lowercase()),
        false => found(name),
    }
    .unwrap_or(0)
}

pub(crate) fn folded(name: &str) -> Var {
    let lower: std::borrow::Cow<'_, str> = match name.bytes().any(|b| b.is_ascii_uppercase()) {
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
