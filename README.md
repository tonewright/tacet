<h1 align="center">Tacet</h1>

<p align="center">Find overlaps and gaps in rules over integers in Rust.</p>

<p align="center">
  <a href="https://github.com/tonewright/tacet/actions/workflows/check.yml"><img src="https://github.com/tonewright/tacet/actions/workflows/check.yml/badge.svg?branch=main&amp;event=push" alt="Check Tacet"></a>
  <a href="rust-toolchain.toml"><img src="https://img.shields.io/badge/Rust-1.95-d9c08a?labelColor=161920" alt="Rust 1.95"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-d9c08a?labelColor=161920" alt="MIT"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#choose-a-value-by-rules">Choose a value</a> ·
  <a href="#what-you-can-do">Tasks</a> ·
  <a href="docs/LIMITS.md">Limits</a> ·
  <a href="#performance">Performance</a> ·
  <a href="docs/GUIDE.md">Guide</a>
</p>

A new checkout is available to paying customers from version 5. The old checkout
runs on earlier versions. **Who gets neither?** Tacet finds the missing case by
comparing the two conditions across all possible states.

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

The rules never overlap. Customers on the free plan (`plan < 1`) lose access from version 5 onward.

## Install

Use Rust 1.95 or later and add Tacet to `Cargo.toml`. Install from Git because the
`tacet` package on crates.io belongs to another project.

```toml
[dependencies]
tacet = { git = "https://github.com/tonewright/tacet", tag = "v0.2.1" }
```

Both features are optional and off by default. Tacet uses no unsafe code.
Before 1.0, minor releases may change the API. See the [changelog](CHANGELOG.md) for upgrade notes.

| Feature | Adds |
| :--- | :--- |
| `serde` | reading and writing conditions, diagrams and rows ([the format](docs/FORMAT.md)) |
| `ts` | TypeScript types for a condition, through ts-rs |

## Choose a value by rules

The first matching rule sets the price. Members pay nothing. Everyone else pays
12 at weekends and 8 on weekdays. An omitted variable has the value `0`.

<details>
<summary><strong>Try it in Rust</strong> · Check the weekend price</summary>

The second assertion fixes `member` at 1. The price is then zero on every day.

```rust
use tacet::{first_holding, Compare, Condition};

let is = |name: &str, value| Condition::term(name, Compare::Eq, value);
let weekend = is("day", 6).or(&is("day", 7));

let price = first_holding([(is("member", 1).meaning(), 0), (weekend.meaning(), 12)], 8);

assert_eq!(*price.at_state(&[("day".to_string(), 6)].into()), 12);
assert_eq!(price.fixed("member", 1).constant(), Some(&0));
```

</details>

## Accept rules from other people

A short condition can take a large amount of work to simplify. Wrap the operation in
`limited` to give it a fixed step budget. The same input reaches the limit at the same
step on every machine.

<details>
<summary><strong>Bound the work</strong> · Compare four pairs with forty</summary>

With a budget of 10,000 steps, the smaller case finishes and the larger one stops.

```rust
use tacet::{limited, Compare, Condition};

let on = |name: String| Condition::term(name, Compare::Eq, 1);
let pair = |i: u32| on(format!("a{i}")).and(&on(format!("b{i}")));
let any = |pairs: u32| (0..pairs).fold(Condition::never(), |any, i| any.or(&pair(i))).meaning().size();

assert!(limited(10_000, || any(4)).is_some());
assert!(limited(10_000, || any(40)).is_none());
```

</details>

See [Limits](docs/LIMITS.md) for the operations covered by the budget.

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

Variable order affects diagram size. A diagram can double with each variable when related
names sort far apart. See [the naming guide](docs/GUIDE.md#a-diagram-is-what-it-means).

## Performance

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

## Project

The workspace also includes `fx-hash`, the hasher Tacet uses internally.

[Documentation](DECISIONS.md) · [Scope](docs/BOUNDARIES.md) · [Changelog](CHANGELOG.md) ·
[Roadmap](ROADMAP.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [MIT](LICENSE)
