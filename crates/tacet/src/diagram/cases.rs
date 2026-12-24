// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cell::RefCell;
use std::hash::Hash;

use fx_hash::FxMap;

use super::Diagram;

type Rows<T> = RefCell<(Vec<Vec<T>>, FxMap<Vec<T>, u32>)>;

impl Diagram<bool> {
    /// Each tuple of the parts' leaves met where this holds, once, and which of them each state meets by its place
    /// among them, none where this does not hold: a part constant there gives its one leaf to every tuple.
    pub fn cases<T: Clone + Eq + Hash>(&self, parts: &[&Diagram<T>]) -> (Diagram<Option<u32>>, Vec<Vec<T>>) {
        let varying: Vec<&Diagram<T>> = parts.iter().copied().filter(|part| part.constant().is_none()).collect();
        let rows: Rows<T> = RefCell::new((vec![Vec::new()], FxMap::default()));
        let ways = varying.iter().fold(self.map(|&on| on.then_some(0u32)), |all, part| {
            all.apply(part, |held, leaf| {
                let (rows, ids) = &mut *rows.borrow_mut();
                let row: Vec<T> = rows[(*held)? as usize].iter().cloned().chain([leaf.clone()]).collect();
                Some(*ids.entry(row).or_insert_with_key(|row| {
                    rows.push(row.clone());
                    rows.len() as u32 - 1
                }))
            })
        });
        let rows = rows.into_inner().0;
        let met: FxMap<u32, u32> = ways.leaves().flatten().enumerate().map(|(at, &id)| (id, at as u32)).collect();
        let mut tuples = vec![Vec::new(); met.len()];
        for (&id, &at) in &met {
            let mut varied = rows[id as usize].iter();
            tuples[at as usize] = parts.iter().filter_map(|part| part.constant().or_else(|| varied.next()).cloned()).collect();
        }
        (ways.map(|way| way.map(|id| met[&id])), tuples)
    }
}
