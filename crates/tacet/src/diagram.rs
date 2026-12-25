// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A condition, or any function of named whole numbers, as one reduced ordered interval decision diagram:
//! each test splits the integers into ranges, so a meaning has exactly one diagram.

mod build;
mod cases;
mod cover;
mod exists;
mod meets;
#[cfg(test)]
mod meets_tests;
mod ops;
mod together;
mod union;
mod values;
#[cfg(feature = "serde")]
mod written;

use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hash, Hasher};
use std::sync::{Arc, LazyLock, Mutex};

use fx_hash::{FxBuild, FxMap, FxSet};

pub use cover::Cube;
pub use together::Together;
pub use union::{Union, Unions};
pub use values::Values;

use crate::limit::Steps;
use crate::Compare;
use build::Builder;
use smallvec::SmallVec;

/// A function of named whole numbers, reduced and ordered by case-folded name: two are equal exactly when they give the
/// same leaf for every integer each variable can hold.
///
/// Each name tested is kept once for as long as the process lives, so names are a program's, never made without end.
#[derive(Debug, Clone)]
pub struct Diagram<T> {
    body: Body<T>,
    digest: u64,
}

#[derive(Debug, Clone)]
enum Body<T> {
    Leaf(T),
    Graph(Arc<Repr<T>>),
}

enum Src<'a, T> {
    Leaf(&'a T),
    Graph(&'a Repr<T>),
}

impl<T> Clone for Src<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Src<'_, T> {}

impl<'a, T> Src<'a, T> {
    fn node(self, at: u32) -> View<'a, T> {
        match self {
            Src::Leaf(leaf) => View::Leaf(leaf),
            Src::Graph(repr) => repr.node(at),
        }
    }

    fn var(self, at: u32) -> Option<Var> {
        match self {
            Src::Leaf(_) => None,
            Src::Graph(repr) => repr.var(at),
        }
    }

    fn len(self) -> u32 {
        match self {
            Src::Leaf(_) => 1,
            Src::Graph(repr) => repr.nodes.len() as u32,
        }
    }
}

// Every kid stands before its parent and the root last, as `Builder::finish` numbers them: `ops::map` builds in
// one pass over the nodes on it.
#[derive(Debug, PartialEq, Eq, Hash)]
struct Repr<T> {
    nodes: Box<[Node]>,
    kids: Box<[u32]>,
    sets: Box<[Set]>,
    cuts: Box<[i64]>,
    leaves: Box<[T]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Node {
    set: u32,
    at: u32,
}

impl Node {
    const LEAF: u32 = u32::MAX;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Set {
    var: Var,
    cuts: u32,
    n: u32,
}

impl Set {
    fn cuts(self, all: &[i64]) -> &[i64] {
        &all[self.cuts as usize..(self.cuts + self.n) as usize]
    }
}

enum View<'a, T> {
    Leaf(&'a T),
    Test { var: Var, cuts: &'a [i64], kids: &'a [u32] },
}

impl<T> Repr<T> {
    fn node(&self, at: u32) -> View<'_, T> {
        let node = self.nodes[at as usize];
        if node.set == Node::LEAF {
            return View::Leaf(&self.leaves[node.at as usize]);
        }
        let set = self.sets[node.set as usize];
        View::Test { var: set.var, cuts: set.cuts(&self.cuts), kids: &self.kids[node.at as usize..(node.at + set.n + 1) as usize] }
    }

    fn var(&self, at: u32) -> Option<Var> {
        self.sets.get(self.nodes[at as usize].set as usize).map(|set| set.var)
    }
}

#[derive(Debug, Clone, Copy)]
struct Var(&'static str);

impl PartialEq for Var {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl Eq for Var {}

impl Hash for Var {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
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

impl<T: PartialEq> PartialEq for Diagram<T> {
    fn eq(&self, other: &Self) -> bool {
        match (&self.body, &other.body) {
            (Body::Leaf(a), Body::Leaf(b)) => a == b,
            (Body::Graph(a), Body::Graph(b)) => Arc::ptr_eq(a, b) || (self.digest == other.digest && a == b),
            _ => false,
        }
    }
}

impl<T: Eq> Eq for Diagram<T> {}

impl<T> Hash for Diagram<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.digest);
    }
}

/// One variable a path tests, and the range `[from, to)` it takes of it.
pub type Step<'a> = (&'a str, i64, i64);

