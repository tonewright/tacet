# Working in Tacet

The rules of this repository, for people and agents alike.

Tacet holds conditions over named whole numbers and the functions of them. Search [the index](DECISIONS.md) for a subject
and read its document before changing it. [What belongs here](docs/BOUNDARIES.md) comes before anything new, and a new
crate is the owner's to decide.

## Rules

- **Exact, or refused.** An answer is right at every state. What would cost too much says so and is the caller's to give
  up on; nothing is approximated in silence.
- **The same question gives the same answer** on every machine and at any number of threads. No clock, and no map's
  order, reaches one.
- **No effects.** No file, setting, environment or log.
- **Its users pin it by commit, and all of them the same one**, since a type of one commit is another type than the next
  commit's. A change is worth moving all of them for, and what it breaks is named in its commit.
- **One subject, one implementation.** Find the existing one first.
- **Small.** A crate holds at most 5,000 lines of code, its tests aside, and a file at most 500, tests included. No
  module cycles. Few abstractions: the plain thing until the second example.
- **Comments are for the public API**: what an item does, never its signature again, with an example where a name does not
  say enough. Private code and tests carry none, but for a hazard the code cannot state.
- **Every test earns its place**: one a claim, named as the claim. None asserts a time it measured.
- **The docs are for somebody who has not read the code.** Each fact has one home and the others link to it. A document
  that shows code has it tested.
- **Words**: plain, short, present tense. **Never run `cargo fmt`**: the code is hand-formatted.
- **Dependencies are few and named once**, in the root manifest. Everything a reader of conditions does not need is a
  feature, off by default.

`cargo test --manifest-path tools/checks/Cargo.toml` holds the crates' order, the sizes, the licence headers and the
docs' length, links and index, with [Metronome](https://github.com/tonewright/metronome).

## Working

One whole change at a time, with its tests and docs, its checks and commit as [CONTRIBUTING](CONTRIBUTING.md) says. A
substantial one is reviewed by somebody who did not write it, and its commit names only the reviews that took place. A
change of speed is measured beside the old code by `tools/history.py` and in a user, over real work, and its commit gives
both. Nothing is pushed and nothing made public without the owner's word.
