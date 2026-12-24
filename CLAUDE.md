# Working in Tacet

**Status:** built, 2026-12-24. The rules of this repository, for people and agents alike.

Tacet holds conditions over named whole numbers and the functions of them. Clef, which reads what a mod's inis do, and
Stave, which reads a mod's description, both rest on it, and neither needs the other for it.

## What belongs here

Only what is true of any condition over any named numbers. Before adding something, both must hold:

- Two of its users that do not depend on each other need the subject, today.
- It knows nothing of a mod, a game, an ini or a description, their words included.

How a condition is written in some language, what a name stands for and which numbers it can hold are its users'. A
crate leaves once one user is left. A new crate is the owner's to decide; nothing here is a `util` or a `common`.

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
- **Comments are for the public API**: what an item does, never its signature again. Private code and tests carry none,
  but for a hazard the code cannot state.
- **Every test earns its place**: one a claim, named as the claim. None asserts a time it measured.
- **Words**: plain, short, present tense. **Never run `cargo fmt`**: the code is hand-formatted.
- **Dependencies are few and named once**, in the root manifest. Everything a reader of conditions does not need is a
  feature, off by default.

`cargo test` holds the sizes, the licence headers and the docs' status, length and links.

## Working

One whole change at a time, with its tests and docs, its checks and commit as [CONTRIBUTING](CONTRIBUTING.md) says. A
substantial one is reviewed by somebody who did not write it, and its commit names only the reviews that took place. A
change of speed is measured in a user, over real work, and its commit gives both numbers. Nothing is pushed and nothing
made public without the owner's word.