static NAMES: LazyLock<Mutex<FxSet<&'static str>>> = LazyLock::new(Default::default);

pub(crate) fn read(state: &BTreeMap<String, i32>, name: &str) -> i32 {
    let found = |name: &str| state.get(name).or_else(|| state.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v)).copied();
    match name.bytes().any(|b| b.is_ascii_uppercase()) {
        true => found(&name.to_ascii_lowercase()),
        false => found(name),
    }
    .unwrap_or(0)
}

fn folded(name: &str) -> Var {
    let lower: std::borrow::Cow<'_, str> = match name.bytes().any(|b| b.is_ascii_uppercase()) {
        true => name.to_ascii_lowercase().into(),
        false => name.into(),
    };
    let mut names = NAMES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(&held) = names.get(lower.as_ref()) {
        return Var(held);
    }
    let held: &'static str = Box::leak(lower.into_owned().into_boxed_str());
    names.insert(held);
    Var(held)
}

fn sealed<T: Hash>(repr: Repr<T>) -> Diagram<T> {
    let digest = FxBuild::default().hash_one(&repr);
    Diagram { body: Body::Graph(Arc::new(repr)), digest }
}

fn lone<T: Hash>(leaf: T) -> Diagram<T> {
    let digest = FxBuild::default().hash_one(&leaf);
    Diagram { body: Body::Leaf(leaf), digest }
}

impl<T> Diagram<T> {
    /// The [`Self::size`] past which a caller gives a value up, each with its own safe answer: well over any
    /// a real use has needed, and one grown back to it costs under a second.
    pub const BUDGET: usize = 1 << 14;

