// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A condition over named whole numbers.
//!
//! What it means is a [`Diagram`], which every question about it asks: whether it holds, whether two are the same,
//! whether it can hold at all. How it is spelled is a disjunctive normal form — an OR of ANDs — kept beside the
//! diagram for writers. One empty clause is true, an AND of nothing, and no clauses at all are false, an OR of nothing.

use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use crate::diagram::{self, Diagram, Values};
use crate::limit::Steps;

mod clauses;
#[cfg(feature = "serde")]
mod written;

// Spelled clause by clause an answer costs the product of its parts: past this it is held by its meaning alone.
const SPELLED: usize = 4096;

/// A condition: an OR of clauses, each an AND of [`Term`]s. Two are equal exactly when they hold at the same states,
/// however each is written.
///
/// A condition keeps the clauses it was made from, and works out its meaning when first needed. One made from a meaning
/// by [`Self::of`], or joined from others past 4,096 clauses, is held by its meaning instead: its clauses are written from it
/// when asked for, with names in lower case. Clones share both, so cloning is cheap.
///
/// ```
/// use tacet::{Compare, Condition};
///
/// let worn = Condition::term("hat", Compare::Eq, 1).and(&Condition::term("coat", Compare::Ne, 0));
/// assert!(worn.holds(&[("hat".to_string(), 1), ("coat".to_string(), 3)].into()));
/// assert!(!worn.holds(&[("hat".to_string(), 1)].into()));
/// assert_eq!(worn.not().not(), worn);
/// ```
#[derive(Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Condition {
    #[cfg_attr(feature = "ts", ts(skip))]
    meaning: Arc<Meaning>,
    /// OR of clauses; each clause is an AND of terms. `[[]]` is always true and `[]` is never true.
    #[cfg_attr(feature = "ts", ts(as = "Vec<Vec<Term>>"))]
    clauses: Arc<OnceLock<Vec<Vec<Term>>>>,
    #[cfg_attr(feature = "ts", ts(skip))]
    by_meaning: bool,
}

struct Meaning {
    known: OnceLock<Diagram<bool>>,
    asked: AtomicBool,
}

impl std::fmt::Debug for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Condition").field("clauses", &self.clauses()).finish()
    }
}

impl Default for Condition {
    fn default() -> Self {
        Self::never()
    }
}

impl PartialEq for Condition {
    fn eq(&self, other: &Self) -> bool {
        self.meaning() == other.meaning()
    }
}

impl Eq for Condition {}

impl Hash for Condition {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.meaning().hash(state);
    }
}

/// One comparison of a variable against a number.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Term {
    /// The variable's name. A condition ignores its ASCII case, but two terms are equal only as spelled.
    pub variable: String,
    /// How the variable is compared to the number.
    pub compare: Compare,
    /// The number.
    pub value: i32,
}

/// How a [`Term`] compares its variable to its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Compare {
    /// `==`
    Eq,
    /// `!=`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
}

impl Compare {
    /// The comparison that holds exactly where this one does not.
    pub fn negated(self) -> Self {
        match self {
            Self::Eq => Self::Ne,
            Self::Ne => Self::Eq,
            Self::Lt => Self::Ge,
            Self::Ge => Self::Lt,
            Self::Le => Self::Gt,
            Self::Gt => Self::Le,
        }
    }

    /// Whether `left` compares to `right` this way.
    pub fn holds(self, left: i32, right: i32) -> bool {
        match self {
            Self::Eq => left == right,
            Self::Ne => left != right,
            Self::Lt => left < right,
            Self::Le => left <= right,
            Self::Gt => left > right,
            Self::Ge => left >= right,
        }
    }
}

impl Condition {
    /// Holds at every state.
    pub fn always() -> Self {
        Self::made(Some(Diagram::always()), OnceLock::from(vec![Vec::new()]), false)
    }

    /// Holds at no state.
    pub fn never() -> Self {
        Self::made(Some(Diagram::never()), OnceLock::from(Vec::new()), false)
    }

    /// The condition that means `meaning`. Its clauses are written from the [cover](Diagram::cover) of it when first asked
    /// for, each variable's values as [`Values::spelled`] writes them.
    pub fn of(meaning: &Diagram<bool>) -> Self {
        Self::made(Some(meaning.clone()), OnceLock::new(), true)
    }

