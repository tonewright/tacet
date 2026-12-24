// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::rc::Rc;

use fx_hash::FxMap;
use smallvec::SmallVec;

use super::build::zip;
use super::{Diagram, Values};
use table::{Table, ALWAYS, NEVER};

mod table;

/// One cube of a cover: the values it takes of each variable it names, in the diagram's variable order.
pub type Cube = Vec<(String, Values)>;

type Cubes = Rc<Vec<Option<Rc<Literal>>>>;
type Memo = FxMap<(u32, u32), (Cubes, u32)>;

struct Literal {
    var: u32,
    set: Rc<Values>,
    rest: Option<Rc<Literal>>,
}

pub(super) fn cover(on: &Diagram<bool>, care: &Diagram<bool>) -> Vec<Cube> {
    let (mut table, roots) = Table::of(&[on, care]);
    let (on, care) = (roots[0], roots[1]);
    let must = table.and(on, care);
    let open = table.without(ALWAYS, care);
    let may = table.or(on, open);
    let (cubes, _) = isop(&mut table, (must, may), &mut Memo::default(), usize::MAX).expect("no cover passes every count");
    let literals = |cube: &Option<Rc<Literal>>| std::iter::successors(cube.clone(), |one| one.rest.clone()).map(|one| (table.var(one.var).0.to_string(), (*one.set).clone())).collect();
    cubes.iter().map(literals).collect()
}

pub(super) fn within(on: &Diagram<bool>, most: usize) -> bool {
    let (mut table, roots) = Table::of(&[on]);
    isop(&mut table, (roots[0], roots[0]), &mut Memo::default(), most).is_some()
}

pub(super) fn held(cube: &[(String, Values)]) -> Diagram<bool> {
    cube.iter().fold(Diagram::always(), |all, (var, set)| all.and(&Diagram::within(var, set)))
}

fn isop(table: &mut Table, (must, may): (u32, u32), memo: &mut Memo, most: usize) -> Option<(Cubes, u32)> {
    if must == NEVER {
        return Some((Rc::default(), NEVER));
    }
    if may == ALWAYS {
        return Some((Rc::new(vec![None]), ALWAYS));
    }
    if let Some(found) = memo.get(&(must, may)) {
        return Some(found.clone());
    }
    let var = table.top(must).min(table.top(may));
    table.steps.down(1);
    let ((must_cuts, musts), (may_cuts, mays)) = (table.parted(must, var), table.parted(may, var));
    let (cuts, pairs) = zip(&must_cuts, &may_cuts);
    let mut open: SmallVec<[u32; 8]> = pairs.iter().map(|&(x, _)| musts[x]).collect();
    let mays: SmallVec<[u32; 8]> = pairs.iter().map(|&(_, y)| mays[y]).collect();
    let parts = pairs.len();
    let many = mays.iter().fold(NEVER, |many, &may| table.counting(many, may));
    let mut covered: SmallVec<[u32; 8]> = SmallVec::from_elem(NEVER, parts);
    let mut out: Vec<Option<Rc<Literal>>> = Vec::new();
    let mut fewest = 1;
    while open.iter().any(|&part| part != NEVER) {
        let left = open.iter().fold(NEVER, |any, &part| table.or(any, part));
        let mut need = table.counted(many, left, fewest as u32);
        while need == NEVER {
            fewest += 1;
            need = table.counted(many, left, fewest as u32);
        }
        let mut round: SmallVec<[usize; 8]> = SmallVec::new();
        for (j, &may) in mays.iter().enumerate() {
            if round.len() == fewest {
                break;
            }
            if round.len() + parts - j == fewest {
                round.extend(j..parts);
                break;
            }
            let with = table.and(need, may);
            if with != NEVER {
                need = with;
                round.push(j);
            }
        }
        let within = round.iter().fold(ALWAYS, |all, &j| table.and(all, mays[j]));
        let (cubes, said) = isop(table, (need, within), memo, most)?;
        if out.len() + cubes.len() > most {
            return None;
        }
        for &j in &round {
            covered[j] = table.or(covered[j], said);
            open[j] = table.without(open[j], said);
        }
        let set = Values::from_parts(cuts.to_vec(), (0..parts).map(|j| round.contains(&j)).collect());
        if set.is_all() {
            out.extend(cubes.iter().cloned());
            continue;
        }
        let set = Rc::new(set);
        out.extend(cubes.iter().map(|rest| Some(Rc::new(Literal { var, set: set.clone(), rest: rest.clone() }))));
    }
    table.steps.up();
    let found = (Rc::new(out), table.test(var, &cuts, &covered));
    memo.insert((must, may), found.clone());
    Some(found)
}

#[cfg(test)]
mod tests;
