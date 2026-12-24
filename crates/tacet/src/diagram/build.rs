// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cell::RefCell;
use std::hash::{BuildHasher, Hash};

use fx_hash::{FxBuild, FxMap};
use smallvec::SmallVec;

use crate::limit::Steps;

use super::{lone, sealed, Diagram, Node, Repr, Set, Src, Var, View};

#[derive(Default)]
struct Scratch {
    nodes: Vec<Node>,
    kids: Vec<u32>,
    sets: Vec<Set>,
    cuts: Vec<i64>,
    met: FxMap<u64, SmallVec<[u32; 1]>>,
    tests: FxMap<u64, SmallVec<[u32; 1]>>,
    leaves: FxMap<u64, SmallVec<[u32; 1]>>,
    cut: Vec<i64>,
    kid: Vec<u32>,
    renumbered: Vec<u32>,
    reset: Vec<u32>,
    stack: Vec<(u32, bool)>,
    out: Vec<Node>,
    out_kids: Vec<u32>,
    out_sets: Vec<Set>,
    out_cuts: Vec<i64>,
}

impl Scratch {
    fn set(&mut self, var: Var) -> u32 {
        let same = |set: &Set| set.var == var && set.cuts(&self.cuts) == &*self.cut;
        let hash = |var: Var, cut: &[i64]| FxBuild::default().hash_one((var.0.as_ptr() as usize, cut));
        let found = match self.sets.len() > FEW {
            false => self.sets.iter().position(same).map(|at| at as u32),
            true => self.met.get(&hash(var, &self.cut)).and_then(|met| met.iter().copied().find(|&at| same(&self.sets[at as usize]))),
        };
        if let Some(at) = found {
            return at;
        }
        let at = self.sets.len() as u32;
        if self.sets.len() == FEW {
            for (k, set) in (0..).zip(&self.sets) {
                self.met.entry(hash(set.var, set.cuts(&self.cuts))).or_default().push(k);
            }
        }
        if self.sets.len() >= FEW {
            self.met.entry(hash(var, &self.cut)).or_default().push(at);
        }
        self.sets.push(Set { var, cuts: self.cuts.len() as u32, n: self.cut.len() as u32 });
        self.cuts.extend_from_slice(&self.cut);
        at
    }
}

thread_local! {
    static SPARE: RefCell<Vec<Scratch>> = const { RefCell::new(Vec::new()) };
}

const FEW: usize = 8;

pub(super) struct Builder<T> {
    leaves: SmallVec<[(T, u32); 4]>,
    scratch: Scratch,
}

impl<T: Clone + Eq + Hash> Builder<T> {
    pub(super) fn new() -> Self {
        let scratch = SPARE.with(|spare| spare.borrow_mut().pop()).unwrap_or_default();
        Self { leaves: SmallVec::new(), scratch }
    }

    pub(super) fn leaf(&mut self, value: T) -> u32 {
        let hash = |value: &T| FxBuild::default().hash_one(value);
        let held = |k: &u32| Some(&self.leaves[*k as usize]).filter(|(held, _)| *held == value);
        let found = match self.leaves.len() > FEW {
            false => self.leaves.iter().find(|(held, _)| *held == value),
            true => self.scratch.leaves.get(&hash(&value)).and_then(|all| all.iter().find_map(held)),
        };
        if let Some(&(_, at)) = found {
            return at;
        }
        if self.leaves.len() == FEW {
            for (k, (held, _)) in self.leaves.iter().enumerate() {
                self.scratch.leaves.entry(hash(held)).or_default().push(k as u32);
            }
        }
        if self.leaves.len() >= FEW {
            self.scratch.leaves.entry(hash(&value)).or_default().push(self.leaves.len() as u32);
        }
        let at = self.scratch.nodes.len() as u32;
        self.scratch.nodes.push(Node { set: Node::LEAF, at: self.leaves.len() as u32 });
        self.leaves.push((value, at));
        at
    }

    pub(super) fn test(&mut self, var: Var, cuts: &[i64], kids: &[u32]) -> u32 {
        let s = &mut self.scratch;
        s.cut.clear();
        s.kid.clear();
        s.kid.push(kids[0]);
        for (&cut, &kid) in cuts.iter().zip(&kids[1..]) {
            if s.kid.last() != Some(&kid) {
                s.cut.push(cut);
                s.kid.push(kid);
            }
        }
        if s.kid.len() == 1 {
            return s.kid[0];
        }
        let set = s.set(var);
        let hash = FxBuild::default().hash_one((set, &s.kid));
        let Scratch { nodes, kids, kid, .. } = &*s;
        let same = |&&at: &&u32| {
            let node = nodes[at as usize];
            node.set == set && kids[node.at as usize..node.at as usize + kid.len()] == **kid
        };
        if let Some(&at) = s.tests.get(&hash).and_then(|all| all.iter().find(same)) {
            return at;
        }
        let at = s.nodes.len() as u32;
        s.nodes.push(Node { set, at: s.kids.len() as u32 });
        s.kids.extend_from_slice(&s.kid);
        s.tests.entry(hash).or_default().push(at);
        at
    }

