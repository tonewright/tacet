// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::hash::BuildHasher;

use fx_hash::{FxBuild, FxMap};
use smallvec::SmallVec;

use crate::limit::Steps;

use super::build::{zip, Builder};
use super::index::Index;
use super::{Diagram, Var, View};

// A leaf is a count, and the first two are the numbers of these nodes: where nothing holds, and where one does.
pub(super) const NEVER: u32 = 0;
pub(super) const ALWAYS: u32 = 1;

const LEAF: u32 = u32::MAX;

pub(super) struct Table {
    vars: Vec<Var>,
    nodes: Vec<Node>,
    cuts: Vec<i64>,
    kids: Vec<u32>,
    held: Index,
    counts: Vec<u32>,
    done: FxMap<(u32, u64), u32>,
    pub(super) steps: Steps,
}

#[derive(Clone, Copy)]
struct Node {
    var: u32,
    cuts: u32,
    kids: u32,
    many: u32,
}

#[derive(Clone, Copy)]
enum Step {
    And,
    Or,
    Without,
    Count,
    Counted(u32),
}

impl Step {
    fn number(self) -> u32 {
        match self {
            Step::And => 0,
            Step::Or => 1,
            Step::Without => 2,
            Step::Count => 3,
            Step::Counted(many) => 4 + many,
        }
    }
}

impl Table {
    pub(super) fn of(diagrams: &[&Diagram<bool>]) -> (Self, Vec<u32>) {
        let mut out = Self::over(diagrams);
        let roots = diagrams.iter().map(|d| out.copied(d, |_| false)).collect();
        (out, roots)
    }

    pub(super) fn forgetting(from: &Diagram<bool>, forgotten: impl Fn(&str) -> bool) -> Diagram<bool> {
        let mut out = Self::over(&[from]);
        out.steps.took(from.src().len() as usize);
        let gone: Vec<bool> = out.vars.iter().map(|var| forgotten(var.0)).collect();
        let root = out.copied(from, |var| gone[var as usize]);
        out.read(root)
    }

    fn over(diagrams: &[&Diagram<bool>]) -> Self {
        let mut vars: Vec<Var> = diagrams.iter().flat_map(|d| d.sets()).map(|set| set.var).collect();
        vars.sort_unstable();
        vars.dedup();
        let mut out = Self { vars, nodes: Vec::new(), cuts: Vec::new(), kids: Vec::new(), held: Index::default(), counts: Vec::new(), done: FxMap::default(), steps: Steps::begin() };
        out.count(ALWAYS);
        out
    }

    pub(super) fn var(&self, at: u32) -> Var {
        self.vars[at as usize]
    }

    pub(super) fn top(&self, at: u32) -> u32 {
        self.nodes[at as usize].var
    }

    pub(super) fn and(&mut self, a: u32, b: u32) -> u32 {
        match (a, b) {
            (NEVER, _) | (_, NEVER) => NEVER,
            (ALWAYS, x) | (x, ALWAYS) => x,
            _ if a == b => a,
            _ => self.step(Step::And, a.min(b), a.max(b)),
        }
    }

    pub(super) fn or(&mut self, a: u32, b: u32) -> u32 {
        match (a, b) {
            (ALWAYS, _) | (_, ALWAYS) => ALWAYS,
            (NEVER, x) | (x, NEVER) => x,
            _ if a == b => a,
            _ => self.step(Step::Or, a.min(b), a.max(b)),
        }
    }

    pub(super) fn without(&mut self, a: u32, b: u32) -> u32 {
        match (a, b) {
            (NEVER, _) | (_, ALWAYS) => NEVER,
            (_, NEVER) => a,
            _ if a == b => NEVER,
            _ => self.step(Step::Without, a, b),
        }
    }

    pub(super) fn counting(&mut self, counts: u32, here: u32) -> u32 {
        match here {
            NEVER => counts,
            _ => self.step(Step::Count, counts, here),
        }
    }

    pub(super) fn counted(&mut self, counts: u32, here: u32, many: u32) -> u32 {
        match here {
            NEVER => NEVER,
            _ => self.step(Step::Counted(many), counts, here),
        }
    }

    pub(super) fn parted(&self, at: u32, var: u32) -> (SmallVec<[i64; 4]>, SmallVec<[u32; 4]>) {
        let node = self.nodes[at as usize];
        match node.var == var {
            true => (self.cuts_of(node).into(), self.kids_of(node).into()),
            false => (SmallVec::new(), SmallVec::from_slice(&[at])),
        }
    }

