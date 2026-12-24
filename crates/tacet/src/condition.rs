// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A condition over named whole numbers.
//!
//! What it means is a [`Diagram`], which every question about it asks: whether it holds, whether two are the same,
//! whether it can hold at all. How it is spelled is a disjunctive normal form — an OR of ANDs — kept beside the
//! diagram for the writers until they write from the diagram.
//!
//! Two conventions carry the algebra, and getting them the wrong way round
//! inverts everything: **one empty clause is TRUE** (an AND of no requirements
//! is satisfied), and **no clauses at all is FALSE** (an OR of no alternatives
//! is not).

use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use crate::diagram::{self, Diagram, Values};

#[cfg(feature = "serde")]
mod written;

// Spelled clause by clause an answer costs the product of its parts: past this it is held by its meaning alone.
const SPELLED: usize = 4096;

/// A condition: what it means, and how it is spelled. Two are equal exactly when they hold at the same states.
///
/// One made from its meaning, by [`Self::of`] or from very many clauses, is spelled from a cover of it and keeps no
/// spelling of a name's case.
#[derive(Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Condition {
    #[cfg_attr(feature = "ts", ts(skip))]
    meaning: Arc<Meaning>,
    /// OR of clauses; each clause is an AND of terms. `[[]]` is always true and `[]` is never true.
    #[cfg_attr(feature = "ts", ts(as = "Vec<Vec<Term>>"))]
    clauses: OnceLock<Vec<Vec<Term>>>,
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
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Term {
    /// The variable's name. A condition compares names ignoring ASCII case; two terms are equal only as spelled.
    pub variable: String,
    /// How it is held against the number.
    pub compare: Compare,
    /// The number.
    pub value: i32,
}

