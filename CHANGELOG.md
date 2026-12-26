# Changelog

What a user of the library notices in each version, newest first.

## 0.2.1

No answer changed, and `limited` counts the same steps.

- Joining diagrams is up to 1.3 times faster, and asking whether two meet about 1.5 times. A program that spends little of
  its time on either gains nothing. See [the record](docs/BENCHMARKS.md).
- A diagram of two leaves, as every condition is, takes one heap request less.
- [Tacet beside OxiDD](docs/OXIDD.md): what each is faster at.

## 0.2.0

**Tacet is under the MIT licence.** It was under GPL-3.0-or-later.

No answer changed: conditions, clauses and their order, covers, digests and stored forms are those of 0.1. No call was
removed.

- Forgetting variables, joining and negating clauses, `Rows::within`, `and` and `or` are several times faster on large
  conditions, and a small diagram takes two heap requests in place of six. See [the record](docs/BENCHMARKS.md).
- A short condition applied again to a diagram that already has it gives the same diagram back without building it.
- `bind` does one join for each different answer, not for each leaf. One input of a real program takes less than half the
  processor time for these two.
- Asking at a state that lacks several names looks through its names once, not once for each.
- A clone of a condition shares its clauses.
- **Reading a diagram refuses a cut outside what an `i32` can tell apart.** Such a diagram was accepted, and did not equal
  the one of the same meaning. Tacet never wrote one.
- `limited` mostly counts fewer steps for `and`, `or`, `select` and `bind`, so work that was given up may now finish. It
  counts the whole of `exists`, which it counted part by part, and the clauses written from a meaning, which it did not
  count: such work may now be given up.
- `Term` can be hashed.
- Every public item says what it does in plain words, with examples that are tested.

## 0.1.0

- Conditions, diagrams, rows, reach and the hasher, standing alone. Work past a number of steps is given up, and a
  condition, a diagram and rows can be stored.
