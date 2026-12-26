# Tacet

[![Check Tacet](https://github.com/tonewright/tacet/actions/workflows/check.yml/badge.svg?branch=main&event=push)](https://github.com/tonewright/tacet/actions/workflows/check.yml)
[![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue)](LICENSE)
[![Rust 1.95 or later](https://img.shields.io/badge/rust-1.95%2B-orange)](Cargo.toml)

**Find the overlaps, gaps and dead rules in your conditions.**

Tacet is a Rust library for rules over whole numbers, such as `plan >= 1 and version >= 5`. It tells you whether two rules
can both apply, whether a case is left out, whether two spellings mean the same, and which value a list of rules gives.
Its answers are exact and cover every possible state, without trying them one by one.

```rust
use tacet::{Compare, Condition};

let is = |name: &str, compare, value| Condition::term(name, compare, value);

// Two rollout rules.
let new_checkout = is("plan", Compare::Ge, 1).and(&is("version", Compare::Ge, 5));
let old_checkout = is("version", Compare::Lt, 5);

// Nobody sees both.
assert!(!new_checkout.meets(&old_checkout));

// But somebody sees neither: the free plan, from version 5 on.
let neither = new_checkout.or(&old_checkout).not();
assert_eq!(neither, is("plan", Compare::Lt, 1).and(&is("version", Compare::Ge, 5)));
```

## Install

```sh
cargo add tacet --git https://github.com/tonewright/tacet
```

Tacet needs Rust 1.95 or later. It is installed from Git only: on crates.io, `tacet` is somebody else's crate. It has no
unsafe code and is tested on Windows, Linux and macOS.

| Feature | Adds |
| :--- | :--- |
| `serde` | reading and writing conditions, diagrams and rows ([the format](docs/FORMAT.md)) |
| `ts` | TypeScript types for a condition, through ts-rs |

Neither is on by default.

## Choose a value by rules

The first rule that holds gives the value. The result is a function of the variables, which you can ask, combine, or
narrow once a variable is known:

```rust
use tacet::{first_holding, Compare, Condition};

let is = |name: &str, value| Condition::term(name, Compare::Eq, value);
let weekend = is("day", 6).or(&is("day", 7));

// Members pay nothing, others 12 at the weekend and 8 on any other day.
let price = first_holding([(is("member", 1).meaning(), 0), (weekend.meaning(), 12)], 8);

assert_eq!(*price.at_state(&[("day".to_string(), 6)].into()), 12);
assert_eq!(price.fixed("member", 1).constant(), Some(&0));
```

A variable the state leaves out is `0`.

## Accept rules from other people

A few lines of text can ask for more work than any machine can do. Put a limit on it. The limit counts steps, not time, so
the same work is given up on every machine:

```rust
use tacet::{limited, Compare, Condition};

let on = |name: String| Condition::term(name, Compare::Eq, 1);
let pair = |i: u32| on(format!("a{i}")).and(&on(format!("b{i}")));
let any = |pairs: u32| (0..pairs).fold(Condition::never(), |any, i| any.or(&pair(i))).meaning().size();

assert!(limited(10_000, || any(4)).is_some());
assert!(limited(10_000, || any(40)).is_none());
```

[Limits](docs/LIMITS.md) says what this bounds and what it does not.

## What you can do

| Task | Start with |
| :--- | :--- |
| Write and join conditions | `Condition::term`, `and`, `or`, `not` |
| Ask whether one holds, always holds or never does | `holds`, `is_always`, `is_never` |
| Find a conflict, or two that mean the same | `meets`, `==` |
| Simplify a condition, given what can happen | `Condition::within`, `Reach` |
| Choose a value by rules | `first_holding`, `Rows` |
| Fill in a variable, or drop one | `Diagram::fixed`, `Diagram::exists` |
| Combine two functions at every state | `Diagram::apply`, `select`, `bind`, `map` |
| Compare or join many at once | `Together`, `Union` |

From a checkout, `cargo run --locked --example workflows` runs [six small examples](crates/tacet/examples/workflows.rs), and
`cargo doc --locked --no-deps --open` opens the API reference.

## How it works

Tacet turns each condition into a *decision diagram*, a small graph of tests on the variables. One meaning has exactly one
diagram, however it was written. So two conditions are equal when their diagrams are, and a conflict is found by walking
both at once. The [guide](docs/GUIDE.md) explains it in five minutes.

## When to use something else

| You need | Use |
| :--- | :--- |
| One variable compared to another, sums or products | an SMT solver such as [Z3](https://github.com/Z3Prover/z3) |
| Only true-or-false variables, and very many | a binary decision diagram library, such as [OxiDD](https://github.com/OxiDD/oxidd) or [biodivine-lib-bdd](https://github.com/sybila/biodivine-lib-bdd) |
| To check one rule at one state | plain Rust |

A diagram can double with each variable where names that belong together sort far apart. A few hundred variables are fine in
most programs; [the guide](docs/GUIDE.md#a-diagram-is-what-it-means) says how to name them.

## Speed

| Operation | Median time |
| :--- | ---: |
| Make a condition of one term | 0.4 µs |
| Ask whether two wide diagrams meet | 0.2 µs |
| Ask a diagram at a state | 0.8 µs |
| Choose by the first of 12 rows | 15 µs |
| AND a term and a diagram of 1,022 tests | 66 µs |
| Write a meaning of 60 clauses as few clauses | 1.2 ms |

One run of `cargo bench --locked -p tacet --bench diagrams` on Windows, i9-13900KF, Rust 1.95.
[Performance](docs/PERFORMANCE.md) says what each operation costs and how to keep a program fast, and
[the record](docs/BENCHMARKS.md) compares versions. [Beside OxiDD](docs/OXIDD.md), Tacet is faster on large whole numbers and
slower at building true-or-false diagrams.

## Stability

Tacet is at 0.2 and in use in its author's programs. The interface may still change in a minor version, and the
[changelog](CHANGELOG.md) says how to move.

This repository also holds `fx-hash`, the small fast hasher Tacet uses.

## Contributing

Bug reports, questions and fixes are welcome. Read [CONTRIBUTING](CONTRIBUTING.md) and
[what belongs here](docs/BOUNDARIES.md) before a larger change, and report a security issue [privately](SECURITY.md).
The [roadmap](ROADMAP.md) says what may come next.

## Licence

[MIT](LICENSE)
