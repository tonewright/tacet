// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! A condition, or any function of named whole numbers, as one reduced ordered interval decision diagram:
//! each test splits the integers into ranges, so a meaning has exactly one diagram.

mod build;
mod cases;
mod cover;
mod exists;
mod index;
mod leaves;
mod meets;
mod names;
#[cfg(test)]
mod meets_tests;
mod ops;
mod paths;
mod table;
mod together;
mod unchanged;
mod union;
mod values;
#[cfg(feature = "serde")]
mod written;

use std::collections::BTreeMap;
use std::hash::{BuildHasher, Hash, Hasher};
use std::sync::{Arc, LazyLock};

use fx_hash::{FxBuild, FxMap};

pub use cover::Cube;
pub(crate) use names::{folded, known, State, Var};
pub use paths::Step;
pub use together::Together;
pub use union::{Union, Unions};
pub use values::Values;

use crate::limit::Steps;
use crate::Compare;
use build::Builder;
use leaves::Leaves;
use smallvec::SmallVec;

/// A function of named whole numbers: the value it gives at each state is a *leaf*. A `Diagram<bool>` is the meaning of
/// a condition.
///
/// It is reduced and ordered by lower-case name, so two are equal exactly when they give the same leaf at every state.
/// Comparing two compares a digest first, and cloning one copies a pointer, or its leaf where it has only one.
///
/// ```
/// use tacet::{Compare, Diagram};
///
/// let hat = Diagram::compare("hat", Compare::Eq, 1);
/// let price = hat.select(&Diagram::leaf(30), &Diagram::leaf(0));
/// assert_eq!(*price.at(|_| 1), 30);
/// assert_eq!(price.map(|&p| p > 0), hat);
/// ```
///
/// Each variable name is kept until the process ends, so names should come from a bounded set.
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

// The lists of a diagram as slices, as a `SmallVec` finds where its list is at each read.
enum Src<'a, T> {
    Leaf(&'a T),
    Graph { nodes: &'a [Node], kids: &'a [u32], sets: &'a [Set], cuts: &'a [i64], leaves: &'a [T] },
}

impl<'a, T> Src<'a, T> {
    #[inline]
    fn node(&self, at: u32) -> View<'a, T> {
        let (nodes, kids, sets, cuts, leaves) = match *self {
            Src::Leaf(leaf) => return View::Leaf(leaf),
            Src::Graph { nodes, kids, sets, cuts, leaves } => (nodes, kids, sets, cuts, leaves),
        };
        let node = nodes[at as usize];
        if node.set == Node::LEAF {
            return View::Leaf(&leaves[node.at as usize]);
        }
        let set = sets[node.set as usize];
        View::Test { var: set.var, cuts: set.cuts(cuts), kids: &kids[node.at as usize..(node.at + set.n + 1) as usize] }
    }

    // The number of a test's variable and cuts, the same for each test of `self` that has them.
    fn set(&self, at: u32) -> u32 {
        match self {
            Src::Leaf(_) => Node::LEAF,
            Src::Graph { nodes, .. } => nodes[at as usize].set,
        }
    }

    fn len(&self) -> u32 {
        match self {
            Src::Leaf(_) => 1,
            Src::Graph { nodes, .. } => nodes.len() as u32,
        }
    }
}

// Every kid stands before its parent and the root last, as `Builder::finish` numbers them: `ops::relabelled` builds in
// one pass over the nodes on it.
#[derive(Debug, PartialEq, Eq, Hash)]
struct Repr<T> {
    nodes: SmallVec<[Node; 4]>,
    kids: SmallVec<[u32; 6]>,
    sets: SmallVec<[Set; 2]>,
    cuts: SmallVec<[i64; 4]>,
    leaves: Leaves<T>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Node {
    set: u32,
    at: u32,
}

impl Node {
    const LEAF: u32 = u32::MAX;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Set {
    var: Var,
    cuts: u32,
    n: u32,
}

// By the name itself, where a `Var` hashes by its address: a digest is the same in every run.
impl Hash for Set {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (self.var.0, self.cuts, self.n).hash(state);
    }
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

impl<'a, T> View<'a, T> {
    fn var(&self) -> Option<Var> {
        match self {
            View::Leaf(_) => None,
            View::Test { var, .. } => Some(*var),
        }
    }

