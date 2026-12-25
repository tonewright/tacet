// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::table::Table;
use super::Diagram;

impl Diagram<bool> {
    /// Where this holds for some value of the variables `forgotten` is true of, asked by lower-case name. The answer no
    /// longer depends on them.
    ///
    /// ```
    /// use tacet::{Compare, Diagram};
    ///
    /// let (hat, coat) = (Diagram::compare("hat", Compare::Eq, 1), Diagram::compare("coat", Compare::Eq, 2));
    /// assert_eq!(hat.and(&coat).exists(|name| name == "coat"), hat);
    /// ```
    pub fn exists(&self, forgotten: impl Fn(&str) -> bool) -> Self {
        match self.tests(&forgotten) {
            true => Table::forgetting(self, forgotten),
            false => self.clone(),
        }
    }
}
