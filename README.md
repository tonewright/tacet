# Tacet

**Status:** built, 2026-12-24. Private, and its interface may still change with its first users.

Conditions over named whole numbers, and functions of them: `hat == 1 and coat != 0`, and what holds where. In a score,
*tacet* tells a player to stay silent; a condition says when a part does.

A condition's meaning is held as one canonical decision diagram, so two that hold at the same states are equal however
they were written, and whether two ever meet is a walk, not a search.

```rust
use tacet::{Compare, Condition};

let hat = |compare, value| Condition::term("hat", compare, value);
let either = hat(Compare::Lt, 2).or(&hat(Compare::Gt, 2));
assert_eq!(either, hat(Compare::Ne, 2));
```

A condition of a few lines can still be too large to work out. `limited(steps, work)` ends the work past a number of
steps, counted and never timed, so it ends alike on every machine.

| Crate | Holds |
| :--- | :--- |
| `tacet` | `Condition`, `Diagram`, `Rows`, `Reach`, `limited` |
| `fx-hash` | the hasher and the maps they are kept by |

| Feature of `tacet` | Adds |
| :--- | :--- |
| `serde` | a condition written and read as its clauses |
| `ts` | its TypeScript types, through ts-rs |

Neither is on by default. [CLAUDE.md](CLAUDE.md) has the rules and [CONTRIBUTING.md](CONTRIBUTING.md) the checks.

## Licence

[GPL-3.0-or-later](LICENSE).
