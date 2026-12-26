// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Whether joining diagrams gives one of them back, found without building the answer: about a third of the joins a
//! program asks for do. Each walk stops at the first state that says no and gives up after a few steps, so asking costs
//! little where the answer is new. Looking further found next to nothing more in a real program.

use super::build::zip;
use super::ops::{first, zip3};
use super::{Diagram, Src, View};

// A walk this short needs no record of where it has been.
const FEW: u32 = 8;

#[derive(Clone, Copy, PartialEq)]
struct Either {
    first: bool,
    second: bool,
}

const BOTH: Either = Either { first: true, second: true };
const NEITHER: Either = Either { first: false, second: false };

impl Either {
    fn of<'d, T>(self, a: &'d Diagram<T>, b: &'d Diagram<T>) -> Option<&'d Diagram<T>> {
        match self {
            Self { first: true, .. } => Some(a),
            Self { second: true, .. } => Some(b),
            _ => None,
        }
    }
}

pub(super) fn joined<'d>(a: &'d Diagram<bool>, b: &'d Diagram<bool>, ends: bool) -> Option<&'d Diagram<bool>> {
    struct Walk<'a> {
        a: Src<'a, bool>,
        b: Src<'a, bool>,
        ends: bool,
        is: Either,
        left: u32,
    }
    impl Walk<'_> {
        fn go(&mut self, i: u32, j: u32) {
            let (x, y) = (self.a.node(i), self.b.node(j));
            match (&x, &y) {
                (View::Leaf(x), View::Leaf(y)) => {
                    if x != y {
                        self.is.first &= **x == self.ends;
                        self.is.second &= **y == self.ends;
                    }
                    return;
                }
                (View::Leaf(x), _) => return if **x == self.ends { self.is.second = false } else { self.is.first = false },
                (_, View::Leaf(y)) => return if **y == self.ends { self.is.first = false } else { self.is.second = false },
                _ => {}
            }
            if self.left == 0 {
                self.is = NEITHER;
                return;
            }
            self.left -= 1;
            let Some(on) = first(x.var(), y.var()) else { unreachable!() };
            let own = ([i], [j]);
            let ((ca, ka), (cb, kb)) = (x.parted(on, &own.0), y.parted(on, &own.1));
            for (x, y) in zip(ca, cb).1 {
                self.go(ka[x], kb[y]);
                if self.is == NEITHER {
                    return;
                }
            }
        }
    }
    let mut walk = Walk { a: a.src(), b: b.src(), ends, is: BOTH, left: FEW };
    walk.go(a.root(), b.root());
    walk.is.of(a, b)
}

fn apart<T: PartialEq>(one: &Diagram<T>, other: &Diagram<T>) -> bool {
    one.constant().is_some_and(|leaf| other.leaves().size_hint().0 <= FEW as usize && other.leaves().all(|had| had != leaf))
}

pub(super) fn chosen<'d, C, T: PartialEq>(c: &Diagram<C>, side: &impl Fn(&C) -> bool, a: &'d Diagram<T>, b: &'d Diagram<T>) -> Option<&'d Diagram<T>> {
    struct Walk<'a, C, T, F> {
        c: Src<'a, C>,
        side: &'a F,
        a: Src<'a, T>,
        b: Src<'a, T>,
        is: Either,
        left: u32,
    }
    impl<C, T: PartialEq, F: Fn(&C) -> bool> Walk<'_, C, T, F> {
        fn go(&mut self, i: u32, j: u32, k: u32) {
            let (x, y, z) = (self.c.node(i), self.a.node(j), self.b.node(k));
            if let (View::Leaf(y), View::Leaf(z)) = (&y, &z) {
                if y == z {
                    return;
                }
            }
            if let View::Leaf(x) = x {
                // Where one side is taken, the other is the answer only if it is the same there.
                let taken = (self.side)(x);
                if !(if taken { self.is.second } else { self.is.first }) {
                    return;
                }
                if matches!(y, View::Leaf(_)) || matches!(z, View::Leaf(_)) {
                    match taken {
                        true => self.is.second = false,
                        false => self.is.first = false,
                    }
                    return;
                }
            }
            if self.left == 0 {
                self.is = NEITHER;
                return;
            }
            self.left -= 1;
            let Some(on) = first(first(x.var(), y.var()), z.var()) else { unreachable!() };
            let own = ([i], [j], [k]);
            let ((cc, kc), (ca, ka), (cb, kb)) = (x.parted(on, &own.0), y.parted(on, &own.1), z.parted(on, &own.2));
            for (x, y, z) in zip3(cc, ca, cb).1 {
                self.go(kc[x as usize], ka[y as usize], kb[z as usize]);
                if self.is == NEITHER {
                    return;
                }
            }
        }
    }
    // Each side is taken somewhere, so where one gives a leaf the other never does, neither is the answer.
    if apart(a, b) || apart(b, a) {
        return None;
    }
    let mut walk = Walk { c: c.src(), side, a: a.src(), b: b.src(), is: BOTH, left: FEW };
    walk.go(c.root(), a.root(), b.root());
    walk.is.of(a, b)
}
