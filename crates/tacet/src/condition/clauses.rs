// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The algebra of clauses: each term is known by a number while clauses are joined, and its name copied once a clause
//! is kept.

use std::collections::BTreeMap;

use fx_hash::{FxMap, FxSet};
use smallvec::SmallVec;

use super::{Compare, Term};
use crate::diagram::{folded, Values, Var};

type Ids = SmallVec<[u32; 8]>;

struct Known<'a> {
    term: &'a Term,
    name: u32,
    var: Var,
    values: Values,
}

#[derive(Default)]
struct Terms<'a> {
    known: Vec<Known<'a>>,
    ids: FxMap<&'a Term, u32>,
    names: FxMap<&'a str, (u32, Var)>,
}

pub(super) fn both(left: &[Vec<Term>], right: &[Vec<Term>]) -> Vec<Vec<Term>> {
    let mut terms = Terms::default();
    let (left, right) = (terms.read(left), terms.read(right));
    terms.spelled(&terms.joined(&left, &right))
}

pub(super) fn either(left: &[Vec<Term>], right: &[Vec<Term>]) -> Vec<Vec<Term>> {
    let mut terms = Terms::default();
    let (left, right) = (terms.read(left), terms.read(right));
    let mut kept = Kept::default();
    for clause in left.iter().chain(&right).filter_map(|clause| terms.simplified(clause, &[])) {
        if !kept.absorb(clause) {
            break;
        }
    }
    terms.spelled(&kept.into_clauses())
}

/// The clauses where none of `clauses` holds, `None` once they pass `most`.
pub(super) fn neither(clauses: &[Vec<Term>], most: usize) -> Option<Vec<Vec<Term>>> {
    let negated: Vec<Vec<Term>> = clauses.iter().map(|clause| clause.iter().map(|t| Term { compare: t.compare.negated(), ..t.clone() }).collect()).collect();
    let mut terms = Terms::default();
    let mut out = vec![Ids::new()];
    for clause in terms.read(&negated) {
        let alternatives: Vec<Ids> = clause.into_iter().map(|id| Ids::from_slice(&[id])).collect();
        out = terms.joined(&out, &alternatives);
        if out.is_empty() {
            break;
        }
        if out.len() > most {
            return None;
        }
    }
    Some(terms.spelled(&out))
}

impl<'a> Terms<'a> {
    fn read(&mut self, clauses: &'a [Vec<Term>]) -> Vec<Ids> {
        clauses.iter().map(|clause| clause.iter().map(|term| self.id(term)).collect()).collect()
    }

    fn id(&mut self, term: &'a Term) -> u32 {
        if let Some(&id) = self.ids.get(term) {
            return id;
        }
        let next = self.names.len() as u32;
        let (name, var) = *self.names.entry(&term.variable).or_insert_with(|| (next, folded(&term.variable)));
        let id = self.known.len() as u32;
        self.known.push(Known { term, name, var, values: Values::compare(term.compare, term.value) });
        self.ids.insert(term, id);
        id
    }

    fn joined(&self, left: &[Ids], right: &[Ids]) -> Vec<Ids> {
        let mut kept = Kept::default();
        'built: for l in left {
            for clause in right.iter().filter_map(|r| self.simplified(l, r)) {
                if !kept.absorb(clause) {
                    break 'built;
                }
            }
        }
        kept.into_clauses()
    }

    fn simplified(&self, left: &[u32], right: &[u32]) -> Option<Ids> {
        let mut seen = Ids::with_capacity(left.len() + right.len());
        for &id in left.iter().chain(right) {
            if !seen.contains(&id) {
                seen.push(id);
            }
        }
        let mut pinned: SmallVec<[(u32, i32); 8]> = SmallVec::new();
        for known in seen.iter().map(|&id| self.known(id)).filter(|known| known.term.compare == Compare::Eq) {
            match pinned.iter().any(|&(name, _)| name == known.name) {
                true => return None,
                false => pinned.push((known.name, known.term.value)),
            }
        }
        let mut out = Ids::with_capacity(seen.len());
        for id in seen {
            let known = self.known(id);
            let pin = pinned.iter().find(|(name, _)| known.term.compare == Compare::Ne && *name == known.name);
            match pin {
                Some(&(_, value)) if value == known.term.value => return None,
                Some(_) => {}
                None => out.push(id),
            }
        }
        self.can_hold(&out).then_some(out)
    }

    fn can_hold(&self, clause: &[u32]) -> bool {
        clause.iter().enumerate().all(|(at, &id)| {
            let known = self.known(id);
            if clause[..at].iter().any(|&before| self.known(before).var == known.var) {
                return true;
            }
            let mut rest = clause[at + 1..].iter().map(|&id| self.known(id)).filter(|other| other.var == known.var).peekable();
            match rest.peek() {
                None => !known.values.is_empty(),
                Some(_) => !rest.fold(known.values.clone(), |held, other| held.intersect(&other.values)).is_empty(),
            }
        })
    }

    fn known(&self, id: u32) -> &Known<'a> {
        &self.known[id as usize]
    }

    fn spelled(&self, clauses: &[Ids]) -> Vec<Vec<Term>> {
        clauses.iter().map(|clause| clause.iter().map(|&id| self.known(id).term.clone()).collect()).collect()
    }
}

#[derive(Default)]
struct Kept {
    slots: Vec<Option<(Ids, Ids)>>,
    by_len: BTreeMap<usize, Vec<(u64, usize)>>,
    exact: FxSet<Ids>,
}

impl Kept {
    fn absorb(&mut self, clause: Ids) -> bool {
        if clause.is_empty() {
            self.slots.clear();
            self.slots.push(Some((Ids::new(), Ids::new())));
            return false;
        }
        let mut ids = clause.clone();
        ids.sort_unstable();
        if self.exact.contains(&ids) {
            return true;
        }
        let bits = ids.iter().fold(0u64, |bits, id| bits | 1 << (id % 64));
        let narrower = |&(had, at): &(u64, usize)| had & !bits == 0 && self.slots[at].as_ref().is_some_and(|(_, kept)| within(kept, &ids));
        if self.by_len.range(..ids.len()).flat_map(|(_, at)| at).any(narrower) {
            return true;
        }
        for &(had, at) in self.by_len.range(ids.len() + 1..).flat_map(|(_, at)| at) {
            if bits & !had == 0 && self.slots[at].as_ref().is_some_and(|(_, kept)| within(&ids, kept)) {
                if let Some((_, kept)) = self.slots[at].take() {
                    self.exact.remove(&kept);
                }
            }
        }
        self.by_len.entry(ids.len()).or_default().push((bits, self.slots.len()));
        self.exact.insert(ids.clone());
        self.slots.push(Some((clause, ids)));
        true
    }

    fn into_clauses(self) -> Vec<Ids> {
        self.slots.into_iter().flatten().map(|(clause, _)| clause).collect()
    }
}

fn within(narrow: &[u32], wide: &[u32]) -> bool {
    let mut wide = wide.iter();
    narrow.iter().all(|n| wide.by_ref().any(|w| w == n))
}
