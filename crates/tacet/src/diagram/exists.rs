// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use fx_hash::FxMap;

use crate::limit::Steps;

use super::{Diagram, Src, View};

impl Diagram<bool> {
    /// Where this holds for some value of every variable `forgotten` is true of, and says nothing of those variables:
    /// what the others alone can tell of it.
    pub fn exists(&self, forgotten: impl Fn(&str) -> bool) -> Self {
        struct Run<'a, F> {
            src: Src<'a, bool>,
            forgotten: F,
            done: FxMap<u32, Diagram<bool>>,
            steps: Steps,
        }
        impl<F: Fn(&str) -> bool> Run<'_, F> {
            fn go(&mut self, at: u32) -> Diagram<bool> {
                if let Some(known) = self.done.get(&at) {
                    return known.clone();
                }
                let out = match self.src.node(at) {
                    View::Leaf(held) => Diagram::leaf(*held),
                    View::Test { var, cuts, kids } => {
                        self.steps.down(kids.len());
                        let mut any = Diagram::never();
                        for (k, &kid) in kids.iter().enumerate() {
                            let below = self.go(kid);
                            if below.is_never() {
                                continue;
                            }
                            any = any.or(&match (self.forgotten)(var.0) {
                                true => below,
                                false => Diagram::within(var.0, &super::Values::from_parts(cuts.to_vec(), (0..kids.len()).map(|i| i == k).collect())).and(&below),
                            });
                        }
                        self.steps.up();
                        any
                    }
                };
                self.done.insert(at, out.clone());
                out
            }
        }
        if self.constant().is_some() {
            return self.clone();
        }
        Run { src: self.src(), forgotten, done: FxMap::default(), steps: Steps::begin() }.go(self.root())
    }
}
