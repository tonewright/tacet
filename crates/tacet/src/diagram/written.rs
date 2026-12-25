// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::hash::Hash;

use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::build::Builder;
use super::{folded, Diagram, Var, View};

#[cfg(test)]
mod tests;

#[derive(Serialize)]
enum Out<'a, T> {
    Leaf(&'a T),
    Test(&'a str, &'a [i64], &'a [u32]),
}

#[derive(Deserialize)]
enum In<T> {
    Leaf(T),
    Test(String, Vec<i64>, Vec<u32>),
}

struct Nodes<'a, T>(&'a Diagram<T>);

impl<T: Serialize> Serialize for Nodes<'_, T> {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        let from = self.0.src();
        out.collect_seq((0..from.len()).map(|at| match from.node(at) {
            View::Leaf(leaf) => Out::Leaf(leaf),
            View::Test { var, cuts, kids } => Out::Test(var.0, cuts, kids),
        }))
    }
}

/// Written as a newtype `Diagram` of its nodes, each after those it leads to and the root last.
impl<T: Serialize> Serialize for Diagram<T> {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_newtype_struct("Diagram", &Nodes(self))
    }
}

#[derive(Deserialize)]
#[serde(rename = "Diagram")]
struct Read<T>(Vec<In<T>>);

/// Read back the same diagram; refused where the nodes are not one as it is written.
impl<'de, T: Deserialize<'de> + Clone + Eq + Hash> Deserialize<'de> for Diagram<T> {
    fn deserialize<D: Deserializer<'de>>(read: D) -> Result<Self, D::Error> {
        made(Read::deserialize(read)?.0).ok_or_else(|| D::Error::custom("no diagram"))
    }
}

fn made<T: Clone + Eq + Hash>(nodes: Vec<In<T>>) -> Option<Diagram<T>> {
    let mut out = Builder::new();
    let mut had: Vec<(u32, Option<Var>)> = Vec::with_capacity(nodes.len());
    for node in nodes {
        had.push(match node {
            In::Leaf(leaf) => (out.leaf(leaf), None),
            In::Test(name, cuts, kids) => {
                let var = folded(&name);
                let to: Vec<(u32, Option<Var>)> = kids.iter().map(|&kid| had.get(kid as usize).copied()).collect::<Option<_>>()?;
                let held = cuts.iter().all(|&cut| cut > i64::from(i32::MIN) && cut <= i64::from(i32::MAX));
                let ordered = held && cuts.windows(2).all(|two| two[0] < two[1]) && to.iter().all(|(_, under)| under.is_none_or(|under| var < under));
                if cuts.is_empty() || kids.len() != cuts.len() + 1 || !ordered {
                    return None;
                }
                (out.test(var, &cuts, &to.iter().map(|(at, _)| *at).collect::<Vec<_>>()), Some(var))
            }
        });
    }
    let (root, _) = had.last()?;
    Some(out.finish(*root))
}
