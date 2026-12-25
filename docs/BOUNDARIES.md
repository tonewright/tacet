# What belongs in Tacet

**Status:** built, 2026-12-25. What the library owns, what its users own, and when something moves between them.

| Subject | Owner |
| :--- | :--- |
| Terms, clauses and their algebra | `tacet`: `Condition` |
| Meanings and functions of variables | `tacet`: `Diagram`, `Values`, `Rows`, `Reach`, `Union`, `Together` |
| Bounding the work | `tacet`: `limited` |
| Hashing keys nobody chooses to collide | `fx-hash` |
| How a condition is written in some language, and reading it | each user |
| What a variable's name stands for, its first value and the values it can take | each user |
| Files, settings, logs, time and threads | each user |

Something belongs here when both hold:

- Two users that do not depend on each other need it today.
- It is true of any condition over any named numbers.

What one user needs stays with that user, and a crate leaves once one user is left.

## Why a repository of its own

Clef and Stave, two private projects, rest on the same conditions, and neither needs the other for them. A type of one
commit is another type than the next commit's, so what they share changes seldom and they pin the same commit.
