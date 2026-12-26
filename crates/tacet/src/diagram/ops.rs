// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

use std::cell::RefCell;
use std::hash::Hash;

use fx_hash::{FxMap, FxSet};
use smallvec::SmallVec;

use crate::limit::Steps;

use super::build::{emptied, zip, Builder, Copied, Singles};
use super::leaves::Leaves;
use super::{folded, sealed, unchanged, Body, Diagram, Repr, Src, Var, View};

type Spare<K> = RefCell<Vec<FxMap<K, u32>>>;
type Pool<K> = std::thread::LocalKey<Spare<K>>;

thread_local! {
    static PAIRS: Spare<(u32, u32)> = const { RefCell::new(Vec::new()) };
    static TRIPLES: Spare<(u32, u32, u32)> = const { RefCell::new(Vec::new()) };
}

fn taken<K>(pool: &'static Pool<K>) -> FxMap<K, u32> {
    pool.with(|spare| spare.borrow_mut().pop()).unwrap_or_default()
}

fn given<K: Eq + Hash>(pool: &'static Pool<K>, mut map: FxMap<K, u32>) {
    emptied(&mut map);
    pool.with(|spare| {
        let mut spare = spare.borrow_mut();
        if spare.len() < 8 {
            spare.push(map);
        }
    });
}

// Most questions meet a few pairs, which are looked through faster than a map is taken and cleared.
#[derive(Default)]
pub(super) struct Seen {
    few: SmallVec<[(u32, u32); 8]>,
    many: Option<FxMap<(u32, u32), u32>>,
}

impl Seen {
    pub(super) fn holds(&self, i: u32, j: u32) -> bool {
        match &self.many {
            Some(many) => many.contains_key(&(i, j)),
            None => self.few.contains(&(i, j)),
        }
    }

    pub(super) fn add(&mut self, i: u32, j: u32) {
        if let Some(many) = &mut self.many {
            many.insert((i, j), 0);
        } else if self.few.len() < self.few.inline_size() {
            self.few.push((i, j));
        } else {
            let mut many = taken(&PAIRS);
            many.extend(self.few.drain(..).chain([(i, j)]).map(|pair| (pair, 0)));
            self.many = Some(many);
        }
    }
}

impl Drop for Seen {
    fn drop(&mut self) {
        if let Some(many) = self.many.take() {
            given(&PAIRS, many);
        }
    }
}

pub(super) fn first(a: Option<Var>, b: Option<Var>) -> Option<Var> {
    match (a, b) {
        (Some(x), Some(y)) => Some(if x <= y { x } else { y }),
        (x, None) => x,
        (None, y) => y,
    }
}

pub(super) enum Side {
    First,
    Second,
}

type Sole<'a> = (Side, Var, &'a [i64], &'a [u32]);

/// The one of two nodes that tests the first of their variables, and its test. `None` where both test it, or neither tests.
pub(super) fn sole<'a, A, B>(x: &View<'a, A>, y: &View<'a, B>) -> Option<Sole<'a>> {
    match (x, y) {
        (View::Test { var: a, .. }, View::Test { var: b, .. }) if a == b => None,
        (View::Test { var, cuts, kids }, y) if y.var().is_none_or(|other| *var < other) => Some((Side::First, *var, cuts, kids)),
        (_, View::Test { var, cuts, kids }) => Some((Side::Second, *var, cuts, kids)),
        _ => None,
    }
}

pub(super) fn map<T, U: Clone + Eq + Hash>(d: &Diagram<T>, f: &impl Fn(&T) -> U) -> Diagram<U> {
    match &d.body {
        Body::Leaf(leaf) => Diagram::leaf(f(leaf)),
        Body::Graph(repr) => relabelled(d, |at| f(&repr.leaves[at])),
    }
}

/// Each leaf replaced by what `label` gives for its place in [`Diagram::leaves`].
pub(super) fn relabelled<T, U: Clone + Eq + Hash>(d: &Diagram<T>, label: impl Fn(usize) -> U) -> Diagram<U> {
    let Body::Graph(repr) = &d.body else { return Diagram::leaf(label(0)) };
    let labels: Vec<U> = (0..repr.leaves.len()).map(label).collect();
    if labels.iter().all(|one| *one == labels[0]) {
        return Diagram::leaf(labels[0].clone());
    }
    if distinct(&labels) {
        return sealed(Repr { nodes: repr.nodes.clone(), kids: repr.kids.clone(), sets: repr.sets.clone(), cuts: repr.cuts.clone(), leaves: Leaves::of(labels) });
    }
    let (src, mut labels) = (d.src(), labels.into_iter());
    let mut out = Builder::new();
    let mut made: Vec<u32> = Vec::with_capacity(src.len() as usize);
    for at in 0..src.len() {
        let kid = match src.node(at) {
            View::Leaf(_) => out.leaf(labels.next().expect("nodes hold their leaves in order")),
            View::Test { var, cuts, kids } => {
                let kids: SmallVec<[u32; 8]> = kids.iter().map(|&k| made[k as usize]).collect();
                out.test(var, cuts, &kids)
            }
        };
        made.push(kid);
    }
    out.finish_in_order(made[d.root() as usize])
}

