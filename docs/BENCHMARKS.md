# Benchmark record

Timings kept for comparison, newest first. [Performance](PERFORMANCE.md) says how to take them.

## Faster joins, after 0.2

What [a comparison with OxiDD](OXIDD.md) showed to be slow, beside 0.2 (`174d99b`). Each ratio is the least of three runs, and
all of 200,000 random pairs answered alike.

| Work | Before / after |
| :--- | ---: |
| Whether two wide diagrams meet | 1.55× |
| And of a term and 1,022 tests | 1.31× |
| 60 conditions met in pairs | 1.30× |
| Meaning of 120 clauses | 1.27× |
| Not of a term | 1.21× |
| 30 rows within a condition | 1.20× |
| And of 40 and 40 terms | 1.17× |
| And of two terms | 1.11× |
| Or of two wide diagrams | 1.11× |
| Select by a wide diagram | 1.11× |
| Union of 120 | 1.11× |

The other rows did not change by more than the machine's noise. In Clef, over real input, no change could be told
from noise: joins are a small part of what is left there. Its answers were the same for 928 inputs, asked three ways.

- **Two leaves are held in place**, one heap request less for each condition.
- **A join's index of nodes takes room for the larger side at once** when it first grows, in place of doubling up to it.
- **A step where only one side tests the variable** merges no lists of cuts.
- **A copied node keeps its variable and cuts** without looking them up again, and is not reduced again.

Tried and left out: copying a whole diagram in one piece where the other side lies above it. It made queens about 5%
faster and needed a second way to look for nodes.

## Less copying, before 0.2 was released

The next change beside commit `c6f0bdc`, taken as below. Each ratio is the least of three runs. The answers of 200,000 random
pairs, and of a real program's whole sample, were the same.

| Work | Before / after |
| :--- | ---: |
| A condition applied again to 1,022 tests | 533× |
| 3,000 leaves bound to two answers | 74× |
| Asked at a state without its names | 2.0× |
| Select by a wide diagram | 1.35× |
| One term | 1.31× |
| 30 rows within a condition | 1.12× |
| 64 regions | 1.12× |
| And of two terms | 1.07× |

The rest is as it was, give or take 6%, but for *asked at a state*, whose three runs were 0.89×, 0.98× and 0.94×.

In a private evaluator, counting each operation over its sample showed where these came from: a third of its joins gave
back one of their own inputs, and three bindings of 73,729 leaves to two answers took a tenth or more of all its time in
Tacet. Least processor time of 7 alternating runs, in billions of cycles:

| Input | Before | After | Change |
| :--- | ---: | ---: | ---: |
| 1 | 9.73 | 9.30 | −4% |
| 2 | 4.70 | 2.20 | −53% |
| the other 38 together | 4.05 | 4.01 | none |

Tried and left out: looking further than 8 steps for an unchanged answer, which found nothing more that could be measured
and slowed joins whose answer is new, and a flat table in place of a hash map for small joins, which saved nothing and slowed `meets`.

## 0.2 beside 0.1

Commit `764c544` is 0.1. Medians of 15 alternating batches of 4 ms by `python tools/history.py`, on a Windows
i9-13900KF shared with other work, Rust 1.95. Of three runs this is the one where work that did not change moved least; it
also shows the smallest gains. The program first checked 200,000 random pairs of conditions: both
versions gave the same clauses, in the same order, the same diagrams and the same covers.

| Work | 0.1 (µs) | 0.2 (µs) | 0.1 / 0.2 |
| :--- | ---: | ---: | ---: |
| One term | 0.98 | 0.67 | 1.46× |
| And of two terms | 1.03 | 0.84 | 1.23× |
| Not of a term | 0.34 | 0.19 | 1.75× |
| 1,000 terms on each of 8 threads | 2,109 | 1,489 | 1.42× |
| And of 40 and 40 terms | 17.91 | 10.99 | 1.63× |
| And of a term and 1,022 tests | 184 | 61.88 | 2.97× |
| Or of two wide diagrams | 38.00 | 7.77 | 4.89× |
| Whether two wide diagrams meet | 0.22 | 0.22 | 1.02× |
| Select by a wide diagram | 265 | 278 | 0.95× |
| Meaning of 120 clauses | 2,234 | 2,107 | 1.06× |
| Union of 120 | 1,468 | 1,727 | 0.85× |
| First holding of 4 rows | 4.81 | 4.38 | 1.10× |
| First holding of 12 rows | 24.25 | 18.23 | 1.33× |
| First holding of 100 rows | 462 | 381 | 1.21× |
| Forgetting 4 of 16 variables | 5,275 | 67.81 | 77.79× |
| Forgetting 1 of 120 variables | 2,280 | 25.34 | 90.00× |
| One variable fixed | 24.97 | 18.20 | 1.37× |
| 64 leaves bound | 881 | 697 | 1.26× |
| 64 regions | 101 | 110 | 0.92× |
| Cover of 8 pairs | 1,925 | 1,876 | 1.03× |
| A cover read back | 52.09 | 45.72 | 1.14× |
| Cover of 60 clauses | 1,237 | 1,244 | 0.99× |
| 60 conditions met in pairs | 635 | 621 | 1.02× |
| Whether a reach meets it | 11.60 | 6.19 | 1.87× |
| Asked at a state | 0.74 | 0.74 | 0.99× |
| Asked at a state without its names | 6.71 | 6.58 | 1.02× |
| Clauses of 20 and 20 joined | 922 | 150 | 6.15× |
| Clauses of 20 or 20 | 51.38 | 18.97 | 2.71× |
| Clauses of not 20 | 1,632 | 269 | 6.08× |
| A condition of 20 clauses cloned | 3.40 | 0.17 | 19.76× |
| 30 rows within a condition | 1,169 | 4.16 | 281.35× |

A ratio within about 10% of 1 is the machine's noise: work whose code did not change moved that much. *Union of 120* may be
slower by a little more than that.

### In a whole program

Clef, a private evaluator that spends about a quarter of its time in Tacet, answered a sample of real inputs three ways with each
version. Every answer was the same byte for byte. Its three heaviest inputs, least processor time of 9 to 15
alternating runs, in billions of cycles:

| Input | 0.1 | 0.2 | Change |
| :--- | ---: | ---: | ---: |
| 1 | 10.65 | 10.62 | none |
| 2 | 8.25 | 7.38 | −11% |
| 3 | 2.22 | 2.20 | none |

The large ratios above are for work this program seldom does.

### Tried and left out

- **Binding leaves and choosing among many rows by halves**, so that no step joins one to all the rest. It made made-up
  work about twice as fast and input 2 above 25% slower. It also joins rows the answer never needs: 24 rows that all give
  the default took 19.6 s in place of 0.1 ms.
- **Joining clauses by halves** when a meaning is worked out, for the same reason: a first clause that covers the rest no
  longer cut the work short. A test holds both.
- **A digest that hashes a node as one word** saved nothing that could be measured and changed every digest, which a user
  compares two versions by.