    pub(super) fn finish(mut self, root: u32) -> Diagram<T> {
        let mut s = std::mem::take(&mut self.scratch);
        let top = s.nodes[root as usize];
        if top.set == Node::LEAF {
            given(s);
            return lone(self.leaves.swap_remove(top.at as usize).0);
        }
        let mut held: SmallVec<[Option<T>; 4]> = std::mem::take(&mut self.leaves).into_iter().map(|(leaf, _)| Some(leaf)).collect();
        s.renumbered.resize(s.nodes.len(), u32::MAX);
        s.reset.resize(s.sets.len(), u32::MAX);
        let mut leaves: Vec<T> = Vec::with_capacity(held.len());
        s.stack.push((root, false));
        while let Some((at, expanded)) = s.stack.pop() {
            if s.renumbered[at as usize] != u32::MAX {
                continue;
            }
            let node = s.nodes[at as usize];
            if node.set == Node::LEAF {
                s.renumbered[at as usize] = s.out.len() as u32;
                s.out.push(Node { set: Node::LEAF, at: leaves.len() as u32 });
                leaves.extend(held[node.at as usize].take());
                continue;
            }
            let set = s.sets[node.set as usize];
            let kids = node.at as usize..(node.at + set.n + 1) as usize;
            if !expanded {
                s.stack.push((at, true));
                for &kid in s.kids[kids].iter().rev() {
                    if s.renumbered[kid as usize] == u32::MAX {
                        s.stack.push((kid, false));
                    }
                }
                continue;
            }
            if s.reset[node.set as usize] == u32::MAX {
                s.reset[node.set as usize] = s.out_sets.len() as u32;
                s.out_sets.push(Set { cuts: s.out_cuts.len() as u32, ..set });
                s.out_cuts.extend_from_slice(set.cuts(&s.cuts));
            }
            s.renumbered[at as usize] = s.out.len() as u32;
            s.out.push(Node { set: s.reset[node.set as usize], at: s.out_kids.len() as u32 });
            for kid in kids {
                s.out_kids.push(s.renumbered[s.kids[kid] as usize]);
            }
        }
        let made = Repr { nodes: s.out.as_slice().into(), kids: s.out_kids.as_slice().into(), sets: s.out_sets.as_slice().into(), cuts: s.out_cuts.as_slice().into(), leaves: leaves.into() };
        given(s);
        sealed(made)
    }

    pub(super) fn copied(&mut self, from: Src<'_, T>, at: u32, (done, steps): (&mut FxMap<u32, u32>, &mut Steps)) -> u32 {
        if let Some(&had) = done.get(&at) {
            return had;
        }
        let made = match from.node(at) {
            View::Leaf(x) => self.leaf(x.clone()),
            View::Test { var, cuts, kids } => {
                steps.down(kids.len());
                let kids: SmallVec<[u32; 8]> = kids.iter().map(|&k| self.copied(from, k, (done, steps))).collect();
                steps.up();
                self.test(var, cuts, &kids)
            }
        };
        done.insert(at, made);
        made
    }
}

// Clearing a map costs its capacity, not its entries: a spare kept at the size of one large value made every
// operation after it in the process pay for that value. Below a few hundred entries a clear costs
// less than the allocation a shrink brings back.
const SMALL: usize = 256;

pub(super) fn emptied<K: Eq + Hash, V>(map: &mut FxMap<K, V>) {
    let used = map.len().max(SMALL);
    map.clear();
    if map.capacity() > 4 * used {
        map.shrink_to(used);
    }
}

fn given(mut s: Scratch) {
    s.nodes.clear();
    s.kids.clear();
    s.sets.clear();
    s.cuts.clear();
    s.renumbered.clear();
    s.reset.clear();
    s.stack.clear();
    s.out.clear();
    s.out_kids.clear();
    s.out_sets.clear();
    s.out_cuts.clear();
    emptied(&mut s.met);
    emptied(&mut s.tests);
    emptied(&mut s.leaves);
    SPARE.with(|spare| {
        let mut spare = spare.borrow_mut();
        if spare.len() < 8 {
            spare.push(s);
        }
    });
}

pub(super) type Zipped = (SmallVec<[i64; 8]>, SmallVec<[(usize, usize); 9]>);

pub(super) fn zip(a: &[i64], b: &[i64]) -> Zipped {
    let (mut cuts, mut pairs): Zipped = (SmallVec::new(), SmallVec::new());
    let (mut x, mut y) = (0, 0);
    loop {
        pairs.push((x, y));
        let next = match (a.get(x), b.get(y)) {
            (Some(&p), Some(&q)) => p.min(q),
            (Some(&p), None) => p,
            (None, Some(&q)) => q,
            (None, None) => break,
        };
        cuts.push(next);
        if a.get(x) == Some(&next) {
            x += 1;
        }
        if b.get(y) == Some(&next) {
            y += 1;
        }
    }
    (cuts, pairs)
}
