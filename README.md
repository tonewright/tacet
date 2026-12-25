# Tacet

**Status:** built, 2026-12-25. A Rust library for conditions over named whole numbers and the values they choose. Pre-1.0 and distributed through Git.

Tacet works with conditions such as `hat == 1 and coat != 0`. It tells you whether one holds, whether two mean the
same, whether they can ever hold together, and which value a list of conditions gives. In a score, *tacet* tells a
player to stay silent; a condition says when a part does.

```rust
use tacet::{Compare, Condition};

let day = |compare, value| Condition::term("day", compare, value);

// Written two ways, one meaning.
let midweek = day(Compare::Gt, 1).and(&day(Compare::Lt, 5));
let same = day(Compare::Eq, 2).or(&day(Compare::Eq, 3)).or(&day(Compare::Eq, 4));
assert_eq!(midweek, same);

// The two never hold together.
assert!(!midweek.meets(&day(Compare::Ge, 5)));

// Ask at a state. A variable the state leaves out is 0.
assert!(midweek.holds(&[("day".to_string(), 3)].into()));
```

It can do this because each meaning has exactly one *decision diagram*, a small graph of tests on the variables. Two
conditions are equal when their diagrams are, and whether two ever meet is a walk over both. The
[guide](docs/GUIDE.md) explains the idea in five minutes.

## Start here

Run `cargo run --locked --example workflows` with Rust 1.95 or later. The
[example](crates/tacet/examples/workflows.rs) asks at a state, compares two spellings, chooses a value, finds a
conflict, simplifies a condition and gives up on work that grows too large.

| Choose Tacet for | Choose something else for |
| :--- | :--- |
| Conditions on whole numbers: `==`, `!=`, `<`, `<=`, `>`, `>=` | True-or-false variables only, by the million: a binary decision diagram library such as [OxiDD](https://github.com/OxiDD/oxidd) or [biodivine-lib-bdd](https://github.com/sybila/biodivine-lib-bdd) |
| Exact answers about every state at once | One answer at one state: compare the numbers yourself |
| A few to a few hundred variables, tested in name order | Sums, products or one variable compared to another: an SMT solver |
| Diagrams that are plain values: clone, send, hash and compare them | One shared store of nodes that you manage |

## What you can do

| Task | API |
| :--- | :--- |
| Write a condition | `Condition::term`, `from_clauses`, `and`, `or`, `not` |
| Ask about it | `holds`, `is_always`, `is_never`, `meets`, `==` |
| Choose a value by the first condition that holds | `first_holding`, `Rows` |
| Fill in a known variable | `Diagram::fixed`, `Condition::pinned` |
| Forget a variable | `Diagram::exists`, `Condition::told_by` |
| Combine two functions at every state | `Diagram::apply`, `select`, `bind`, `map` |
| Write a meaning as few clauses, or only as exact as you need | `Condition::of`, `Condition::within`, `Diagram::cover` |
| Compare many conditions in pairs, or join many | `Together`, `Union` |
| Say which values a variable can take | `Values`, `Reach` |
| Give up on work that grows too large | `limited` |

| Crate | Holds |
| :--- | :--- |
| `tacet` | everything above |
| `fx-hash` | the fast hasher Tacet uses, and maps and sets that use it |

## Conditions from other people

A few lines of text can ask for a diagram too large for any machine. Put such work under a limit. It counts steps, never
time, so it gives up at the same point on every machine:

```rust
use tacet::{limited, Compare, Diagram};

let pair = |i: u32| Diagram::compare(&format!("a{i}"), Compare::Eq, 1).and(&Diagram::compare(&format!("b{i}"), Compare::Eq, 1));
let any = |pairs: u32| (0..pairs).fold(Diagram::never(), |any, i| any.or(&pair(i)));

assert!(limited(10_000, || any(4)).is_some());
assert!(limited(10_000, || any(40)).is_none());
```

[Limits](docs/LIMITS.md) says what this bounds and what it does not: read it before accepting conditions you did not
write.

## Speed

Medians of 15 alternating batches, 0.2 beside 0.1, on a shared Windows i9-13900KF with Rust 1.95. The answers of both were
equal. Of three runs this is the one where work that did not change moved least; the others showed larger gains.

| Work | 0.1 (µs) | 0.2 (µs) | 0.1 / 0.2 |
| :--- | ---: | ---: | ---: |
| Make one term | 0.98 | 0.67 | 1.46× |
| AND a term and a diagram of 1,022 tests | 184 | 61.88 | 2.97× |
| OR two wide diagrams | 38.00 | 7.77 | 4.89× |
| Ask whether two wide diagrams meet | 0.22 | 0.22 | 1.02× |
| Choose by the first of 100 rows | 462 | 381 | 1.21× |
| Forget 4 of 16 variables | 5,275 | 67.81 | 77.79× |
| AND two conditions of 20 clauses each | 922 | 150 | 6.15× |
| Cover a meaning of 60 clauses | 1,237 | 1,244 | 0.99× |
| Ask a diagram at a state | 0.74 | 0.74 | 0.99× |

[Performance](docs/PERFORMANCE.md) says what each operation costs and how to measure your own. The
[record](docs/BENCHMARKS.md) has every row, and what the change was worth in a whole program: between nothing and 11%.

## Add it to a project

Pin a reviewed commit. It is not on crates.io, where `tacet` and `fx-hash` are other people's crates.

```toml
[dependencies]
tacet = { git = "https://github.com/tonewright/tacet", rev = "<full commit SHA>" }
```

Every crate in one build must pin the same commit, as a type of one commit is another type than the next commit's.
Check with `cargo tree --locked -i tacet`.

| Feature | Adds |
| :--- | :--- |
| `serde` | reading and writing conditions, diagrams and rows: [the format](docs/FORMAT.md) |
| `ts` | TypeScript types for a condition, through ts-rs |

Neither is on by default. Tacet has no unsafe code, reads no file, clock or setting, and works on any platform Rust's
standard library does; Windows, Linux and macOS are tested.

## More

[Changelog](CHANGELOG.md) · [What belongs here](docs/BOUNDARIES.md) · [Contributing](CONTRIBUTING.md) ·
[Roadmap](ROADMAP.md) · [Security](SECURITY.md) · [Provenance](docs/PROVENANCE.md)

[GPL-3.0-or-later](LICENSE).
