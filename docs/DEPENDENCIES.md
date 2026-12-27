# Dependencies

Each dependency, what it saves, and the checks a new one passes.

| Crate | For | When it is built |
| :--- | :--- | :--- |
| `smallvec` | short lists kept in place: a small diagram is two heap requests in place of six | always |
| `serde` | the [stored form](FORMAT.md) | feature `serde` |
| `ts-rs` | TypeScript types | feature `ts` |
| `serde_json`, `postcard` | tests of the stored form | tests |
| `allocation-counter` | the heap requests a benchmark counts | benchmarks |

[deny.toml](../deny.toml) holds the licences, sources and duplicates allowed. One crate is built in two versions: `syn`,
as `ts-rs` is still on the older. The [fuzz target](../fuzz/Cargo.toml) has a lockfile and
[rules](../fuzz/deny.toml) of its own, for `libfuzzer-sys` alone. So has the [comparison](../compare/Cargo.toml), which pins
OxiDD to the version its [recorded timings](OXIDD.md) are of.

[The rules](../tools/checks/rules.rs) are checked by Metronome, under the GPL, from a workspace and lockfile of their own, so no
user of Tacet builds or ships it.

Before adding one, say in the commit what it saves. Then run
`cargo deny --locked --all-features check licenses advisories sources bans`.