/// How a term holds its variable against its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Compare {
    /// Is it.
    Eq,
    /// Is not it.
    Ne,
    /// Is under it.
    Lt,
    /// Is it or under it.
    Le,
    /// Is over it.
    Gt,
    /// Is it or over it.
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

    /// Whether `left` is held so against `right`.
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
    /// Holds whatever the variables are.
    pub fn always() -> Self {
        Self::made(Some(Diagram::always()), OnceLock::from(vec![Vec::new()]), false)
    }

    /// Holds nowhere.
    pub fn never() -> Self {
        Self::made(Some(Diagram::never()), OnceLock::from(Vec::new()), false)
    }

    /// The condition `meaning` is, spelled from its cover when first asked: each cube a clause, a variable's set in it
    /// as [`crate::Values::spelled`] says, one clause per range where a set holds several.
    pub fn of(meaning: &Diagram<bool>) -> Self {
        Self::made(Some(meaning.clone()), OnceLock::new(), true)
    }

    /// Where `wanted` holds within `care`, written from its cover there: never where it holds at none of
    /// `care`, else `None` where it holds wherever `care` does.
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

    /// This with each variable named as `rename` names it, one held by its
    /// meaning stays held by it, renamed cube by cube of its cover, where no new name has a capital to keep.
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

    /// This with the variables `fixed` gives a value for taken as that value: a clause one of them fails is dropped, a
    /// term one of them satisfies is dropped from its clause, and `None` where a clause is left holding at every value.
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

    /// How this is spelled: an OR of clauses, each an AND of terms, for a writer to write.
    pub fn clauses(&self) -> &[Vec<Term>] {
        self.clauses.get_or_init(|| spelled(self.meaning.known.get().expect("a condition is made with its clauses or its meaning")))
    }

    /// What this means, worked out from its clauses the first time it is asked: whatever it is asked is answered here.
    pub fn meaning(&self) -> &Diagram<bool> {
        self.meaning.known.get_or_init(|| diagram::of_clauses(self.clauses()))
    }

    fn made(meaning: Option<Diagram<bool>>, clauses: OnceLock<Vec<Vec<Term>>>, by_meaning: bool) -> Self {
        let known = meaning.map_or_else(OnceLock::new, OnceLock::from);
        Self { meaning: Arc::new(Meaning { known, asked: AtomicBool::new(false) }), clauses, by_meaning }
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

    /// Every variable this depends on, once a spelling, in name order: as its terms spell it, in lower case where this
    /// was made from its meaning.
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
    /// A variable is found by its name whatever its case, and one `state` lacks reads as `0`: a caller whose variables
    /// start at another number says so.
    ///
    /// The first answer is read off its clauses; a later one, of it or a clone of it, builds the meaning they share, whose
    /// answers are then a walk.
    pub fn holds(&self, state: &BTreeMap<String, i32>) -> bool {
        let first = self.meaning.known.get().is_none() && !self.meaning.asked.swap(true, Ordering::Relaxed);
        let Some(clauses) = self.clauses.get().filter(|_| first) else { return *self.meaning().at_state(state) };
        clauses.iter().any(|clause| clause.iter().all(|t| t.compare.holds(diagram::read(state, &t.variable), t.value)))
    }

    /// Where both hold: by meaning where either was made from one or their product passes 4,096 clauses, and
    /// otherwise clause by clause, each clause absorbed as it is made so the product is never built whole.
    pub fn and(&self, other: &Self) -> Self {
        let wide = || self.clauses().len().saturating_mul(other.clauses().len()) > SPELLED;
        match self.by_meaning || other.by_meaning || wide() {
            true => Self::of(&self.meaning().and(other.meaning())),
            false => Self::from_clauses(and_clauses(self.clauses(), other.clauses())),
        }
    }

    /// Where this does not hold: spelled as each clause's terms negated and ANDed, one clause at a time so absorption
    /// keeps it small, and by meaning where this was made from one or the spelling passes 4,096 clauses.
    pub fn not(&self) -> Self {
        if self.by_meaning {
            return Self::of(&self.meaning().not());
        }
        let mut clauses = vec![Vec::new()];
        for clause in self.clauses() {
            let alternatives: Vec<Vec<Term>> = clause.iter().map(|t| vec![Term { compare: t.compare.negated(), ..t.clone() }]).collect();
            clauses = and_clauses(&clauses, &alternatives);
            if clauses.is_empty() {
                break;
            }
            if clauses.len() > SPELLED {
                return Self::of(&self.meaning().not());
            }
        }
        Self::made(self.meaning.known.get().map(Diagram::not), OnceLock::from(clauses), false)
    }

    /// Where this holds for some value of every variable not in `kept`: what those alone decide of it.
    pub fn told_by(&self, kept: &[&str]) -> Self {
        Self::of(&self.meaning().exists(|name| !kept.iter().any(|k| k.eq_ignore_ascii_case(name))))
    }

    /// Either condition: by meaning where either was made from one or both pass 4,096 clauses together, else
    /// every clause of both, a clause another covers dropped.
    pub fn or(&self, other: &Self) -> Self {
        if self.by_meaning || other.by_meaning || self.clauses().len() + other.clauses().len() > SPELLED {
            return Self::of(&self.meaning().or(other.meaning()));
        }
        let mut clauses = Kept::default();
        for clause in self.clauses().iter().chain(other.clauses()) {
            let Some(clause) = simplify_clause(clause.clone()) else {
                continue;
            };
            if !clauses.absorb(clause) {
                break;
            }
        }
        Self::from_clauses(clauses.into_clauses())
    }
}

fn spelled(meaning: &Diagram<bool>) -> Vec<Vec<Term>> {
    from_cover(meaning, Values::spelled)
}