    fn src(&self) -> Src<'_, T> {
        match &self.body {
            Body::Leaf(leaf) => Src::Leaf(leaf),
            Body::Graph(repr) => Src::Graph(repr),
        }
    }

    fn sets(&self) -> &[Set] {
        match &self.body {
            Body::Leaf(_) => &[],
            Body::Graph(repr) => &repr.sets,
        }
    }

    fn cuts(&self, set: Set) -> &[i64] {
        match &self.body {
            Body::Leaf(_) => &[],
            Body::Graph(repr) => set.cuts(&repr.cuts),
        }
    }

    fn root(&self) -> u32 {
        self.src().len() - 1
    }

    /// What this gives with each variable at what `value` returns for its case-folded name.
    pub fn at(&self, value: impl Fn(&str) -> i32) -> &T {
        let mut at = self.root();
        loop {
            match self.src().node(at) {
                View::Leaf(leaf) => return leaf,
                View::Test { var, cuts, kids } => {
                    let held = i64::from(value(var.0));
                    at = kids[cuts.partition_point(|&c| c <= held)];
                }
            }
        }
    }

    /// [`Self::at`] a state keyed by names in any case. A variable it lacks reads as `0`.
    pub fn at_state(&self, state: &BTreeMap<String, i32>) -> &T {
        self.at(|name| read(state, name))
    }

    /// The case-folded variables this tests, in order.
    pub fn support(&self) -> Vec<&str> {
        let mut out: Vec<&str> = self.sets().iter().map(|set| set.var.0).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Whether this tests a variable `wanted` holds of, by its case-folded name.
    pub fn tests(&self, wanted: impl Fn(&str) -> bool) -> bool {
        self.sets().iter().any(|set| wanted(set.var.0))
    }

    /// Its tests: what the node budget counts.
    pub fn size(&self) -> usize {
        match &self.body {
            Body::Leaf(_) => 0,
            Body::Graph(repr) => repr.nodes.len() - repr.leaves.len(),
        }
    }

    /// The leaf this gives at every state, where it gives one.
    pub fn constant(&self) -> Option<&T> {
        match self.src().node(self.root()) {
            View::Leaf(leaf) => Some(leaf),
            View::Test { .. } => None,
        }
    }

    /// Every path to a leaf: the range `[from, to)` it takes of each variable it tests, in order, and the leaf. No two
    /// paths share a state and between them they hold every one; `i64::MIN` and `i64::MAX` stand for no bound.
    pub fn paths(&self) -> Vec<(Vec<Step<'_>>, &T)> {
        let mut out = Vec::new();
        self.walk(|taken, leaf| {
            out.push((taken, leaf));
            false
        });
        out
    }

    /// Every leaf it gives somewhere, each once, with where it gives it: `self.map(|x| x == leaf)`, in the order
    /// of [`Diagram::leaves`].
    pub fn regions(&self) -> Vec<(&T, Diagram<bool>)> {
        ops::regions(self)
    }

    /// This with each variable named as `rename` names it, a new name in small letters; `None` where the new names stand
    /// in another order or have a capital, which takes working it out again.
    pub fn renamed(&self, rename: &impl Fn(&str) -> String) -> Option<Self>
    where
        T: Clone + Eq + Hash,
    {
        ops::renamed(self, rename)
    }

    /// Every leaf it gives somewhere, each once.
    pub fn leaves(&self) -> impl Iterator<Item = &T> {
        match &self.body {
            Body::Leaf(leaf) => std::slice::from_ref(leaf).iter(),
            Body::Graph(repr) => repr.leaves.iter(),
        }
    }

    /// Each way to a leaf `wanted` holds for, as the values it takes of each variable it tests, in order: the ranges
    /// of a test that lead to one child are one set. No two share a state, and between them they hold every state
    /// whose leaf is wanted.
    pub fn cubes(&self, wanted: impl Fn(&T) -> bool) -> Vec<Vec<(&str, Values)>> {
        let (mut out, mut steps) = (Vec::new(), Steps::begin());
        let mut stack: Vec<(u32, Vec<(&str, Values)>)> = vec![(self.root(), Vec::new())];
        while let Some((at, taken)) = stack.pop() {
            steps.took(1 + taken.len());
            match self.src().node(at) {
                View::Leaf(leaf) => {
                    if wanted(leaf) {
                        out.push(taken);
                    }
                }
                View::Test { var, cuts, kids } => {
                    let mut distinct: Vec<u32> = Vec::new();
                    for &kid in kids.iter() {
                        if !distinct.contains(&kid) {
                            distinct.push(kid);
                        }
                    }
                    for &kid in distinct.iter().rev() {
                        let set = Values::from_parts(cuts.to_vec(), kids.iter().map(|k| *k == kid).collect());
                        let mut next = taken.clone();
                        next.push((var.0, set));
                        stack.push((kid, next));
                    }
                }
            }
        }
        out
    }

    /// The first of [`Self::paths`] whose leaf is `wanted`, found without listing the rest.
    pub fn path_to(&self, wanted: impl Fn(&T) -> bool) -> Option<Vec<Step<'_>>> {
        let mut found = None;
        self.walk(|taken, leaf| {
            let stop = wanted(leaf);
            if stop {
                found = Some(taken);
            }
            stop
        });
        found
    }

    fn walk<'a>(&'a self, mut visit: impl FnMut(Vec<Step<'a>>, &'a T) -> bool) {
        let mut stack: Vec<(u32, Vec<Step<'_>>)> = vec![(self.root(), Vec::new())];
        let mut steps = Steps::begin();
        while let Some((at, taken)) = stack.pop() {
            steps.took(1 + taken.len());
            match self.src().node(at) {
                View::Leaf(leaf) => {
                    if visit(taken, leaf) {
                        return;
                    }
                }
                View::Test { var, cuts, kids } => {
                    for (k, &kid) in kids.iter().enumerate().rev() {
                        let from = if k == 0 { i64::MIN } else { cuts[k - 1] };
                        let to = cuts.get(k).copied().unwrap_or(i64::MAX);
                        let mut next = taken.clone();
                        next.push((var.0, from, to));
                        stack.push((kid, next));
                    }
                }
            }
        }
    }
}

impl<T: Clone + Eq + Hash> Diagram<T> {
    /// The same leaf at every state.
    pub fn leaf(value: T) -> Self {
        lone(value)
    }

