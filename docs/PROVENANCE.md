# Where the code comes from

**Status:** record, 2026-12-25. The sources Tacet was made from, and their licences.

| Source | What was taken |
| :--- | :--- |
| Clef, a private project of the same owner, at `f151befe1299de4f89ec25cc46b20984ffac3cc5` | conditions, diagrams, reach and rows from `crates/conditions/logic`, and `crates/base/fx-hash`, with their tests. |
| Inlay, of the same owner, at `4090d39` | the shape of the coverage and history tools, the issue templates and the policies. |

`fx-hash` implements FxHash, the multiply-and-rotate hash known from Firefox and the Rust compiler, with its 64-bit
constant.

Both sources are under GPL-3.0-or-later, and so was Tacet up to commit `4843acb`. Their one author, who holds the copyright
of all of it, gives what is here under MIT.

Contributions are under the [MIT licence](../LICENSE). The tests make their own conditions; no user's data is included.
