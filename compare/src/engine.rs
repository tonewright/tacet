// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

use fx_hash::FxMap;
use oxidd::util::Ref;
use oxidd::{BooleanFunctionQuant, BooleanOperator, HasLevel, InnerNode, Manager, ManagerRef, Node, VarNo};
use oxidd_core::LevelView;
use tacet::{Compare, Diagram, Union};

/// What both libraries can do, so that each piece of work is written once.
pub trait Engine {
    type F: Clone + PartialEq + Send + Sync;
    type State: Send + Sync;
    type Vars;

    fn compare(&self, variable: usize, compare: Compare, value: i32) -> Self::F;
    fn and(&self, a: &Self::F, b: &Self::F) -> Self::F;
    fn or(&self, a: &Self::F, b: &Self::F) -> Self::F;
    fn not(&self, a: &Self::F) -> Self::F;
    fn any(&self, all: &[Self::F]) -> Self::F;
    /// How many pairs both hold somewhere, of each rule in `from` with every rule after it.
    fn overlaps(&self, rules: &[Self::F], from: impl Iterator<Item = usize>) -> usize;
    fn vars(&self, all: &[usize]) -> Self::Vars;
    fn forget(&self, a: &Self::F, vars: &Self::Vars) -> Self::F;
    fn state(&self, values: &[i32]) -> Self::State;
    /// Whether each function holds, at one state after another.
    fn asked(&self, all: &[Self::F], states: &[Self::State]) -> impl Iterator<Item = bool>;
    fn size(&self, a: &Self::F) -> usize;
    /// Forgets what earlier work left behind.
    fn rest(&self);
}

pub struct Tacet;

fn name(variable: usize) -> String {
    format!("v{variable:03}")
}

impl Engine for Tacet {
    type F = Diagram<bool>;
    type State = FxMap<String, i32>;
    type Vars = Vec<String>;

    fn compare(&self, variable: usize, compare: Compare, value: i32) -> Self::F {
        Diagram::compare(&name(variable), compare, value)
    }

    fn and(&self, a: &Self::F, b: &Self::F) -> Self::F {
        a.and(b)
    }

    fn or(&self, a: &Self::F, b: &Self::F) -> Self::F {
        a.or(b)
    }

    fn not(&self, a: &Self::F) -> Self::F {
        a.not()
    }

    fn any(&self, all: &[Self::F]) -> Self::F {
        all.iter().collect::<Union>().whole()
    }

    fn overlaps(&self, rules: &[Self::F], from: impl Iterator<Item = usize>) -> usize {
        from.map(|a| rules[a + 1..].iter().filter(|b| rules[a].meets(b)).count()).sum()
    }

    fn vars(&self, all: &[usize]) -> Self::Vars {
        all.iter().map(|&variable| name(variable)).collect()
    }

    fn forget(&self, a: &Self::F, vars: &Self::Vars) -> Self::F {
        a.exists(|name| vars.iter().any(|one| one == name))
    }

    fn state(&self, values: &[i32]) -> Self::State {
        values.iter().enumerate().map(|(variable, &value)| (name(variable), value)).collect()
    }

    fn asked(&self, all: &[Self::F], states: &[Self::State]) -> impl Iterator<Item = bool> {
        states.iter().flat_map(move |state| all.iter().map(move |one| *one.at(|name| state[name])))
    }

    fn size(&self, a: &Self::F) -> usize {
        a.size()
    }

    fn rest(&self) {}
}

/// How OxiDD is asked a question that needs no new function.
#[derive(Clone, Copy, PartialEq)]
pub enum Asked {
    /// By the operations it comes with.
    AsGiven,
    /// By following its nodes, with nothing remembered: fast on small functions, exponential at worst.
    ByHand,
}

/// A number is `bits` true-or-false variables, the highest bit first.
pub struct Oxi<F: BooleanFunctionQuant> {
    manager: F::ManagerRef,
    each: Vec<F>,
    every: F,
    bits: usize,
    asked: Asked,
}

/// Whether two functions both hold somewhere.
fn meet<'m, M: Manager<InnerNode: HasLevel>>(manager: &'m M, a: Ref<'m, M::Edge>, b: Ref<'m, M::Edge>, always: Ref<M::Edge>) -> bool {
    match (manager.get_node(a), manager.get_node(b)) {
        (Node::Inner(x), Node::Inner(y)) => {
            let (from_a, from_b) = (x.level() <= y.level(), y.level() <= x.level());
            (0..2).any(|way| meet(manager, if from_a { x.child(way) } else { a }, if from_b { y.child(way) } else { b }, always))
        }
        (Node::Terminal(_), Node::Terminal(_)) => a == always && b == always,
        (Node::Terminal(_), _) => a == always,
        (_, Node::Terminal(_)) => b == always,
    }
}

impl<F: BooleanFunctionQuant> Oxi<F> {
    pub fn new(manager: F::ManagerRef, variables: usize, bits: usize, asked: Asked) -> Self {
        let count = (variables * bits) as VarNo;
        let each: Vec<F> = manager.with_manager_exclusive(|manager| manager.add_vars(count).map(|i| F::var(manager, i).unwrap()).collect());
        let every = each.iter().rev().cloned().reduce(|all, one| one.and(&all).unwrap()).unwrap();
        Self { manager, each, every, bits, asked }
    }

