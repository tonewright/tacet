# Reporting a security issue

This covers the latest version and `main`.

Use **Report a vulnerability** under the repository's [Security](https://github.com/tonewright/tacet/security) tab. If that
button is not there, [ask for a private contact](https://github.com/tonewright/tacet/issues/new?template=issue.yml&title=Private%20contact%20request). That
request and your name can be seen by everybody who can read the repository, so share nothing
about the issue until you have an answer. Do not open any other issue or a pull request about it.
In the issue form, choose **Other** and write only “Please provide a private way to contact a maintainer.”

Send the commit, the platform, the features you build with, what happens, and the smallest condition that shows it. Leave
out private data. An owner confirms it, fixes it with a test, tells known users, then writes it up. No time is promised.

| Counts | Does not |
| :--- | :--- |
| A wrong answer | Work without a limit that takes too long or too much memory |
| A panic or an endless loop under `limited`, or while reading stored data | A stack overflow without a limit |
| A stored diagram that is accepted but malformed | Memory kept for each distinct name |

The right-hand column is known and has an answer: [Limits](docs/LIMITS.md).
