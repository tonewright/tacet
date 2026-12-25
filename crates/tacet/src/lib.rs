// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Conditions over named whole numbers, such as `hat == 1 and coat != 0`, and functions of them.
//!
//! A [`Condition`] is what somebody wrote: an OR of clauses, each an AND of [`Term`]s. What it means is a [`Diagram`].
//! One meaning has exactly one diagram, however it was written, so two conditions are equal when they hold at the same
//! states:
//!
//! ```
//! use tacet::{Compare, Condition};
//!
//! let hat = |compare, value| Condition::term("hat", compare, value);
//! let either = hat(Compare::Lt, 2).or(&hat(Compare::Gt, 2));
//! assert_eq!(either, hat(Compare::Ne, 2));
//! assert!(!either.meets(&hat(Compare::Eq, 2)));
//! ```
//!
//! A diagram can give any value, not only true or false. [`first_holding`] makes one from conditions and the value each
//! gives, and [`Diagram::apply`], [`Diagram::select`] and [`Diagram::bind`] combine them.
//!
//! # States
//!
//! A state gives each variable a number. A variable is an `i32`, its name is compared ignoring ASCII case, and one the
//! state does not mention is `0`.
//!
//! # Where to start
//!
//! | To | Use |
//! | :--- | :--- |
//! | Write a condition and join it with others | [`Condition`] |
//! | Ask whether it holds, always holds, never holds or meets another | [`Condition::holds`], [`Condition::is_always`], [`Condition::is_never`], [`Condition::meets`] |
//! | Give a value by the first condition that holds | [`first_holding`], [`Rows`] |
//! | Work with the meaning itself | [`Condition::meaning`], [`Diagram`] |
//! | Compare many conditions in pairs | [`Together`] |
//! | Restrict variables to the values they can take | [`Reach`], [`Values`] |
//! | Give up on work that grows too large | [`limited`] |
//!
//! # Conditions from other people
//!
//! A few lines of text can ask for a diagram too large to build. Run such work under [`limited`]. Without a limit an
//! operation runs until it is done, and a diagram that tests thousands of variables on one path can overflow the stack.
//! Every distinct variable name is kept until the process ends, so bound how many you accept.
//!
//! # Features
//!
//! - `serde` reads and writes [`Condition`], [`Diagram`] and [`Rows`].
//! - `ts` derives TypeScript types with ts-rs.
//!
//! Neither is on by default.

#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
#[doc = include_str!("../../../docs/GUIDE.md")]
#[doc = include_str!("../../../docs/LIMITS.md")]
#[cfg_attr(feature = "serde", doc = include_str!("../../../docs/FORMAT.md"))]
struct Docs;

mod condition;
mod diagram;
mod limit;
mod reach;
mod rows;

pub use condition::{Compare, Condition, Term};
pub use diagram::{Cube, Diagram, Step, Together, Union, Unions, Values};
pub use limit::{give_up, limited, Limit};
pub use reach::Reach;
pub use rows::{first_holding, first_holding_numbered, Rows};