    /// `wanted` written as simply as it can be when only the states of `care` matter: [`Self::never`] where it holds at
    /// none of them, or there are none, and otherwise `None` where it holds at all of them.
    pub fn within(wanted: &Diagram<bool>, care: &Diagram<bool>) -> Option<Self> {
        match wanted.cover(care).as_slice() {
            [only] if only.is_empty() => None,
            cubes => Some(Self::of(&Diagram::any_of(cubes))),
        }
    }

    /// The condition these clauses spell: an OR of clauses, each an AND of its terms.
    pub fn from_clauses(clauses: Vec<Vec<Term>>) -> Self {
        Self::made(None, OnceLock::from(clauses), false)
    }

    /// `variable` compared to `value`.
    pub fn term(variable: impl Into<String>, compare: Compare, value: i32) -> Self {
        Self::from_clauses(vec![vec![Term { variable: variable.into(), compare, value }]])
    }

    /// This with each variable renamed by `rename`. One held by its meaning stays so unless a new name has a capital
    /// letter, which only clauses can keep.
    pub fn renamed(&self, rename: impl Fn(&str) -> String) -> Self {
        if self.by_meaning {
            if let Some(made) = self.meaning().renamed(&rename) {
                return Self::of(&made);
            }
            let cubes: Vec<diagram::Cube> = self.meaning().cover(&Diagram::always()).into_iter().map(|cube| cube.into_iter().map(|(variable, set)| (rename(&variable), set)).collect()).collect();
            // A diagram folds a name's case, and a caller may tell names apart by it: one with capitals is renamed in its
            // spelling.
            if !cubes.iter().flatten().any(|(variable, _)| variable.bytes().any(|b| b.is_ascii_uppercase())) {
                return Self::of(&Diagram::any_of(&cubes));
            }
        }
        Self::from_clauses(self.clauses().iter().map(|c| c.iter().map(|t| Term { variable: rename(&t.variable), ..t.clone() }).collect()).collect())
    }

