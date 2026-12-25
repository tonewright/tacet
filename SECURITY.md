# Reporting a security issue

**Status:** built, 2026-12-25. How to report one, and what counts. It covers the latest version and `main`.

Use **Report a vulnerability** under the repository's **Security** tab. While the repository is private, or if that button
is not there, tell an owner of the Tonewright organisation through the contact you already have. Do not open an issue or a
pull request about it.

Send the commit, the platform, the features you build with, what happens, and the smallest condition that shows it. Leave
out private data. An owner confirms it, fixes it with a test, tells known users, then writes it up. No time is promised.

| Counts | Does not |
| :--- | :--- |
| A wrong answer | Work without a limit that takes too long or too much memory |
| A panic or an endless loop under `limited`, or while reading stored data | A stack overflow without a limit |
| A stored diagram that is accepted but malformed | Memory kept for each distinct name |

The right-hand column is known and has an answer: [Limits](docs/LIMITS.md).