fn distinct<T: Eq + Hash>(all: &[T]) -> bool {
    match all.len() > 8 {
        false => all.iter().enumerate().all(|(at, one)| !all[..at].contains(one)),
        true => {
            let mut met = FxSet::default();
            all.iter().all(|one| met.insert(one))
        }
    }
}

pub(super) fn renamed<T: Clone + Eq + Hash>(d: &Diagram<T>, rename: &impl Fn(&str) -> String) -> Option<Diagram<T>> {
    let mut names: Vec<Var> = d.sets().iter().map(|set| set.var).collect();
    names.sort_unstable();
    names.dedup();
    let new: Vec<String> = names.iter().map(|var| rename(var.0)).collect();
    if !new.is_sorted_by(|a, b| a < b) || new.iter().any(|name| name.bytes().any(|b| b.is_ascii_uppercase())) {
        return None;
    }
    let new: Vec<Var> = new.iter().map(|name| folded(name)).collect();
    let src = d.src();
    let mut out = Builder::new();
    let mut made: Vec<u32> = Vec::with_capacity(src.len() as usize);
    for at in 0..src.len() {
        let kid = match src.node(at) {
            View::Leaf(leaf) => out.leaf(leaf.clone()),
            View::Test { var, cuts, kids } => {
                let kids: SmallVec<[u32; 8]> = kids.iter().map(|&k| made[k as usize]).collect();
                out.test(new[names.binary_search(&var).expect("a variable it tests")], cuts, &kids)
            }
        };
        made.push(kid);
    }
    Some(out.finish_in_order(made[d.root() as usize]))
}

pub(super) fn regions<T>(d: &Diagram<T>) -> Vec<(&T, Diagram<bool>)> {
    let src = d.src();
    if let Src::Leaf(leaf) = src {
        return vec![(leaf, Diagram::always())];
    }
    let mut reach: Vec<SmallVec<[u32; 4]>> = Vec::with_capacity(src.len() as usize);
    let (mut leaves, mut under): (Vec<&T>, Vec<Vec<u32>>) = (Vec::new(), Vec::new());
    for at in 0..src.len() {
        let met: SmallVec<[u32; 4]> = match src.node(at) {
            View::Leaf(leaf) => {
                leaves.push(leaf);
                under.push(Vec::new());
                [leaves.len() as u32 - 1].into_iter().collect()
            }
            View::Test { kids, .. } => {
                let mut met: SmallVec<[u32; 4]> = kids.iter().flat_map(|&k| reach[k as usize].iter().copied()).collect();
                met.sort_unstable();
                met.dedup();
                met
            }
        };
        met.iter().for_each(|&id| under[id as usize].push(at));
        reach.push(met);
    }
    // Copying a node for a leaf above it costs a small part of what joining two does.
    Steps::begin().took(under.iter().map(Vec::len).sum::<usize>() / 16);
    let mut made = vec![0u32; src.len() as usize];
    let root = d.root() as usize;
    let mut out = Vec::with_capacity(leaves.len());
    for ((id, nodes), leaf) in (0u32..).zip(&under).zip(leaves) {
        let mut built = Builder::new();
        let never = built.leaf(false);
        for &at in nodes {
            made[at as usize] = match src.node(at) {
                View::Leaf(_) => built.leaf(true),
                View::Test { var, cuts, kids } => {
                    let kids: SmallVec<[u32; 8]> = kids.iter().map(|&k| if reach[k as usize].binary_search(&id).is_ok() { made[k as usize] } else { never }).collect();
                    built.test(var, cuts, &kids)
                }
            };
        }
        out.push((leaf, built.finish(if reach[root].binary_search(&id).is_ok() { made[root] } else { never })));
    }
    out
}

