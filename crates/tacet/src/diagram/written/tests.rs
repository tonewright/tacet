// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{Compare, Diagram};

fn hat(value: i32) -> Diagram<bool> {
    Diagram::compare("Hat", Compare::Eq, value)
}

#[test]
fn a_diagram_is_read_back_as_the_one_written() {
    let coat = Diagram::compare("coat", Compare::Lt, 3);
    let many = hat(1).select(&Diagram::leaf(7), &coat.select(&Diagram::leaf(8), &Diagram::leaf(7)));
    for one in [Diagram::leaf(4), many] {
        let read: Diagram<i32> = postcard::from_bytes(&postcard::to_allocvec(&one).unwrap()).unwrap();
        assert_eq!(read, one);
        assert_eq!(read.map(|x| x + 1), one.map(|x| x + 1));
    }
}

#[test]
fn nodes_that_are_no_diagram_are_refused() {
    let read = |nodes: serde_json::Value| serde_json::from_value::<Diagram<bool>>(nodes).is_ok();
    let leaf = |of: bool| serde_json::json!({ "Leaf": of });
    let test = |name: &str, cuts: &[i64], kids: &[u32]| serde_json::json!({ "Test": [name, cuts, kids] });
    assert!(read(serde_json::json!([leaf(true), leaf(false), test("b", &[1], &[0, 1]), test("a", &[1, 2], &[0, 2, 1])])));
    for (nodes, why) in [
        (vec![], "none"),
        (vec![leaf(true), test("a", &[1], &[0, 1])], "a test of itself"),
        (vec![leaf(true), leaf(false), test("a", &[2, 1], &[0, 1, 0])], "cuts out of order"),
        (vec![leaf(true), leaf(false), test("a", &[1], &[0])], "a range that leads nowhere"),
        (vec![leaf(true), leaf(false), test("a", &[1 << 31], &[0, 1])], "a cut no value lies past"),
        (vec![leaf(true), leaf(false), test("a", &[1], &[0, 1]), test("b", &[1], &[0, 2])], "names out of order"),
    ] {
        assert!(!read(nodes.into()), "{why}");
    }
}
