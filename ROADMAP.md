# Roadmap

**Status:** partly built, 2026-12-25. What is left before the repository is opened, and what may come after.

## Before opening

- The owner's review of the history and settings, and a private way to report a security issue
  ([the steps](RELEASING.md#before-the-repository-is-opened)).
- The users moved to 0.2 and their own tests run on it.

## After

- **One store of nodes for many diagrams.** Each diagram owns its nodes today, and an operation forgets its work when it
  ends. A program that asks thousands of related questions would gain from a store that keeps both, as a cover already
  does within itself. It is the largest gain left: joining a small condition to a large diagram copies the large one.
- **Faster covers.** A cover is the slowest operation, and 0.2 left it as it was.
- **A comparison with a binary decision diagram library** on work both can do.
- **1.0**, once two users have run a version for a while without needing a change to the interface.
