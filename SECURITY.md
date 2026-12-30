# Reporting a security issue

This covers the latest version and `main`.

On the [Security page](https://github.com/tonewright/tacet/security), choose **Report a vulnerability**.
If the button is unavailable, follow
[Tonewright’s reporting instructions](https://github.com/tonewright/.github/blob/main/SECURITY.md) to request a private contact.
Keep the details out of issues and pull requests.

Send the commit, the platform, the features you build with, what happens, and the smallest condition that shows it. Leave
out private data. An owner confirms it, fixes it with a test, tells known users, then writes it up. No time is promised.

| Counts | Does not |
| :--- | :--- |
| A wrong answer | Work without a limit that takes too long or too much memory |
| A panic or an endless loop under `limited`, or while reading stored data | A stack overflow without a limit |
| A stored diagram that is accepted but malformed | Memory kept for each distinct name |

The right-hand column is known and has an answer: [Limits](docs/LIMITS.md).
