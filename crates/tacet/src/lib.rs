// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Conditions over named whole numbers, and functions of them.
//!
//! A [`Condition`] is what somebody wrote, an OR of ANDs of [`Term`]s, and what it means is a [`Diagram`]. A meaning has
//! one diagram however it was written, so two conditions that hold at the same states are equal:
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
//! A diagram gives any value, not only true or false: [`first_holding`] and [`Rows`] make one from conditions and what
//! each gives.
//!
//! The feature `serde` writes a condition and reads it back, for people as its clauses and in bytes as it was made, and a
//! diagram as its nodes, a [`Rows`] as its rows; `ts` exports its TypeScript types.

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
