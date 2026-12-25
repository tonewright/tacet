# Stored form

**Status:** built, 2026-12-25. How conditions, diagrams and rows are written with the `serde` feature, and what reading refuses.

## A condition

In a form people read, such as JSON, a condition is its clauses, an OR of ANDs:

```rust
use tacet::{Compare, Condition};

let json = r#"{"clauses":[[{"variable":"hat","compare":"Eq","value":1}]]}"#;
let hat = Condition::term("hat", Compare::Eq, 1);
assert_eq!(serde_json::to_string(&hat).unwrap(), json);
assert_eq!(serde_json::from_str::<Condition>(json).unwrap(), hat);
```

`compare` is `Eq`, `Ne`, `Lt`, `Le`, `Gt` or `Ge`. A condition held by its meaning is written with a range as `Ge` and
`Lt`, and reads back as clauses that mean the same.

In a form no person reads, such as postcard, it is written as it is held, its clauses or its meaning, and reads back held
the same way.

## A diagram

A list of nodes, the same in every form. A node comes after every node it leads to, and the last is the first test:

```rust
use tacet::{Compare, Diagram};

let hat = Diagram::compare("hat", Compare::Eq, 1);
let json = r#"[{"Leaf":false},{"Leaf":true},{"Test":["hat",[1,2],[0,1,0]]}]"#;
assert_eq!(serde_json::to_string(&hat).unwrap(), json);
```

A `Test` has a variable, the *cuts* between its ranges, and for each range the place in the list of the node it leads to.
Here `hat` below 1 leads to node 0, from 1 up to 2 to node 1, and from 2 on to node 0.

Reading refuses:

- an empty list, or a test that leads to itself or a later node;
- cuts that are missing, out of order, or outside what an `i32` can tell apart;
- a number of ranges other than one more than the cuts;
- a test of a variable that does not sort before those under it.

Names are read in lower case. Nodes that repeat another are joined, so what is read equals the diagram of the same
meaning.

## Rows

A list of pairs, a condition and its value. Reading refuses two rows with different values that hold at one state.

## What stays the same

A later version reads what an earlier one wrote, or its [changelog](../CHANGELOG.md) says that it does not. The `Hash` of
a value and its `Debug` text are not part of the format: never store them.
