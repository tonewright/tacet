# What an operation costs

What each operation costs, how to keep a program fast, and how to measure a change.

A diagram's *size* is how many tests it holds (`Diagram::size`). Most costs grow with it.

| Operation | Cost |
| :--- | :--- |
| `Diagram::clone`, `Condition::clone` | a pointer |
| `==` on diagrams | a digest compared; all of both only where the digests are equal and the two were built apart |
| `is_always`, `is_never`, `constant` | a look at the first node |
| `at` | one test for each variable on the way down |
| `at_state`, `holds` | the same, and a lookup in the state for each |
| `not`, `map`, `fixed`, `exists` of a few variables | about one step for each node |
| `bind` | a `map`, then about one `select` for each different answer |
| `meets` | at worst the product of both sizes; it stops at the first state found, and allocates next to nothing |
| `and`, `or`, `select`, `apply` | at worst the product of the sizes, in practice near their sum |
| `cover` | the slowest: several steps for each node, each a small operation of its own |
| `paths`, `cubes` | as many as there are paths, which can be exponentially more than nodes |
| `Condition::and`, `or`, `not` | clauses compared to each other, up to 4,096 |

## Keep it fast

- **Ask, do not build.** `a.meets(&b)` is far cheaper than `!a.and(&b).is_never()`. `Reach::never` and `holds_within` ask
  about a set of values without building it.
- **Gather many with `Union`**, not with `or` in a loop. For many pairs, use `Together`.
- **Use `and`, `or` and `select` where they say what you mean.** They stop as soon as one side decides the answer, and
  applying a short condition again to a diagram that has it gives the same diagram back without building it.
  `apply` asks your function about every pair of leaves.
- **Ask with `at`** where you have an array or a hash map. `at_state` looks through every name once for the first
  that is not in the state, and for each such name where the state has one with a capital letter.
- **Give names that belong together one prefix.** Variables are tested in name order, and a diagram stays small when those
  that decide each other are close.
- **Work on meanings** where the clauses do not matter: `condition.meaning()` skips keeping clauses short.

## Threads

Everything is a plain value and can be used from any thread. Nothing is shared but the table of names, which a thread asks
only about a name it has not met. Each thread keeps up to eight sets of working memory for its next operations.

## Measure

| Command | Says |
| :--- | :--- |
| `cargo bench --locked -p tacet --bench diagrams` | the time of each piece of work, on this tree |
| `cargo bench --locked -p tacet --bench allocations` | its heap requests, total and peak bytes, the same on every machine but for the threaded row |
| `python tools/history.py --runs 3` | this tree beside 0.1, or beside `--baseline <commit>`, in one program |

`cargo run --release` in [compare](../compare/src/main.rs) times Tacet beside [OxiDD](OXIDD.md), on work of its own.

The three above run [the same work](../crates/tacet/benches/work/mod.rs), made up and read from no file. `history.py` first
checks that both versions answer 200,000 random pairs alike, then times them in turn, so that a busy machine slows both.

Small pieces of work say where time goes, not what a change is worth. Time a change in a program that uses Tacet over real
input too, and write down both: [the record](BENCHMARKS.md) shows why.