    /// `then` where `var` holds one of `values`, and `otherwise` elsewhere.
    pub fn split(var: &str, values: &Values, then: T, otherwise: T) -> Self {
        let mut out = Builder::new();
        let (yes, no) = (out.leaf(then), out.leaf(otherwise));
        let kids: Vec<u32> = values.inside.iter().map(|&inside| if inside { yes } else { no }).collect();
        let root = out.test(folded(var), &values.cuts, &kids);
        out.finish(root)
    }

    /// This with `var` held at `value`: what it gives wherever `var` is `value`, testing `var` no more.
    pub fn fixed(&self, var: &str, value: i32) -> Self {
        ops::fixed(self, folded(var), i64::from(value))
    }

    /// `f` of every leaf.
    pub fn map<U: Clone + Eq + Hash>(&self, f: impl Fn(&T) -> U) -> Diagram<U> {
        ops::map(self, &f)
    }

    /// `f` of this and `other` at every state.
    pub fn apply<U, V: Clone + Eq + Hash>(&self, other: &Diagram<U>, f: impl Fn(&T, &U) -> V) -> Diagram<V> {
        ops::apply(self, other, &f)
    }

    /// Each leaf replaced by what `f` makes of it: at every state, `f`'s diagram of this one's leaf there, asked there.
    pub fn bind<U: Clone + Eq + Hash>(&self, f: impl Fn(&T) -> Diagram<U>) -> Diagram<U> {
        let leaves: Vec<&T> = self.leaves().collect();
        let images: Vec<Diagram<U>> = leaves.iter().map(|leaf| f(leaf)).collect();
        if images.iter().all(|image| image.constant().is_some()) {
            let at: FxMap<*const T, usize> = leaves.iter().enumerate().map(|(k, leaf)| (std::ptr::from_ref(*leaf), k)).collect();
            return self.map(|x| images[at[&std::ptr::from_ref(x)]].constant().cloned().expect("a constant"));
        }
        if let [one, rest @ ..] = &images[..] {
            let Some(other) = rest.iter().find(|image| *image != one) else { return one.clone() };
            if leaves.len() <= 8 && rest.iter().all(|image| image == one || image == other) {
                let first: SmallVec<[*const T; 8]> = leaves.iter().zip(&images).filter(|(_, image)| *image == one).map(|(leaf, _)| std::ptr::from_ref(*leaf)).collect();
                return ops::ite(self, &|leaf| first.contains(&std::ptr::from_ref(leaf)), one, other);
            }
        }
        let Some((last, rest)) = images.split_last() else { unreachable!("a diagram has a leaf") };
        let (mut out, mut steps) = (last.clone(), Steps::begin());
        for ((_, region), image) in self.regions().iter().zip(rest).rev() {
            out = region.select(image, &out);
            steps.took(out.size());
        }
        out
    }
}

static ALWAYS: LazyLock<Diagram<bool>> = LazyLock::new(|| Diagram::leaf(true));
static NEVER: LazyLock<Diagram<bool>> = LazyLock::new(|| Diagram::leaf(false));

impl Diagram<bool> {
    /// Holds at every state.
    pub fn always() -> Self {
        ALWAYS.clone()
    }

    /// Holds at no state.
    pub fn never() -> Self {
        NEVER.clone()
    }

    /// Where `var` holds one of `values`.
    pub fn within(var: &str, values: &Values) -> Self {
        Self::split(var, values, true, false)
    }

    /// Where `var` compares to `value` as `compare` says.
    pub fn compare(var: &str, compare: Compare, value: i32) -> Self {
        Self::within(var, &Values::compare(compare, value))
    }

    /// Where both hold.
    pub fn and(&self, other: &Self) -> Self {
        match (self.constant(), other.constant()) {
            (Some(false), _) | (_, Some(true)) => self.clone(),
            (Some(true), _) | (_, Some(false)) => other.clone(),
            _ if self == other => self.clone(),
            _ => self.apply(other, |a, b| *a && *b),
        }
    }

    /// Where either holds.
    pub fn or(&self, other: &Self) -> Self {
        match (self.constant(), other.constant()) {
            (Some(true), _) | (_, Some(false)) => self.clone(),
            (Some(false), _) | (_, Some(true)) => other.clone(),
            _ if self == other => self.clone(),
            _ => self.apply(other, |a, b| *a || *b),
        }
    }

