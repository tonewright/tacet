// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Work on diagrams that ends where one operation grows past a number of steps.

use std::cell::Cell;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

const DEEPEST: usize = 512;

/// The most steps one operation on diagrams may take. A limit applies to the thread it was set on: hand it to a thread
/// that helps with the same work.
///
/// ```
/// use tacet::{limited, Limit};
///
/// limited(1000, || {
///     let limit = Limit::here();
///     std::thread::scope(|scope| scope.spawn(move || limit.over(|| assert_eq!(Limit::here(), limit))).join().unwrap());
/// });
/// ```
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
    /// The limit this thread works under.
    pub fn here() -> Self {
        NOW.get()
    }

    /// Runs `work` under this limit. Past it the thread unwinds: carry that to the thread that called [`limited`], as
    /// `join` followed by [`std::panic::resume_unwind`] does, and it answers `None`.
    pub fn over<R>(self, work: impl FnOnce() -> R) -> R {
        let _back = Back(NOW.replace(self));
        work()
    }
}

/// Runs `work`, and answers `None` once one operation on diagrams in it takes more than `steps` steps or goes more than
/// 512 variables deep. Steps are counted, never timed, so one version gives the same answer on every machine. A later
/// version may take another number of steps for the same work.
///
/// The limit is on each operation, not on their sum. It ends the work by unwinding, without calling the panic hook, so a
/// value `work` was changing is left half changed, and it cannot be used in a build with `panic = "abort"`.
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

/// Ends the work of the innermost [`limited`] around it, as an operation past its steps does. For work a caller counts
/// itself.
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
    use crate::{Compare, Condition, Diagram, Term, Values};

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
        let thousand = ["a", "b", "c"].iter().fold(Diagram::always(), |all, name| all.and(&Diagram::within(name, &Values::of(0..10))));
        let operations: [(&str, &dyn Fn()); 10] = [
            ("and", &|| _ = long.and(&other)),
            ("select", &|| _ = long.select(&sum(&other), &sum(&long))),
            ("copied", &|| _ = is("a", 0).select(&sum(&long), &sum(&Diagram::never()))),
            ("fixed", &|| _ = long.fixed("v00299", 1)),
            ("exists", &|| _ = long.exists(|name| name == "v00299")),
            ("meets", &|| _ = long.meets(&other)),
            ("cover", &|| _ = long.cover(&Diagram::always())),
            ("cubes", &|| _ = long.cubes(|&held| held)),
            ("paths", &|| _ = long.paths()),
            ("clauses", &|| _ = Condition::of(&thousand).clauses().len()),
        ];
        for (name, work) in operations {
            assert_eq!((limited(200, work), limited(1 << 20, work)), (None, Some(())), "{name}");
        }
        let deep = |count: usize| limited(1 << 20, || all(count).and(&is("v", count - 1).not())).is_none();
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