    /// This once the variables `fixed` gives a value for are known. Their terms are dropped, and with them each clause
    /// they fail. `None` where a clause is left with no terms, so that this always holds.
    pub fn pinned(&self, fixed: impl Fn(&str) -> Option<i32>) -> Option<Self> {
        let mut clauses: Vec<Vec<Term>> = Vec::new();
        'clause: for clause in self.clauses() {
            let mut kept = Vec::new();
            for term in clause {
                match fixed(&term.variable) {
                    None => kept.push(term.clone()),
                    Some(value) if !term.compare.holds(value, term.value) => continue 'clause,
                    Some(_) => {}
                }
            }
            if kept.is_empty() {
                return None;
            }
            if !clauses.contains(&kept) {
                clauses.push(kept);
            }
        }
        Some(Self::from_clauses(clauses))
    }

    /// The clauses: this holds where every term of any one of them does. `[[]]` always holds and `[]` never does.
    pub fn clauses(&self) -> &[Vec<Term>] {
        self.clauses.get_or_init(|| spelled(self.meaning.known.get().expect("a condition is made with its clauses or its meaning")))
    }

    /// What this means. It is worked out from the clauses the first time and shared by clones made before or after.
    pub fn meaning(&self) -> &Diagram<bool> {
        self.meaning.known.get_or_init(|| diagram::of_clauses(self.clauses()))
    }

    fn made(meaning: Option<Diagram<bool>>, clauses: OnceLock<Vec<Vec<Term>>>, by_meaning: bool) -> Self {
        let known = meaning.map_or_else(OnceLock::new, OnceLock::from);
        Self { meaning: Arc::new(Meaning { known, asked: AtomicBool::new(false) }), clauses: Arc::new(clauses), by_meaning }
    }

    /// Whether this holds for every value, as `x < 3 or x >= 3` does.
    pub fn is_always(&self) -> bool {
        self.clauses.get().is_some_and(|clauses| clauses.iter().any(Vec::is_empty)) || self.meaning().is_always()
    }

    /// Whether this and `other` hold together for some value.
    pub fn meets(&self, other: &Self) -> bool {
        self.meaning().meets(other.meaning())
    }

    /// Whether this holds for no value, as `x > 2 and x < 1` does not.
    pub fn is_never(&self) -> bool {
        match self.meaning.known.get() {
            Some(known) => known.is_never(),
            None => !self.clauses().iter().any(|clause| diagram::can_hold(clause)),
        }
    }

    /// Every variable named, in order, as the terms spell it: one spelled two ways is listed twice. In lower case where
    /// this is held by its meaning.
    pub fn variables(&self) -> Vec<&str> {
        if self.by_meaning {
            return self.meaning().support();
        }
        let mut out: Vec<&str> = self
            .clauses()
            .iter()
            .flatten()
            .map(|t| t.variable.as_str())
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Whether this holds with the variables at the given values.
    ///
    /// Names may be in any case, and a variable `state` lacks is `0`. See [`Diagram::at_state`] for what a lookup costs.
    ///
    /// The first answer is read off the clauses. The second builds the meaning, which later answers walk.
    pub fn holds(&self, state: &BTreeMap<String, i32>) -> bool {
        let first = self.meaning.known.get().is_none() && !self.meaning.asked.swap(true, Ordering::Relaxed);
        let Some(clauses) = self.clauses.get().filter(|_| first) else { return *self.meaning().at_state(state) };
        let state = diagram::State::of(state);
        clauses.iter().any(|clause| clause.iter().all(|t| t.compare.holds(state.read(&t.variable), t.value)))
    }

    /// Where both hold. Clauses are joined pair by pair, and one that another makes needless is dropped. The answer is
    /// held by its meaning where either side is or there are more than 4,096 pairs.
    pub fn and(&self, other: &Self) -> Self {
        let wide = || self.clauses().len().saturating_mul(other.clauses().len()) > SPELLED;
        match self.by_meaning || other.by_meaning || wide() {
            true => Self::of(&self.meaning().and(other.meaning())),
            false => Self::from_clauses(clauses::both(self.clauses(), other.clauses())),
        }
    }

    /// Where this does not hold. The answer is held by its meaning where this is or it would pass 4,096 clauses.
    pub fn not(&self) -> Self {
        if self.by_meaning {
            return Self::of(&self.meaning().not());
        }
        match clauses::neither(self.clauses(), SPELLED) {
            Some(clauses) => Self::made(self.meaning.known.get().map(Diagram::not), OnceLock::from(clauses), false),
            None => Self::of(&self.meaning().not()),
        }
    }

    /// Where this holds for some value of every variable not in `kept`. The answer depends on `kept` alone.
    pub fn told_by(&self, kept: &[&str]) -> Self {
        Self::of(&self.meaning().exists(|name| !kept.iter().any(|k| k.eq_ignore_ascii_case(name))))
    }

    /// Where either holds: every clause of both, but for one that another makes needless. The answer is held by its
    /// meaning where either side is or they have more than 4,096 clauses together.
    pub fn or(&self, other: &Self) -> Self {
        if self.by_meaning || other.by_meaning || self.clauses().len() + other.clauses().len() > SPELLED {
            return Self::of(&self.meaning().or(other.meaning()));
        }
        Self::from_clauses(clauses::either(self.clauses(), other.clauses()))
    }
}

fn spelled(meaning: &Diagram<bool>) -> Vec<Vec<Term>> {
    from_cover(meaning, Values::spelled)
}

// A meaning spelled value by value multiplies each cube's values across its variables: a diagram of a few dozen nodes
// spells as hundreds of thousands of clauses, where ranged it is a few.
fn from_cover(meaning: &Diagram<bool>, spell: fn(&Values, &str) -> Vec<Vec<Term>>) -> Vec<Vec<Term>> {
    let (mut clauses, mut steps): (Vec<Vec<Term>>, Steps) = (Vec::new(), Steps::begin());
    for cube in meaning.cover(&Diagram::always()) {
        let mut out: Vec<Vec<Term>> = vec![Vec::new()];
        for (variable, set) in &cube {
            let alternatives = spell(set, variable);
            steps.took(out.len().saturating_mul(alternatives.len()));
            out = out.iter().flat_map(|clause| alternatives.iter().map(move |alt| clause.iter().chain(alt).cloned().collect())).collect();
        }
        clauses.extend(out);
    }
    clauses
}

#[cfg(test)]
mod tests;