    /// The bits of a variable, the lowest first, each with whether `value` has it.
    fn bits(&self, variable: usize, value: i32) -> impl Iterator<Item = (&F, bool)> {
        self.each[variable * self.bits..(variable + 1) * self.bits].iter().rev().enumerate().map(move |(bit, one)| (one, value >> bit & 1 == 1))
    }

    fn all(&self) -> F {
        self.manager.with_manager_shared(|manager| F::t(manager))
    }

    fn at_least(&self, variable: usize, value: i32) -> F {
        self.bits(variable, value).fold(self.all(), |rest, (one, set)| if set { one.and(&rest) } else { one.or(&rest) }.unwrap())
    }

    fn is(&self, variable: usize, value: i32) -> F {
        self.bits(variable, value).fold(self.all(), |rest, (one, set)| if set { one.and(&rest) } else { one.not().and_then(|off| off.and(&rest)) }.unwrap())
    }
}

impl<F: BooleanFunctionQuant + Send + Sync> Engine for Oxi<F>
where
    for<'id> F::Manager<'id>: Manager<InnerNode: HasLevel>,
    F::ManagerRef: Send + Sync,
{
    type F = F;
    type State = Vec<(VarNo, bool)>;
    type Vars = F;

    fn compare(&self, variable: usize, compare: Compare, value: i32) -> F {
        let next = matches!(compare, Compare::Gt | Compare::Le);
        assert!(value >= 0 && (value + i32::from(next)) >> self.bits == 0, "{value} does not fit {} bits", self.bits);
        match compare {
            Compare::Ge => self.at_least(variable, value),
            Compare::Gt => self.at_least(variable, value + 1),
            Compare::Lt => self.at_least(variable, value).not().unwrap(),
            Compare::Le => self.at_least(variable, value + 1).not().unwrap(),
            Compare::Eq => self.is(variable, value),
            Compare::Ne => self.is(variable, value).not().unwrap(),
        }
    }

    fn and(&self, a: &F, b: &F) -> F {
        a.and(b).unwrap()
    }

    fn or(&self, a: &F, b: &F) -> F {
        a.or(b).unwrap()
    }

    fn not(&self, a: &F) -> F {
        a.not().unwrap()
    }

    fn any(&self, all: &[F]) -> F {
        match all {
            [] => self.manager.with_manager_shared(|manager| F::f(manager)),
            [one] => one.clone(),
            _ => {
                let (low, high) = all.split_at(all.len() / 2);
                self.or(&self.any(low), &self.any(high))
            }
        }
    }

    fn overlaps(&self, rules: &[F], from: impl Iterator<Item = usize>) -> usize {
        self.manager.with_manager_shared(|manager| {
            let (always, never, every) = (F::t_edge(manager), F::f_edge(manager), self.every.as_edge(manager));
            let rules: Vec<_> = rules.iter().map(|rule| rule.as_edge(manager)).collect();
            let both = |a, b| {
                if self.asked == Asked::ByHand {
                    return meet(manager, a, b, always.borrowed());
                }
                let somewhere = F::apply_exists_edge(manager, BooleanOperator::And, a, b, every).unwrap();
                let met = somewhere != never;
                manager.drop_edge(somewhere);
                met
            };
            let count = from.map(|a| rules[a + 1..].iter().filter(|&&b| both(rules[a], b)).count()).sum();
            manager.drop_edge(always);
            manager.drop_edge(never);
            count
        })
    }

    fn vars(&self, all: &[usize]) -> F {
        let bits = all.iter().flat_map(|variable| variable * self.bits..(variable + 1) * self.bits);
        bits.map(|bit| self.each[bit].clone()).reduce(|all, one| self.and(&all, &one)).unwrap()
    }

    fn forget(&self, a: &F, vars: &F) -> F {
        a.exists(vars).unwrap()
    }

    fn state(&self, values: &[i32]) -> Self::State {
        let bits = values.iter().flat_map(|value| (0..self.bits).rev().map(move |bit| value >> bit & 1 == 1));
        bits.enumerate().map(|(variable, on)| (variable as VarNo, on)).collect()
    }

    fn asked(&self, all: &[F], states: &[Self::State]) -> impl Iterator<Item = bool> {
        let held: Vec<bool> = self.manager.with_manager_shared(|manager| {
            let always = F::t_edge(manager);
            let holds = |one: &F, state: &Self::State| {
                let mut at = one.as_edge(manager);
                if self.asked == Asked::AsGiven {
                    return F::eval_edge(manager, at, state.iter().copied());
                }
                while let Node::Inner(node) = manager.get_node(at) {
                    at = node.child(usize::from(!state[node.level() as usize].1));
                }
                at == always.borrowed()
            };
            let held = states.iter().flat_map(|state| all.iter().map(move |one| (one, state))).map(|(one, state)| holds(one, state)).collect();
            manager.drop_edge(always);
            held
        });
        held.into_iter()
    }

    fn size(&self, a: &F) -> usize {
        a.node_count()
    }

    fn rest(&self) {
        self.manager.with_manager_shared(|manager| {
            manager.gc();
            // Collecting shrinks each level's table, which the next run would pay to grow again.
            manager.levels().for_each(|mut level| level.reserve(256));
        });
    }
}
