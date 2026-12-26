# Tacet beside OxiDD

What each library is faster at, on the same work with the same answers, and why.

[OxiDD](https://github.com/OxiDD/oxidd) is a framework for decision diagrams in Rust. A *manager* holds all of its diagrams in
one store, remembers past results, and can split one operation over several threads. In Tacet each diagram is a value of its
own, and an operation remembers nothing once it ends.

| Choose Tacet for | Choose OxiDD for |
| :--- | :--- |
| Whole numbers, above all large ones | True-or-false variables |
| Questions that build nothing, such as whether two conditions meet, without code of your own | Building many or large diagrams |
| Diagrams you clone, send and drop with no manager to size | Related questions, many asked more than once |
| Conditions written back as clauses | One operation over several cores, more kinds of diagram, and a choice of variable order |

## Building diagrams

Median microseconds, both on one thread. OxiDD is asked fresh, its store and memory cleared off the clock, then asked the same
again. Tacet takes as long the second time.

| Work | Tacet | OxiDD | OxiDD again |
| :--- | ---: | ---: | ---: |
| Join the comparisons of 1,000 rules | 1,089 | 392 | 72 |
| Where any of 20 rules holds, numbers 0 to 15 | 299 | 225 | 1 |
| The same, numbers up to a million | 316 | 1,157 | 2 |
| 6 queens | 1,114 | 222 | 21 |
| 8 queens | 11,550 | 4,290 | 128 |
| 60 clauses of 3 of 24 variables | 7,145 | 2,111 | 10 |
| One AND of two diagrams of 16,383 tests | 2,518 | 1,329 | under 1 |
| Forget 4 of 32 variables | 10,485 | 6,299 | 1 |

OxiDD builds true-or-false diagrams 1.6 to 5 times faster. A new node goes into a store that is already there, while Tacet
makes each answer a compact value of its own.

In OxiDD a number is one variable for each bit, the highest first. So the row up to a million is 801 tests in Tacet and 17,656
in OxiDD, where the row above it is 1,145 and 3,633. That row compares ranges with bits, not one library's craft with
the other's.

"Again" is OxiDD's best case and "fresh" its worst. A program that asks related questions lies between.

## Asking without building

| Work | Tacet | OxiDD | OxiDD, by hand |
| :--- | ---: | ---: | ---: |
| Whether 44,850 pairs of rules meet | 5,197 | 18,599 | 4,160 |
| 1,000 rules at 100 states | 4,306 | 13,534 | 1,945 |

OxiDD's own operations are `apply_exists` over every variable for the first and `eval` for the second. `eval` copies the whole
state for each question. *By hand* follows OxiDD's nodes in a few lines, and is the fastest of the three. The walk for pairs
remembers nothing, so on large diagrams it can take exponentially long. Tacet's `meets` does remember, and stops at a
[limit](LIMITS.md).

## Threads

499,500 pairs of rules, split over threads that share one OxiDD manager:

| Threads | Tacet | OxiDD | OxiDD, by hand |
| ---: | ---: | ---: | ---: |
| 1 | 80,177 | 189,976 | 46,487 |
| 2 | 28,642 | 110,634 | 23,711 |
| 4 | 14,641 | 58,718 | 12,813 |
| 8 | 11,399 | 44,220 | 9,212 |

All three gain from more threads. OxiDD takes its manager's lock once for each thread, as taking it for each question kept
the threads waiting.

One operation on 8 of OxiDD's workers, which Tacet cannot do:

| Work | Tacet | 1 worker | 8 workers |
| :--- | ---: | ---: | ---: |
| One AND of two diagrams of 131,071 tests | 39,326 | 23,517 | 19,600 |
| One AND of two diagrams of 1,048,575 tests | 549,628 | 340,139 | 189,991 |
| Forget 4 of 32 variables | 10,707 | 5,021 | 6,524 |

Workers clearly pay off at a million tests. On small work they made OxiDD several times slower, so the other tables use one.

## How it was measured

OxiDD 0.13.0 beside Tacet's next version, on 2026-12-26: Windows, i9-13900KF shared with other work, eight fast cores, Rust
1.95, link-time optimisation. Each figure is a median of 9 runs, and the middle of three such programs. Between them most ratios
moved by less than a quarter; *60 clauses* ran from 2.2 to 4.3, *forget 4* on one worker from 1.0 to 2.2, and the one-thread
row of the pairs by more than twice.

What was done so that neither is held back:

- **OxiDD's best setup of those tried.** Plain diagrams beat those with complemented edges, and its default node store beat the
  one with pointers. Each figure is the best of four sizes of cache.
- **The work is written once** and runs on both. Diagrams are made ready, and answers dropped, off the clock.
- **The answers are held to be the same.** Each answer is compared at 2,000 states. On true-or-false variables both must hold
  a diagram of the same number of tests, as there is only one. A test compares every state of a smaller case.
- **What OxiDD leaves behind is cleared off the clock.** Tacet frees what it no longer needs on it.
- **The two large ANDs and *forget 4* have a bad order of variables on purpose**, the same for both, to be large at all.

The rules and clauses are made up. Your own work may differ, so try it on both.

```sh
cd compare
cargo test --release
cargo run --release
```

Another version of OxiDD, more of its options, or a better way to ask it are welcome: see
[CONTRIBUTING](../CONTRIBUTING.md).