pub(super) fn apply<A, B, C>(a: &Diagram<A>, b: &Diagram<B>, f: &impl Fn(&A, &B) -> C) -> Diagram<C>
where
    C: Clone + Eq + Hash,
{
    struct Apply<'a, A, B, C, F> {
        a: Src<'a, A>,
        b: Src<'a, B>,
        f: &'a F,
        out: Builder<C>,
        done: FxMap<(u32, u32), u32>,
        steps: Steps,
    }
    impl<A, B, C: Clone + Eq + Hash, F: Fn(&A, &B) -> C> Apply<'_, A, B, C, F> {
        fn go(&mut self, i: u32, j: u32) -> u32 {
            if let Some(&at) = self.done.get(&(i, j)) {
                return at;
            }
            let (x, y) = (self.a.node(i), self.b.node(j));
            let at = match (&x, &y) {
                (View::Leaf(x), View::Leaf(y)) => {
                    let value = (self.f)(x, y);
                    self.out.leaf(value)
                }
                _ => {
                    let Some(on) = first(x.var(), y.var()) else { unreachable!() };
                    let own = ([i], [j]);
                    let ((ca, ka), (cb, kb)) = (x.parted(on, &own.0), y.parted(on, &own.1));
                    let (cuts, pairs) = zip(ca, cb);
                    self.steps.down(pairs.len());
                    let kids: SmallVec<[u32; 8]> = pairs.iter().map(|&(x, y)| self.go(ka[x], kb[y])).collect();
                    self.steps.up();
                    self.out.test(on, &cuts, &kids)
                }
            };
            self.done.insert((i, j), at);
            at
        }
    }
    match (a.constant(), b.constant()) {
        (Some(x), _) => return map(b, &|y| f(x, y)),
        (_, Some(y)) => return map(a, &|x| f(x, y)),
        _ => {}
    }
    let mut run = Apply { a: a.src(), b: b.src(), f, out: Builder::beside(a.src().len(), b.src().len()), done: taken(&PAIRS), steps: Steps::begin() };
    let root = run.go(a.root(), b.root());
    given(&PAIRS, run.done);
    run.out.finish_in_order(root)
}

pub(super) fn joined(a: &Diagram<bool>, b: &Diagram<bool>, ends: bool) -> Diagram<bool> {
    struct Join<'a> {
        a: Src<'a, bool>,
        b: Src<'a, bool>,
        ends: bool,
        out: Builder<bool>,
        done: FxMap<(u32, u32), u32>,
        copied: [Copied; 2],
        steps: Steps,
    }
    impl Join<'_> {
        fn test(&mut self, on: Var, cuts: &[i64], pairs: impl ExactSizeIterator<Item = (u32, u32)>) -> u32 {
            self.steps.down(pairs.len());
            let kids: SmallVec<[u32; 8]> = pairs.map(|(i, j)| self.go(i, j)).collect();
            self.steps.up();
            self.out.test(on, cuts, &kids)
        }

        fn go(&mut self, i: u32, j: u32) -> u32 {
            let (x, y) = (self.a.node(i), self.b.node(j));
            match (&x, &y) {
                (View::Leaf(&x), _) if x == self.ends => return self.out.leaf(x),
                (_, View::Leaf(&y)) if y == self.ends => return self.out.leaf(y),
                (View::Leaf(_), _) => return self.out.copied(&self.b, j, (&mut self.copied[1], &mut self.steps)),
                (_, View::Leaf(_)) => return self.out.copied(&self.a, i, (&mut self.copied[0], &mut self.steps)),
                _ => {}
            }
            if let Some(&at) = self.done.get(&(i, j)) {
                return at;
            }
            let at = match sole(&x, &y) {
                Some((Side::First, on, cuts, kids)) => self.test(on, cuts, kids.iter().map(|&k| (k, j))),
                Some((Side::Second, on, cuts, kids)) => self.test(on, cuts, kids.iter().map(|&k| (i, k))),
                None => {
                    let (View::Test { var, cuts: ca, kids: ka }, View::Test { cuts: cb, kids: kb, .. }) = (&x, &y) else { unreachable!() };
                    let (cuts, pairs) = zip(ca, cb);
                    self.test(*var, &cuts, pairs.iter().map(|&(x, y)| (ka[x], kb[y])))
                }
            };
            self.done.insert((i, j), at);
            at
        }
    }
    if let Some(same) = unchanged::joined(a, b, ends) {
        return same.clone();
    }
    let mut run = Join { a: a.src(), b: b.src(), ends, out: Builder::beside(a.src().len(), b.src().len()), done: taken(&PAIRS), copied: [Copied::none(), Copied::none()], steps: Steps::begin() };
    let root = run.go(a.root(), b.root());
    given(&PAIRS, run.done);
    run.out.finish_in_order(root)
}

