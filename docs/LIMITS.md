# Conditions you did not write

**Status:** built, 2026-12-25. What untrusted conditions can cost, what `limited` bounds, and what stays the caller's.

A diagram can double in size with each term. A few lines of text can ask for one that no machine can hold.

## Bound the work

```rust
use tacet::{limited, Condition, Compare};

let clauses = vec![vec![]; 3];
let condition = Condition::from_clauses(clauses);
let Some(always) = limited(1 << 20, || condition.is_always()) else {
    panic!("too large to work out: refuse it");
};
assert!(always);
```

`limited(steps, work)` answers `None` once one operation in `work` takes more than `steps` steps, or tests more than 512
variables one after another. A step is one part of the answer looked at. Steps are counted, never timed, so the same work
gives up at the same point on every machine and with any number of threads.

| | |
| :--- | :--- |
| What a limit is on | each operation, such as one `and`: bound how many you do as well |
| Which thread | the one that called `limited`; hand `Limit::here()` to a helper, which works under it with `Limit::over` |
| Your own loops | count them, and call `give_up` past your count |
| A limit inside a limit | the smaller holds |
| How it ends | by unwinding without the panic hook, so it needs a build that unwinds, not `panic = "abort"`; a value being changed is left half changed |

A later version may need fewer steps for the same work, so do not store where a limit fell.

## Bound the rest yourself

| Risk | What to do |
| :--- | :--- |
| Every distinct variable name is kept until the process ends | Bound how many names you accept, and never make them without end |
| Listing every path (`paths`, `cubes`) can take exponentially longer than the diagram | Ask `cubes_within` first, or run it under `limited` |
| Joining clauses compares each to the others, up to 4,096 of them, outside the step count | Bound the clauses you accept, or work on `meaning()` alone |
| Without a limit, a diagram that tests many variables on one path can overflow the stack | Work under `limited`, or bound the variables: on a 2 MiB stack a release build stood 1,400 in every operation tried, and a debug build 500 |

## Reading stored data

With the `serde` feature, what is read is checked, and anything that is not a well-formed diagram is refused
([the format](FORMAT.md)). Checking does not bound size: limit the bytes you read.