    pub(super) fn test(&mut self, var: u32, cuts: &[i64], kids: &[u32]) -> u32 {
        let mut cut: SmallVec<[i64; 8]> = SmallVec::new();
        let mut kid: SmallVec<[u32; 8]> = SmallVec::from_slice(&kids[..1]);
        for (&from, &next) in cuts.iter().zip(&kids[1..]) {
            if kid.last() != Some(&next) {
                cut.push(from);
                kid.push(next);
            }
        }
        if cut.is_empty() {
            return kid[0];
        }
        let hash = FxBuild::default().hash_one((var, &*cut, &*kid));
        let same = |at: u32| {
            let node = self.nodes[at as usize];
            node.var == var && self.kids_of(node) == &*kid && self.cuts_of(node) == &*cut
        };
        if let Some(at) = self.held.find(hash, same) {
            return at;
        }
        let at = self.nodes.len() as u32;
        self.nodes.push(Node { var, cuts: self.cuts.len() as u32, kids: self.kids.len() as u32, many: cut.len() as u32 });
        self.cuts.extend_from_slice(&cut);
        self.kids.extend_from_slice(&kid);
        self.held.add(hash, at);
        at
    }

    fn cuts_of(&self, node: Node) -> &[i64] {
        &self.cuts[node.cuts as usize..(node.cuts + node.many) as usize]
    }

    fn kids_of(&self, node: Node) -> &[u32] {
        &self.kids[node.kids as usize..(node.kids + node.many + 1) as usize]
    }

    fn count(&mut self, many: u32) -> u32 {
        while self.counts.len() <= many as usize {
            self.counts.push(self.nodes.len() as u32);
            self.nodes.push(Node { var: LEAF, cuts: self.counts.len() as u32 - 1, kids: 0, many: 0 });
        }
        self.counts[many as usize]
    }

    fn step(&mut self, step: Step, a: u32, b: u32) -> u32 {
        let asked = (step.number(), u64::from(a) << 32 | u64::from(b));
        if let Some(&at) = self.done.get(&asked) {
            return at;
        }
        let (x, y) = (self.nodes[a as usize], self.nodes[b as usize]);
        let at = if x.var == LEAF && y.var == LEAF {
            let (n, here) = (x.cuts, y.cuts != 0);
            match step {
                Step::And => self.count(u32::from(n != 0 && here)),
                Step::Or => self.count(u32::from(n != 0 || here)),
                Step::Without => self.count(u32::from(n != 0 && !here)),
                Step::Count => self.count(n + u32::from(here)),
                Step::Counted(many) => self.count(u32::from(n == many && here)),
            }
        } else {
            let var = x.var.min(y.var);
            let ((a_cuts, a_kids), (b_cuts, b_kids)) = (self.parted(a, var), self.parted(b, var));
            let (cuts, pairs) = zip(&a_cuts, &b_cuts);
            self.steps.down(pairs.len());
            let kids: SmallVec<[u32; 8]> = pairs.iter().map(|&(i, j)| self.stepped(step, a_kids[i], b_kids[j])).collect();
            self.steps.up();
            self.test(var, &cuts, &kids)
        };
        self.done.insert(asked, at);
        at
    }

    fn stepped(&mut self, step: Step, a: u32, b: u32) -> u32 {
        match step {
            Step::And => self.and(a, b),
            Step::Or => self.or(a, b),
            Step::Without => self.without(a, b),
            Step::Count => self.counting(a, b),
            Step::Counted(many) => self.counted(a, b, many),
        }
    }

    fn copied(&mut self, from: &Diagram<bool>, forgotten: impl Fn(u32) -> bool) -> u32 {
        let src = from.src();
        let mut made: Vec<u32> = Vec::with_capacity(src.len() as usize);
        for at in 0..src.len() {
            let here = match src.node(at) {
                View::Leaf(&held) => u32::from(held),
                View::Test { var, cuts, kids } => {
                    let var = self.vars.binary_search(&var).expect("every variable tested is in its sets") as u32;
                    let kids: SmallVec<[u32; 8]> = kids.iter().map(|&kid| made[kid as usize]).collect();
                    match forgotten(var) {
                        true => {
                            self.steps.took(kids.len());
                            kids.iter().fold(NEVER, |any, &kid| self.or(any, kid))
                        }
                        false => self.test(var, cuts, &kids),
                    }
                }
            };
            made.push(here);
        }
        made[from.root() as usize]
    }

    fn read(&self, root: u32) -> Diagram<bool> {
        let mut wanted = vec![false; root as usize + 1];
        wanted[root as usize] = true;
        for at in (0..wanted.len()).rev().filter(|&at| at > ALWAYS as usize) {
            if wanted[at] {
                self.kids_of(self.nodes[at]).iter().for_each(|&kid| wanted[kid as usize] = true);
            }
        }
        let mut out = Builder::new();
        let mut made = vec![0; wanted.len()];
        for at in (0..wanted.len()).filter(|&at| wanted[at]) {
            let node = self.nodes[at];
            made[at] = match node.var {
                LEAF => out.leaf(at as u32 != NEVER),
                var => {
                    let kids: SmallVec<[u32; 8]> = self.kids_of(node).iter().map(|&kid| made[kid as usize]).collect();
                    out.test(self.vars[var as usize], self.cuts_of(node), &kids)
                }
            };
        }
        out.finish(made[root as usize])
    }
}
