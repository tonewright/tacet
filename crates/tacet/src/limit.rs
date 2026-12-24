// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Work on diagrams that ends where one operation grows past a number of steps.

use std::cell::Cell;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

const DEEPEST: usize = 512;

/// The most steps one operation on diagrams may take on a thread: handed to a thread that works for another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limit(usize);

struct Past;

struct Back(Limit);

impl Drop for Back {
    fn drop(&mut self) {
        NOW.set(self.0);
    }
}

thread_local! {
    static NOW: Cell<Limit> = const { Cell::new(Limit(usize::MAX)) };
}

impl Limit {
    /// The one this thread works under.
    pub fn here() -> Self {
        NOW.get()
    }

    /// `work` under this one. Past it the work unwinds, to be caught by the [`limited`] this one came from.
    pub fn over<R>(self, work: impl FnOnce() -> R) -> R {
        let _back = Back(NOW.replace(self));
        work()
    }
}

/// What `work` gives, or `None` once one operation on diagrams in it takes more than `steps` steps, or follows more than
/// 512 variables on one way down. A step is a part of the answer looked at, so the same work ends alike on every
/// machine.
///
/// It ends by unwinding, so a value `work` was changing is left as it stood, and a build that aborts on a panic cannot
/// use it.
///
/// ```
/// use tacet::{limited, Compare, Diagram};
///
/// let pair = |i: u32| Diagram::compare(&format!("a{i}"), Compare::Eq, 1).and(&Diagram::compare(&format!("b{i}"), Compare::Eq, 1));
/// let any = |pairs: u32| (0..pairs).fold(Diagram::never(), |any, i| any.or(&pair(i)));
/// assert_eq!(limited(1000, || any(4)), Some(any(4)));
/// assert_eq!(limited(1000, || any(40)), None);
/// ```
pub fn limited<R>(steps: usize, work: impl FnOnce() -> R) -> Option<R> {
    let limit = Limit(steps.min(Limit::here().0));
    match catch_unwind(AssertUnwindSafe(|| limit.over(work))) {
        Ok(done) => Some(done),
        Err(why) if why.is::<Past>() => None,
        Err(why) => resume_unwind(why),
    }
}

/// Ends the work a [`limited`] around it runs, as an operation past its steps does: for work a caller counts itself.
///
/// # Panics
///
/// Where nothing limits this thread.
pub fn give_up() -> ! {
    assert_ne!(Limit::here().0, usize::MAX, "work is given up only under a limit");
    resume_unwind(Box::new(Past))
}

pub(crate) struct Steps {
    left: usize,
    deep: usize,
}

impl Steps {
    pub(crate) fn begin() -> Self {
        let most = Limit::here().0;
        Self { left: most, deep: if most == usize::MAX { usize::MAX } else { DEEPEST } }
    }

    pub(crate) fn down(&mut self, parts: usize) {
        self.took(parts);
        self.deep = self.deep.checked_sub(1).unwrap_or_else(|| give_up());
    }

    pub(crate) fn took(&mut self, parts: usize) {
        self.left = self.left.checked_sub(parts).unwrap_or_else(|| give_up());
    }

    pub(crate) fn up(&mut self) {
        self.deep += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::{limited, Limit};
    use crate::{Compare, Condition, Diagram, Term};

    fn is(name: &str, i: usize) -> Diagram<bool> {
        Diagram::compare(&format!("{name}{i:05}"), Compare::Eq, 1)
    }

    fn all(count: usize) -> Diagram<bool> {
        Condition::from_clauses(vec![(0..count).map(|i| Term { variable: format!("v{i:05}"), compare: Compare::Eq, value: 1 }).collect()]).meaning().clone()
    }

    #[test]
    fn every_operation_that_recurses_ends_past_its_steps_and_past_its_depth() {
        let (long, other) = (all(300), is("v", 299).not());
        let sum = |d: &Diagram<bool>| d.map(|&held| u32::from(held));
        let operations: [(&str, &dyn Fn()); 9] = [
            ("and", &|| _ = long.and(&other)),
            ("select", &|| _ = long.select(&sum(&other), &sum(&long))),
            ("copied", &|| _ = is("a", 0).select(&sum(&long), &sum(&Diagram::never()))),
            ("fixed", &|| _ = long.fixed("v00299", 1)),
            ("exists", &|| _ = long.exists(|name| name == "v00299")),
            ("meets", &|| _ = long.meets(&other)),
            ("cover", &|| _ = long.cover(&Diagram::always())),
            ("cubes", &|| _ = long.cubes(|&held| held)),
            ("paths", &|| _ = long.paths()),
        ];
        for (name, work) in operations {
            assert_eq!((limited(200, work), limited(1 << 20, work)), (None, Some(())), "{name}");
        }
        let deep = |count: usize| limited(1 << 20, || all(count).and(&is("v", 0).not())).is_none();
        assert_eq!((deep(500), deep(520)), (false, true));
    }

    #[test]
    fn a_limit_ends_with_its_work_and_the_narrower_of_two_holds() {
        let here = Limit::here();
        assert_eq!(limited(10, || limited(1 << 20, || all(300).cubes(|&held| held).len()).is_none()), Some(true));
        assert_eq!(limited(10, || std::thread::scope(|scope| scope.spawn(Limit::here).join().unwrap())), Some(here));
        assert_eq!(limited(10, || super::give_up()), None::<()>);
        assert_eq!((Limit::here(), all(300).size()), (here, 300));
    }
}