pub(super) fn ite<C, T: Clone + Eq + Hash>(c: &Diagram<C>, side: &impl Fn(&C) -> bool, a: &Diagram<T>, b: &Diagram<T>) -> Diagram<T> {
    struct Ite<'a, C, T, F> {
        c: Src<'a, C>,
        side: &'a F,
        a: Src<'a, T>,
        b: Src<'a, T>,
        out: Builder<T>,
        done: FxMap<(u32, u32, u32), u32>,
        copied: [Copied; 2],
        steps: Steps,
    }
    impl<C, T: Clone + Eq + Hash, F: Fn(&C) -> bool> Ite<'_, C, T, F> {
        fn go(&mut self, i: u32, j: u32, k: u32) -> u32 {
            let x = self.c.node(i);
            if let View::Leaf(x) = x {
                return match (self.side)(x) {
                    true => self.out.copied(&self.a, j, (&mut self.copied[0], &mut self.steps)),
                    false => self.out.copied(&self.b, k, (&mut self.copied[1], &mut self.steps)),
                };
            }
            let (y, z) = (self.a.node(j), self.b.node(k));
            if let (View::Leaf(x), View::Leaf(y)) = (&y, &z) {
                if x == y {
                    return self.out.leaf(T::clone(x));
                }
            }
            if let Some(&at) = self.done.get(&(i, j, k)) {
                return at;
            }
            let Some(on) = first(first(x.var(), y.var()), z.var()) else { unreachable!() };
            let own = ([i], [j], [k]);
            let ((cc, kc), (ca, ka), (cb, kb)) = (x.parted(on, &own.0), y.parted(on, &own.1), z.parted(on, &own.2));
            let (cuts, triples) = zip3(cc, ca, cb);
            self.steps.down(triples.len());
            let kids: SmallVec<[u32; 8]> = triples.iter().map(|&(x, y, z)| self.go(kc[x as usize], ka[y as usize], kb[z as usize])).collect();
            self.steps.up();
            let at = self.out.test(on, &cuts, &kids);
            self.done.insert((i, j, k), at);
            at
        }
    }
    if let Some(same) = unchanged::chosen(c, side, a, b) {
        return same.clone();
    }
    let mut out = Builder::beside(c.src().len(), a.src().len().max(b.src().len()));
    out.expect((a.leaves().size_hint().0 + b.leaves().size_hint().0).min(256));
    let mut run = Ite { c: c.src(), side, a: a.src(), b: b.src(), out, done: taken(&TRIPLES), copied: [Copied::none(), Copied::none()], steps: Steps::begin() };
    let root = run.go(c.root(), a.root(), b.root());
    given(&TRIPLES, run.done);
    run.out.finish_in_order(root)
}

type Zipped3 = (SmallVec<[i64; 8]>, SmallVec<[(u32, u32, u32); 9]>);

pub(super) fn zip3(a: &[i64], b: &[i64], c: &[i64]) -> Zipped3 {
    let (mut cuts, mut triples) = (SmallVec::new(), SmallVec::new());
    let (mut x, mut y, mut z) = (0, 0, 0);
    loop {
        triples.push((x as u32, y as u32, z as u32));
        let next = a.get(x).into_iter().chain(b.get(y)).chain(c.get(z)).copied().min();
        let Some(next) = next else { break };
        cuts.push(next);
        x += usize::from(a.get(x) == Some(&next));
        y += usize::from(b.get(y) == Some(&next));
        z += usize::from(c.get(z) == Some(&next));
    }
    (cuts, triples)
}

pub(super) fn fixed<T: Clone + Eq + Hash>(d: &Diagram<T>, on: Var, value: i64) -> Diagram<T> {
    struct Fix<'a, T> {
        src: Src<'a, T>,
        on: Var,
        value: i64,
        out: Builder<T>,
        done: Singles,
        steps: Steps,
    }
    impl<T: Clone + Eq + Hash> Fix<'_, T> {
        fn go(&mut self, i: u32) -> u32 {
            if let Some(at) = self.done.get(i) {
                return at;
            }
            let at = match self.src.node(i) {
                View::Leaf(leaf) => self.out.leaf(leaf.clone()),
                View::Test { var, cuts, kids } if var == self.on => self.go(kids[cuts.partition_point(|&c| c <= self.value)]),
                View::Test { var, cuts, kids } => {
                    self.steps.down(kids.len());
                    let kids: SmallVec<[u32; 8]> = kids.iter().map(|&k| self.go(k)).collect();
                    self.steps.up();
                    self.out.test(var, cuts, &kids)
                }
            };
            self.done.insert(i, at);
            at
        }
    }
    if d.src().node(d.root()).var().is_none_or(|first| first > on) {
        return d.clone();
    }
    let mut run = Fix { src: d.src(), on, value, out: Builder::new(), done: Singles::taken(), steps: Steps::begin() };
    let root = run.go(d.root());
    run.out.finish_in_order(root)
}
