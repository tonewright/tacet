// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

use std::cell::RefCell;
use std::hash::{BuildHasher, Hash};

use fx_hash::{FxBuild, FxMap};
use smallvec::SmallVec;

use crate::limit::Steps;

use super::index::Index;
use super::leaves::Leaves;
use super::{lone, sealed, Body, Diagram, Node, Repr, Set, Src, Var, View};

#[derive(Default)]
struct Scratch {
    nodes: Vec<Node>,
    kids: Vec<u32>,
    sets: Vec<Set>,
    cuts: Vec<i64>,
    met: Index,
    tests: Index,
    leaves: Index,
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
    fn set(&mut self, var: Var, cut: &[i64]) -> u32 {
        let same = |set: &Set| set.var == var && set.cuts(&self.cuts) == cut;
        let hash = |var: Var, cut: &[i64]| FxBuild::default().hash_one((var, cut));
        let found = match self.sets.len() > FEW {
            false => self.sets.iter().position(same).map(|at| at as u32),
            true => self.met.find(hash(var, cut), |at| same(&self.sets[at as usize])),
        };
        if let Some(at) = found {
            return at;
        }
        let at = self.sets.len() as u32;
        if self.sets.len() == FEW {
            for (k, set) in (0..).zip(&self.sets) {
                self.met.add(hash(set.var, set.cuts(&self.cuts)), k);
            }
        }
        if self.sets.len() >= FEW {
            self.met.add(hash(var, cut), at);
        }
        self.sets.push(Set { var, cuts: self.cuts.len() as u32, n: cut.len() as u32 });
        self.cuts.extend_from_slice(cut);
        at
    }

    fn test(&mut self, set: u32, kid: &[u32]) -> u32 {
        let hash = FxBuild::default().hash_one((set, kid));
        let same = |at: u32| {
            let node = self.nodes[at as usize];
            node.set == set && &self.kids[node.at as usize..node.at as usize + kid.len()] == kid
        };
        if let Some(at) = self.tests.find(hash, same) {
            return at;
        }
        let at = self.nodes.len() as u32;
        self.nodes.push(Node { set, at: self.kids.len() as u32 });
        self.kids.extend_from_slice(kid);
        self.tests.add(hash, at);
        at
    }
}

thread_local! {
    #[expect(clippy::vec_box, reason = "every operation takes one and gives it back, a pointer in place of 400 bytes")]
    static SPARE: RefCell<Vec<Box<Scratch>>> = const { RefCell::new(Vec::new()) };
    static SINGLES: RefCell<Vec<Vec<u32>>> = const { RefCell::new(Vec::new()) };
}

const FEW: usize = 8;
const MANY: u32 = 1 << 12;

pub(super) struct Builder<T> {
    leaves: SmallVec<[(T, u32); 4]>,
    scratch: Box<Scratch>,
}

impl<T: Clone + Eq + Hash> Builder<T> {
    pub(super) fn new() -> Self {
        let scratch = SPARE.with(|spare| spare.borrow_mut().pop()).unwrap_or_default();
        Self { leaves: SmallVec::new(), scratch }
    }

    pub(super) fn expect(&mut self, leaves: usize) {
        self.leaves.reserve(leaves);
    }

    /// For an answer likely to have about as many nodes as the larger of what it is made of.
    pub(super) fn beside(a: u32, b: u32) -> Self {
        let mut out = Self::new();
        out.scratch.tests.expect(a.max(b).min(MANY) as usize);
        out
    }

    pub(super) fn leaf(&mut self, value: T) -> u32 {
        let hash = |value: &T| FxBuild::default().hash_one(value);
        let found = match self.leaves.len() > FEW {
            false => self.leaves.iter().find(|(held, _)| *held == value),
            true => self.scratch.leaves.find(hash(&value), |k| self.leaves[k as usize].0 == value).map(|k| &self.leaves[k as usize]),
        };
        if let Some(&(_, at)) = found {
            return at;
        }
        if self.leaves.len() == FEW {
            for (k, (held, _)) in self.leaves.iter().enumerate() {
                self.scratch.leaves.add(hash(held), k as u32);
            }
        }
        if self.leaves.len() >= FEW {
            self.scratch.leaves.add(hash(&value), self.leaves.len() as u32);
        }
        let at = self.scratch.nodes.len() as u32;
        self.scratch.nodes.push(Node { set: Node::LEAF, at: self.leaves.len() as u32 });
        self.leaves.push((value, at));
        at
    }

    pub(super) fn test(&mut self, var: Var, cuts: &[i64], kids: &[u32]) -> u32 {
        if kids.len() > 1 && kids.windows(2).all(|two| two[0] != two[1]) {
            let set = self.scratch.set(var, cuts);
            return self.scratch.test(set, kids);
        }
        let (mut cut, mut kid) = (std::mem::take(&mut self.scratch.cut), std::mem::take(&mut self.scratch.kid));
        cut.clear();
        kid.clear();
        kid.push(kids[0]);
        for (&at, &next) in cuts.iter().zip(&kids[1..]) {
            if kid.last() != Some(&next) {
                cut.push(at);
                kid.push(next);
            }
        }
        let made = match kid[..] {
            [one] => one,
            _ => {
                let set = self.scratch.set(var, &cut);
                self.scratch.test(set, &kid)
            }
        };
        (self.scratch.cut, self.scratch.kid) = (cut, kid);
        made
    }