    // A node that does not test `on` leads to itself, `own`, whatever `on` is.
    fn parted(&self, on: Var, own: &'a [u32; 1]) -> (&'a [i64], &'a [u32]) {
        match self {
            View::Test { var, cuts, kids } if *var == on => (cuts, kids),
            _ => (&[], own),
        }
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

fn sealed<T: Hash>(repr: Repr<T>) -> Diagram<T> {
    let digest = FxBuild::default().hash_one(&repr);
    Diagram { body: Body::Graph(Arc::new(repr)), digest }
}

fn lone<T: Hash>(leaf: T) -> Diagram<T> {
    let digest = FxBuild::default().hash_one(&leaf);
    Diagram { body: Body::Leaf(leaf), digest }
}

impl<T> Diagram<T> {
    /// A [`Self::size`] past which a caller may choose to give a value up. Nothing here enforces it; [`crate::limited`]
    /// ends work as it grows.
    pub const BUDGET: usize = 1 << 14;

    fn src(&self) -> Src<'_, T> {
        match &self.body {
            Body::Leaf(leaf) => Src::Leaf(leaf),
            Body::Graph(repr) => Src::Graph { nodes: &repr.nodes, kids: &repr.kids, sets: &repr.sets, cuts: &repr.cuts, leaves: &repr.leaves },
        }
    }

    pub(crate) fn vars(&self) -> impl Iterator<Item = Var> + '_ {
        self.sets().iter().map(|set| set.var)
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

    /// The leaf at the state `value` describes: it is asked for each variable on the way down, by its lower-case name.
    /// This is the fastest way to ask, as nothing is looked up by a name in another case.
    pub fn at(&self, value: impl Fn(&str) -> i32) -> &T {
        let src = self.src();
        let mut at = src.len() - 1;
        loop {
            match src.node(at) {
                View::Leaf(leaf) => return leaf,
                View::Test { var, cuts, kids } => {
                    let held = i64::from(value(var.0));
                    at = kids[cuts.partition_point(|&c| c <= held)];
                }
            }
        }
    }

    /// The leaf at `state`, whose names may be in any case. A variable it lacks is `0`.
    ///
    /// A name `state` holds in lower case is found by one lookup. The first it lacks takes a look at every name, and so does
    /// each after it where `state` has a name with a capital letter.
    pub fn at_state(&self, state: &BTreeMap<String, i32>) -> &T {
        let state = State::of(state);
        self.at(|name| state.read(name))
    }

    /// The variables this depends on, in lower case and in order.
    pub fn support(&self) -> Vec<&str> {
        let mut out: Vec<&str> = self.sets().iter().map(|set| set.var.0).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Whether this depends on a variable `wanted` is true of, asked by its lower-case name.
    pub fn tests(&self, wanted: impl Fn(&str) -> bool) -> bool {
        self.sets().iter().any(|set| wanted(set.var.0))
    }

    /// How many tests it is made of: 0 where it gives one leaf everywhere. Time and memory grow with it.
    pub fn size(&self) -> usize {
        match &self.body {
            Body::Leaf(_) => 0,
            Body::Graph(repr) => repr.nodes.len() - repr.leaves.len(),
        }
    }

    /// The leaf, where this gives the same one at every state.
    pub fn constant(&self) -> Option<&T> {
        match self.src().node(self.root()) {
            View::Leaf(leaf) => Some(leaf),
            View::Test { .. } => None,
        }
    }

    /// Each leaf with where it is given, as `self.map(|x| x == leaf)` would say, in the order of [`Self::leaves`].
    pub fn regions(&self) -> Vec<(&T, Diagram<bool>)> {
        ops::regions(self)
    }

    /// This with each variable renamed by `rename`. `None` where the new names sort in another order than the old, two
    /// become one, or one has a capital letter, as the diagram would then have to be built again.
    pub fn renamed(&self, rename: &impl Fn(&str) -> String) -> Option<Self>
    where
        T: Clone + Eq + Hash,
    {
        ops::renamed(self, rename)
    }

    /// Every leaf given at some state, each once.
    pub fn leaves(&self) -> impl Iterator<Item = &T> {
        match &self.body {
            Body::Leaf(leaf) => std::slice::from_ref(leaf).iter(),
            Body::Graph(repr) => repr.leaves.iter(),
        }
    }
}

impl<T: Clone + Eq + Hash> Diagram<T> {
    /// `value` at every state.
    pub fn leaf(value: T) -> Self {
        lone(value)
    }

    /// `then` where `var` is one of `values`, and `otherwise` elsewhere.
    pub fn split(var: &str, values: &Values, then: T, otherwise: T) -> Self {
        let mut out = Builder::new();
        let (yes, no) = (out.leaf(then), out.leaf(otherwise));
        let root = out.test(folded(var), values.cuts(), &values.ranged_as(yes, no));
        out.finish(root)
    }

    /// What this gives once `var` is known to be `value`. The answer no longer depends on `var`.
    pub fn fixed(&self, var: &str, value: i32) -> Self {
        ops::fixed(self, folded(var), i64::from(value))
    }

    /// Each leaf replaced by `f` of it.
    pub fn map<U: Clone + Eq + Hash>(&self, f: impl Fn(&T) -> U) -> Diagram<U> {
        ops::map(self, &f)
    }

    /// `f` of the two leaves at every state. It is asked for each pair of leaves that can occur together, in no promised
    /// order, and should give the same answer whenever it is asked again.
    ///
    /// ```
    /// use tacet::{Compare, Diagram};
    ///
    /// let worth = |name, value| Diagram::compare(name, Compare::Eq, 1).select(&Diagram::leaf(value), &Diagram::leaf(0));
    /// let sum = worth("hat", 2).apply(&worth("coat", 5), |a, b| a + b);
    /// assert_eq!(*sum.at(|_| 1), 7);
    /// ```
    pub fn apply<U, V: Clone + Eq + Hash>(&self, other: &Diagram<U>, f: impl Fn(&T, &U) -> V) -> Diagram<V> {
        ops::apply(self, other, &f)
    }

    /// Each leaf replaced by the diagram `f` makes of it: at a state, the answer is what `f(leaf there)` gives there.
    pub fn bind<U: Clone + Eq + Hash>(&self, f: impl Fn(&T) -> Diagram<U>) -> Diagram<U> {
        let images: SmallVec<[Diagram<U>; 4]> = self.leaves().map(f).collect();
        if images.iter().all(|image| image.constant().is_some()) {
            return ops::relabelled(self, |at| images[at].constant().cloned().expect("a constant"));
        }
        let (which, images) = grouped(&images);
        if let [one] = images[..] {
            return one.clone();
        }
        // Few leaves are told apart as they are met, so a part where both images agree is never looked at.
        if let ([one, other], true) = (&images[..], which.len() <= 8) {
            let first: SmallVec<[*const T; 8]> = self.leaves().zip(&which).filter(|(_, &way)| way == 0).map(|(leaf, _)| std::ptr::from_ref(leaf)).collect();
            return ops::ite(self, &|leaf| first.contains(&std::ptr::from_ref(leaf)), one, other);
        }
        let ways = ops::relabelled(self, |at| which[at]);
        if let [one, other] = images[..] {
            return ops::ite(&ways, &|&way| way == 0, one, other);
        }
        let base = which[which.len() - 1];
        let (mut out, mut steps) = (images[base as usize].clone(), Steps::begin());
        for (&way, region) in ways.regions().iter().rev().filter(|(&way, _)| way != base) {
            out = region.select(images[way as usize], &out);
            steps.took(out.size());
        }
        out
    }
}

/// The place of each among those that differ, and those, in the order first met.
fn grouped<U: Clone + Eq + Hash>(all: &[Diagram<U>]) -> (SmallVec<[u32; 8]>, SmallVec<[&Diagram<U>; 4]>) {
    let (mut which, mut differ): (SmallVec<[u32; 8]>, SmallVec<[&Diagram<U>; 4]>) = Default::default();
    let mut places: FxMap<&Diagram<U>, u32> = FxMap::default();
    for one in all {
        let next = differ.len() as u32;
        let place = match all.len() > 8 {
            false => differ.iter().position(|had| *had == one).map_or(next, |at| at as u32),
            true => *places.entry(one).or_insert(next),
        };
        if place == next {
            differ.push(one);
        }
        which.push(place);
    }
    (which, differ)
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

    /// Where `var` is one of `values`.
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
            _ => ops::joined(self, other, false),
        }
    }

