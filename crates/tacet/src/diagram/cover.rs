// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::rc::Rc;

use fx_hash::FxMap;

use super::build::{zip, Builder};
use super::{Diagram, Values, Var, View};

/// One cube of a cover: the values it takes of each variable it names, in the diagram's variable order.
pub type Cube = Vec<(String, Values)>;

type Cubes = Rc<Vec<Vec<(Var, Values)>>>;
type Memo = FxMap<(Diagram<bool>, Diagram<bool>), (Cubes, Diagram<bool>)>;

pub(super) fn cover(on: &Diagram<bool>, care: &Diagram<bool>) -> Vec<Cube> {
    let must = on.and(care);
    let may = on.or(&care.not());
    let (cubes, _) = isop(&must, &may, &mut Memo::default(), usize::MAX).expect("no cover passes every count");
    cubes.iter().map(|cube| cube.iter().map(|(var, set)| (var.0.to_string(), set.clone())).collect()).collect()
}

pub(super) fn within(on: &Diagram<bool>, most: usize) -> bool {
    isop(on, on, &mut Memo::default(), most).is_some()
}

pub(super) fn held(cube: &[(String, Values)]) -> Diagram<bool> {
    cube.iter().fold(Diagram::always(), |all, (var, set)| all.and(&Diagram::within(var, set)))
}

fn isop(must: &Diagram<bool>, may: &Diagram<bool>, memo: &mut Memo, most: usize) -> Option<(Cubes, Diagram<bool>)> {
    if must.is_never() {
        return Some((Rc::default(), Diagram::never()));
    }
    if may.is_always() {
        return Some((Rc::new(vec![Vec::new()]), Diagram::always()));
    }
    let key = (must.clone(), may.clone());
    if let Some(found) = memo.get(&key) {
        return Some(found.clone());
    }
    let top = |d: &Diagram<bool>| d.src().var(d.root());
    let var = match (top(must), top(may)) {
        (Some(a), Some(b)) => a.min(b),
        (a, b) => a.or(b).expect("a diagram that is neither never nor always tests a variable"),
    };
    let (must_cuts, musts) = below(must, var);
    let (may_cuts, mays) = below(may, var);
    let (cuts, pairs) = zip(&must_cuts, &may_cuts);
    let musts: Vec<&Diagram<bool>> = pairs.iter().map(|&(x, _)| &musts[x]).collect();
    let mays: Vec<&Diagram<bool>> = pairs.iter().map(|&(_, y)| &mays[y]).collect();
    let parts = pairs.len();
    let many = mays.iter().fold(Diagram::leaf(0usize), |n, may| n.apply(*may, |n, here| n + usize::from(*here)));
    let mut open: Vec<Diagram<bool>> = musts.iter().map(|&must| must.clone()).collect();
    let mut covered: Vec<Diagram<bool>> = vec![Diagram::never(); parts];
    let mut out: Vec<Vec<(Var, Values)>> = Vec::new();
    let mut fewest = 1;
    while !open.iter().all(Diagram::is_never) {
        let left = open.iter().fold(Diagram::never(), |any, part| any.or(part));
        let mut need = many.apply(&left, |n, here| *here && *n == fewest);
        while need.is_never() {
            fewest += 1;
            need = many.apply(&left, |n, here| *here && *n == fewest);
        }
        let mut round: Vec<usize> = Vec::new();
        for (j, may) in mays.iter().enumerate() {
            if round.len() == fewest {
                break;
            }
            if round.len() + parts - j == fewest {
                round.extend(j..parts);
                break;
            }
            let with = need.and(may);
            if !with.is_never() {
                need = with;
                round.push(j);
            }
        }
        let within = round.iter().fold(Diagram::always(), |all, &j| all.and(mays[j]));
        let (cubes, said) = isop(&need, &within, memo, most)?;
        if out.len() + cubes.len() > most {
            return None;
        }
        let unsaid = said.not();
        for &j in &round {
            covered[j] = covered[j].or(&said);
            open[j] = open[j].and(&unsaid);
        }
        let literal = Values::from_parts(cuts.to_vec(), (0..parts).map(|j| round.contains(&j)).collect());
        for cube in cubes.iter() {
            let mut cube = cube.clone();
            if !literal.is_all() {
                cube.insert(0, (var, literal.clone()));
            }
            out.push(cube);
        }
    }
    let found = (Rc::new(out), joined(var, &cuts, &covered));
    memo.insert(key, found.clone());
    Some(found)
}

fn below(d: &Diagram<bool>, var: Var) -> (Vec<i64>, Vec<Diagram<bool>>) {
    let src = d.src();
    match src.node(d.root()) {
        View::Test { var: tested, cuts, kids } if tested == var => {
            let kid = |at: u32| match src.node(at) {
                View::Leaf(&held) => Diagram::leaf(held),
                View::Test { .. } => {
                    let mut out = Builder::new();
                    let root = out.copied(src, at, &mut FxMap::default());
                    out.finish(root)
                }
            };
            (cuts.to_vec(), kids.iter().map(|&at| kid(at)).collect())
        }
        _ => (Vec::new(), vec![d.clone()]),
    }
}

fn joined(var: Var, cuts: &[i64], parts: &[Diagram<bool>]) -> Diagram<bool> {
    let mut out = Builder::new();
    let mut done = FxMap::default();
    let kids: Vec<u32> = parts
        .iter()
        .map(|part| {
            done.clear();
            out.copied(part.src(), part.root(), &mut done)
        })
        .collect();
    let root = out.test(var, cuts, &kids);
    out.finish(root)
}

#[cfg(test)]
mod tests;