// A meaning spelled value by value multiplies each cube's values across its variables: a diagram of a few dozen nodes
// spells as hundreds of thousands of clauses, where ranged it is a few.
fn from_cover(meaning: &Diagram<bool>, spell: fn(&Values, &str) -> Vec<Vec<Term>>) -> Vec<Vec<Term>> {
    let mut clauses: Vec<Vec<Term>> = Vec::new();
    for cube in meaning.cover(&Diagram::always()) {
        let mut out: Vec<Vec<Term>> = vec![Vec::new()];
        for (variable, set) in &cube {
            let alternatives = spell(set, variable);
            out = out.iter().flat_map(|clause| alternatives.iter().map(move |alt| clause.iter().chain(alt).cloned().collect())).collect();
        }
        clauses.extend(out);
    }
    clauses
}

fn and_clauses(left: &[Vec<Term>], right: &[Vec<Term>]) -> Vec<Vec<Term>> {
    let mut clauses = Kept::default();
    'built: for l in left {
        for r in right {
            let mut merged = l.clone();
            merged.extend(r.iter().cloned());
            let Some(merged) = simplify_clause(merged) else {
                continue;
            };
            if !clauses.absorb(merged) {
                break 'built;
            }
        }
    }
    clauses.into_clauses()
}

#[derive(Default)]
struct Kept {
    slots: Vec<Option<(Vec<Term>, Vec<u32>)>>,
    by_len: BTreeMap<usize, Vec<usize>>,
    exact: std::collections::HashSet<Vec<u32>>,
    ids: std::collections::HashMap<(String, Compare, i32), u32>,
}

impl Kept {
    fn absorb(&mut self, clause: Vec<Term>) -> bool {
        if clause.is_empty() {
            self.slots.clear();
            self.slots.push(Some((Vec::new(), Vec::new())));
            return false;
        }
        let mut ids: Vec<u32> = clause
            .iter()
            .map(|t| {
                let next = self.ids.len() as u32;
                *self.ids.entry((t.variable.clone(), t.compare, t.value)).or_insert(next)
            })
            .collect();
        ids.sort_unstable();
        if self.exact.contains(&ids) {
            return true;
        }
        if self.by_len.range(..ids.len()).flat_map(|(_, at)| at).any(|&at| self.slots[at].as_ref().is_some_and(|(_, kept)| within(kept, &ids))) {
            return true;
        }
        for &at in self.by_len.range(ids.len() + 1..).flat_map(|(_, at)| at) {
            if self.slots[at].as_ref().is_some_and(|(_, kept)| within(&ids, kept)) {
                if let Some((_, kept)) = self.slots[at].take() {
                    self.exact.remove(&kept);
                }
            }
        }
        self.by_len.entry(ids.len()).or_default().push(self.slots.len());
        self.exact.insert(ids.clone());
        self.slots.push(Some((clause, ids)));
        true
    }

    fn into_clauses(self) -> Vec<Vec<Term>> {
        self.slots.into_iter().flatten().map(|(clause, _)| clause).collect()
    }
}

fn within(narrow: &[u32], wide: &[u32]) -> bool {
    let mut wide = wide.iter();
    narrow.iter().all(|n| wide.by_ref().any(|w| w == n))
}

fn simplify_clause(clause: Vec<Term>) -> Option<Vec<Term>> {
    let mut seen: Vec<Term> = Vec::with_capacity(clause.len());
    for term in clause {
        if !seen.contains(&term) {
            seen.push(term);
        }
    }

    let mut pinned: BTreeMap<&str, i32> = BTreeMap::new();
    for term in &seen {
        if term.compare == Compare::Eq {
            match pinned.insert(term.variable.as_str(), term.value) {
                Some(previous) if previous != term.value => return None,
                _ => {}
            }
        }
    }

    let mut out = Vec::with_capacity(seen.len());
    for term in &seen {
        if term.compare == Compare::Ne {
            match pinned.get(term.variable.as_str()) {
                Some(&pin) if pin == term.value => return None,
                Some(_) => continue,
                None => {}
            }
        }
        out.push(term.clone());
    }
    diagram::can_hold(&out).then_some(out)
}

#[cfg(test)]
mod tests;