    /// Where either holds.
    pub fn or(&self, other: &Self) -> Self {
        match (self.constant(), other.constant()) {
            (Some(true), _) | (_, Some(false)) => self.clone(),
            (Some(false), _) | (_, Some(true)) => other.clone(),
            _ if self == other => self.clone(),
            _ => ops::joined(self, other, true),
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

    /// Where this does not hold.
    pub fn not(&self) -> Self {
        let Body::Graph(repr) = &self.body else { return lone(self.constant() != Some(&true)) };
        let leaves = Leaves::of(repr.leaves.iter().map(|held| !held));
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

    /// This written as few, wide cubes: at each state where `care` holds, some cube holds exactly where this does. What
    /// the cubes say where `care` does not hold is left open, which can make them simpler. Pass [`Self::always`] to
    /// cover this exactly.
    ///
    /// The cover is prime and irredundant: no cube can be widened or dropped. One meaning has one cover, its variables in
    /// name order.
    ///
    /// ```
    /// use tacet::{Compare, Diagram, Values};
    ///
    /// let red = Diagram::within("color", &Values::of([1, 2]));
    /// let reachable = Diagram::within("color", &Values::of([0, 1, 2]));
    /// let [cube] = &red.cover(&reachable)[..] else { panic!() };
    /// assert!(cube[0].1.contains(1) && !cube[0].1.contains(0));
    /// ```
    pub fn cover(&self, care: &Diagram<bool>) -> Vec<Cube> {
        cover::cover(self, care)
    }

    /// Whether the [cover](Self::cover) of this has at most `most` cubes. Work stops at the first cube too many.
    pub fn covered_within(&self, most: usize) -> bool {
        cover::within(self, most)
    }

    /// Whether [`Self::cubes`] lists at most `most` ways to where this holds, counted without listing them.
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

    /// Where any of `cubes` holds: reads a [cover](Self::cover) back.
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
        below = out.test(*var, values.cuts(), &values.ranged_as(below, no));
    }
    out.finish(below)
}

#[cfg(test)]
mod tests;