    /// `then` where this holds and `otherwise` where it does not.
    pub fn select<T: Clone + Eq + Hash>(&self, then: &Diagram<T>, otherwise: &Diagram<T>) -> Diagram<T> {
        match self.constant() {
            Some(true) => return then.clone(),
            Some(false) => return otherwise.clone(),
            None if then == otherwise => return then.clone(),
            None => {}
        }
        ops::ite(self, &|held| *held, then, otherwise)
    }

    /// Where this does not hold: the same tests with the two leaves swapped, which is already reduced.
    pub fn not(&self) -> Self {
        let Body::Graph(repr) = &self.body else { return lone(self.constant() != Some(&true)) };
        let leaves = repr.leaves.iter().map(|held| !held).collect();
        sealed(Repr { nodes: repr.nodes.clone(), kids: repr.kids.clone(), sets: repr.sets.clone(), cuts: repr.cuts.clone(), leaves })
    }

    /// Whether this holds at every state.
    pub fn is_always(&self) -> bool {
        self.constant() == Some(&true)
    }

    /// Whether this holds at no state.
    pub fn is_never(&self) -> bool {
        self.constant() == Some(&false)
    }

    /// A prime, irredundant cover of where this holds, the states `care` does not hold at free: every state both hold
    /// at lies in a cube, no cube holds a state `care` holds at and this does not, and no cube can be widened or
    /// dropped. Cubes come in the diagram's variable order, and one meaning has one cover.
    pub fn cover(&self, care: &Diagram<bool>) -> Vec<Cube> {
        cover::cover(self, care)
    }

    /// Whether at most `most` cubes [cover](Self::cover) this, its cover left unfinished past them.
    pub fn covered_within(&self, most: usize) -> bool {
        cover::within(self, most)
    }

    /// Whether at most `most` of [`Self::cubes`] lead to where this holds, counted without listing them.
    pub fn cubes_within(&self, most: usize) -> bool {
        let src = self.src();
        let mut ways: Vec<usize> = Vec::with_capacity(src.len() as usize);
        for at in 0..src.len() {
            ways.push(match src.node(at) {
                View::Leaf(&held) => usize::from(held),
                View::Test { kids, .. } => {
                    let mut kids: SmallVec<[u32; 8]> = kids.into();
                    kids.sort_unstable();
                    kids.dedup();
                    kids.iter().fold(0, |all: usize, &kid| all.saturating_add(ways[kid as usize]))
                }
            });
        }
        ways.last().is_some_and(|&all| all <= most)
    }

    /// Where any of `cubes` holds: a cover read back.
    pub fn any_of(cubes: &[Cube]) -> Self {
        cubes.iter().fold(Self::never(), |any, cube| any.or(&cover::held(cube)))
    }
}

pub(crate) fn of_clauses(clauses: &[Vec<crate::Term>]) -> Diagram<bool> {
    clauses.iter().map(|terms| clause(terms)).reduce(|any, one| any.or(&one)).unwrap_or_else(Diagram::never)
}

pub(crate) fn can_hold(terms: &[crate::Term]) -> bool {
    let mut held: Vec<(Var, Values)> = Vec::with_capacity(terms.len());
    for t in terms {
        let (var, set) = (folded(&t.variable), Values::compare(t.compare, t.value));
        match held.iter_mut().find(|(v, _)| *v == var) {
            Some((_, had)) => *had = had.intersect(&set),
            None => held.push((var, set)),
        }
    }
    held.iter().all(|(_, set)| !set.is_empty())
}

fn clause(terms: &[crate::Term]) -> Diagram<bool> {
    let mut held: BTreeMap<Var, Values> = BTreeMap::new();
    for t in terms {
        let (var, set) = (folded(&t.variable), Values::compare(t.compare, t.value));
        match held.get_mut(&var) {
            Some(had) => *had = had.intersect(&set),
            None => _ = held.insert(var, set),
        }
    }
    let mut out = Builder::new();
    let no = out.leaf(false);
    let mut below = out.leaf(true);
    for (var, values) in held.iter().rev() {
        let kids: Vec<u32> = values.inside.iter().map(|&inside| if inside { below } else { no }).collect();
        below = out.test(*var, &values.cuts, &kids);
    }
    out.finish(below)
}

#[cfg(test)]
mod tests;