    pub(super) fn finish(mut self, root: u32) -> Diagram<T> {
        let mut held = self.scratch;
        let s = &mut *held;
        let top = s.nodes[root as usize];
        if top.set == Node::LEAF {
            given(held);
            return lone(self.leaves.swap_remove(top.at as usize).0);
        }
        let mut values: SmallVec<[Option<T>; 4]> = std::mem::take(&mut self.leaves).into_iter().map(|(leaf, _)| Some(leaf)).collect();
        s.renumbered.resize(s.nodes.len(), u32::MAX);
        s.reset.resize(s.sets.len(), u32::MAX);
        let mut leaves: SmallVec<[T; 2]> = SmallVec::with_capacity(values.len());
        s.stack.push((root, false));
        while let Some((at, expanded)) = s.stack.pop() {
            if s.renumbered[at as usize] != u32::MAX {
                continue;
            }
            let node = s.nodes[at as usize];
            if node.set == Node::LEAF {
                s.renumbered[at as usize] = s.out.len() as u32;
                s.out.push(Node { set: Node::LEAF, at: leaves.len() as u32 });
                leaves.extend(values[node.at as usize].take());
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
        let made = Repr { nodes: s.out.as_slice().into(), kids: s.out_kids.as_slice().into(), sets: s.out_sets.as_slice().into(), cuts: s.out_cuts.as_slice().into(), leaves: Leaves::of(leaves) };
        given(held);
        sealed(made)
    }

    // Work that goes down from its answer's root, each range in turn, makes every node of the answer as `finish` would
    // number it, and no other.
    pub(super) fn finish_in_order(mut self, root: u32) -> Diagram<T> {
        let s = &self.scratch;
        if cfg!(debug_assertions) {
            let (nodes, kids) = (s.nodes.clone(), s.kids.clone());
            let out = self.finish(root);
            let same = |repr: &Repr<T>| repr.nodes[..] == nodes && repr.kids[..] == kids;
            assert!(!matches!(&out.body, Body::Graph(repr) if !same(repr)), "a node made out of order or for nothing");
            return out;
        }
        if s.nodes[root as usize].set == Node::LEAF {
            return self.finish(root);
        }
        let leaves = Leaves::of(std::mem::take(&mut self.leaves).into_iter().map(|(leaf, _)| leaf));
        let s = self.scratch;
        let made = Repr { nodes: s.nodes.as_slice().into(), kids: s.kids.as_slice().into(), sets: s.sets.as_slice().into(), cuts: s.cuts.as_slice().into(), leaves };
        given(s);
        sealed(made)
    }

    pub(super) fn copied(&mut self, from: &Src<'_, T>, at: u32, (done, steps): (&mut Copied, &mut Steps)) -> u32 {
        if let Some(had) = done.made.get(at) {
            return had;
        }
        let made = match from.node(at) {
            View::Leaf(x) => self.leaf(x.clone()),
            View::Test { var, cuts, kids } => {
                steps.down(kids.len());
                let kids: SmallVec<[u32; 8]> = kids.iter().map(|&k| self.copied(from, k, (done, steps))).collect();
                steps.up();
                // What is copied is reduced, so no two of its parts become one here.
                let set = done.sets.get(from.set(at)).unwrap_or_else(|| {
                    let set = self.scratch.set(var, cuts);
                    done.sets.insert(from.set(at), set);
                    set
                });
                self.scratch.test(set, &kids)
            }
        };
        done.made.insert(at, made);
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

/// What each node and each set of one diagram became in another.
pub(super) struct Copied {
    made: Singles,
    sets: Singles,
}

impl Copied {
    pub(super) fn none() -> Self {
        Self { made: Singles::taken(), sets: Singles::taken() }
    }
}

pub(super) struct Singles(Vec<u32>);

impl Singles {
    pub(super) fn taken() -> Self {
        Self(SINGLES.with(|spare| spare.borrow_mut().pop()).unwrap_or_default())
    }

    pub(super) fn get(&self, at: u32) -> Option<u32> {
        self.0.get(at as usize).copied().filter(|&made| made != u32::MAX)
    }

    pub(super) fn insert(&mut self, at: u32, made: u32) {
        if self.0.len() <= at as usize {
            self.0.resize(at as usize + 1, u32::MAX);
        }
        self.0[at as usize] = made;
    }
}

impl Drop for Singles {
    fn drop(&mut self) {
        let mut held = std::mem::take(&mut self.0);
        held.clear();
        SINGLES.with(|spare| {
            let mut spare = spare.borrow_mut();
            if spare.len() < 8 {
                spare.push(held);
            }
        });
    }
}

fn given(mut s: Box<Scratch>) {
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
    s.met.empty();
    s.tests.empty();
    s.leaves.empty();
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
