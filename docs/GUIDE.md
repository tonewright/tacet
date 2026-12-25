# How Tacet works

**Status:** built, 2026-12-25. The ideas behind conditions and diagrams, for somebody about to use the library.

## States

A *state* gives each variable a number. Three rules hold everywhere:

- A variable is a whole number that fits an `i32`.
- A name is compared ignoring ASCII case: `Hat` and `hat` are one variable.
- A variable the state leaves out is `0`.

## A condition is what was written

A `Condition` is an OR of *clauses*. Each clause is an AND of *terms*, and a term compares one variable to one number.
`and`, `or` and `not` keep that shape.

| Clauses | Mean |
| :--- | :--- |
| `[[hat == 1, coat != 0], [shoe > 2]]` | `(hat == 1 and coat != 0) or shoe > 2` |
| `[[]]` | always: one clause that asks for nothing |
| `[]` | never: no clause that could hold |

A condition keeps its clauses as you wrote them, names in their own case, so you can show them again. Past 4,096 clauses
it keeps its meaning alone, and writes new clauses from that when you ask.

## A diagram is what it means

A diagram is a graph of tests. Each test splits the numbers one variable can be into ranges, and each range leads to
another test or to an answer, called a *leaf*. This is `hat == 1 and coat != 0`:

```text
coat ── 0 ──────────────► false
  └─── anything else ──► hat ── 1 ─────────────► true
                           └─── anything else ─► false
```

Variables are always tested in name order, equal parts are kept once, and a test whose ranges all lead to one place is
left out. So **one meaning has exactly one diagram**, and questions about every state become cheap:

| Question | Answered by |
| :--- | :--- |
| Do two conditions mean the same? | comparing two diagrams |
| Does it always or never hold? | looking whether the diagram is one leaf |
| Do two ever hold together? | walking both at once |
| Does it hold at this state? | following one path |

The clauses do not tell you the size of the diagram. A hundred clauses `hat == 0`, `hat == 1` and so on are one test.
`(a1 and b1) or (a2 and b2) or …` doubles with each pair, as every `a` is tested before any `b`. The order of names is
fixed, so names that belong together are best given one prefix.

## A leaf can be any value

`Diagram<bool>` is a condition's meaning. `Diagram<T>` gives a `T` at every state, and is built and combined the same
way:

```rust
use tacet::{first_holding, Compare, Condition, Diagram};

let is = |name: &str, value| Condition::term(name, Compare::Eq, value);
let weekend = is("day", 6).or(&is("day", 7));

// The first row that holds gives the value; 8 where none does.
let price: Diagram<i32> = first_holding([(is("member", 1).meaning(), 0), (weekend.meaning(), 12)], 8);

// Once a variable is known, the answer no longer depends on it.
assert_eq!(price.fixed("member", 0).support(), ["day"]);
assert_eq!(price.fixed("member", 1).constant(), Some(&0));

// A function of two diagrams, at every state at once.
let tax = price.map(|p| p / 4);
let total = price.apply(&tax, |p, t| p + t);
assert_eq!(*total.at(|name| if name == "day" { 6 } else { 0 }), 15);
```

Use `Rows` in place of `first_holding` where the order of rows must not matter: it refuses rows that disagree.

## Back to clauses

A *cover* writes a meaning as clauses again, few and wide. Tell it which states can happen, and it leaves out what makes
no difference there:

```rust
use tacet::{Compare, Condition, Reach};

let day = |compare, value| Condition::term("day", compare, value);
let weekday = day(Compare::Ge, 1).and(&day(Compare::Le, 5));

// A day is 1 to 7, so "not 6 and not 7" is enough.
let days = Reach::new([("day".to_string(), 1..=7)]);
let short = Condition::within(weekday.meaning(), &days.over(["day"])).unwrap();
assert_eq!(short, day(Compare::Ne, 6).and(&day(Compare::Ne, 7)));
```

One meaning always gives the same cover, on any machine.

## Next

- [Limits](LIMITS.md): before you accept a condition somebody else wrote.
- [Performance](PERFORMANCE.md): what each operation costs.
- [Format](FORMAT.md): how a condition is stored.
