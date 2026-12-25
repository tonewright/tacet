// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

#![no_main]

use std::collections::BTreeMap;

use libfuzzer_sys::fuzz_target;
use tacet::{limited, Compare, Condition, Diagram, Rows, Term};

const NAMES: [&str; 6] = ["Hat", "hat", "coat", "shoe", "GLOVE", "belt"];
const COMPARES: [Compare; 6] = [Compare::Eq, Compare::Ne, Compare::Lt, Compare::Le, Compare::Gt, Compare::Ge];

fn condition(bytes: &[u8]) -> Condition {
    let term = |two: &[u8]| Term { variable: NAMES[usize::from(two[0]) % 6].into(), compare: COMPARES[usize::from(two[0] / 6) % 6], value: value(two[1]) };
    Condition::from_clauses(bytes.chunks(8).map(|clause| clause.chunks_exact(2).map(term).collect()).collect())
}

fn value(byte: u8) -> i32 {
    match byte {
        254 => i32::MIN,
        255 => i32::MAX,
        _ => i32::from(byte % 7) - 2,
    }
}

fn read_back(bytes: &[u8]) {
    if let Ok(read) = postcard::from_bytes::<Diagram<bool>>(bytes) {
        assert_eq!(postcard::from_bytes::<Diagram<bool>>(&postcard::to_allocvec(&read).unwrap()).unwrap(), read);
        assert_eq!(read.not().not(), read);
        assert_eq!(Diagram::any_of(&read.cover(&Diagram::always())), read);
    }
    let _ = postcard::from_bytes::<Rows<u8>>(bytes);
}

fuzz_target!(|bytes: &[u8]| {
    let _ = limited(1 << 16, || read_back(bytes));
    let [state @ .., split] = bytes else { return };
    let Some((state, rest)) = state.split_at_checked(5) else { return };
    if rest.len() > 96 {
        return;
    }
    let (left, right) = rest.split_at(usize::from(*split) % (rest.len() + 1));
    let (a, b) = (condition(left), condition(right));
    let at: BTreeMap<String, i32> = ["hat", "coat", "shoe", "glove", "belt"].iter().zip(state).map(|(name, &byte)| (name.to_string(), value(byte))).collect();
    let _ = limited(1 << 16, || {
        let written = |c: &Condition| c.clauses().iter().any(|clause| clause.iter().all(|t| t.compare.holds(at[&t.variable.to_ascii_lowercase()], t.value)));
        let (x, y) = (written(&a), written(&b));
        for (one, holds) in [(a.clone(), x), (a.and(&b), x && y), (a.or(&b), x || y), (a.not(), !x), (Condition::of(a.meaning()), x)] {
            assert_eq!((written(&one), *one.meaning().at_state(&at)), (holds, holds));
        }
        let (p, q) = (a.meaning(), b.meaning());
        assert_eq!(&p.and(q), a.and(&b).meaning());
        assert_eq!(p.or(q).not(), p.not().and(&q.not()));
        assert_eq!(p.meets(q), !p.and(q).is_never());
        assert_eq!(p.exists(|name| name == "hat"), p.exists(|name| name == "hat").exists(|name| name == "hat"));
        assert!(p.and(&p.exists(|name| name == "hat").not()).is_never());
        let within = Diagram::any_of(&p.cover(q));
        assert_eq!(within.and(q), p.and(q));
    });
});
