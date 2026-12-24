// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! FxHash: one multiply-rotate step a word, for keys nobody chooses to collide. SipHash's guard against chosen keys
//! buys nothing on a program's own names and numbers, and there it is most of a lookup.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

#[cfg(test)]
mod tests;

/// The hasher, unseeded, for a map: a key hashes the same in every run, so a map's order is the same in every run. No
/// caller reads a map's order or keeps a hash past a run, so the rule may change: never keep one in a file.
#[derive(Default, Clone, Copy)]
pub struct Fx(u64);

/// How far [`Fx`] turns its fold as it finishes: hashbrown buckets a key by its hash's low bits, and a multiply carries
/// a key's bits only upward, so the fold's mixed high bits are brought down.
pub const TURN: u32 = 26;

impl Fx {
    #[inline]
    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl Hasher for Fx {
    #[inline]
    fn finish(&self) -> u64 {
        self.0.rotate_left(TURN)
    }

    /// A word at a time, little-endian, the last padded with zeros: an integer written as bytes hashes as written whole.
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for word in words {
            self.add(u64::from_le_bytes(*word));
        }
        if !rest.is_empty() {
            let mut last = [0u8; 8];
            last[..rest.len()].copy_from_slice(rest);
            self.add(u64::from_le_bytes(last));
        }
    }

    #[inline]
    fn write_u8(&mut self, n: u8) {
        self.add(u64::from(n));
    }

    #[inline]
    fn write_u16(&mut self, n: u16) {
        self.add(u64::from(n));
    }

    #[inline]
    fn write_u32(&mut self, n: u32) {
        self.add(u64::from(n));
    }

    #[inline]
    fn write_u64(&mut self, n: u64) {
        self.add(n);
    }

    #[inline]
    fn write_usize(&mut self, n: usize) {
        self.add(n as u64);
    }
}

/// Builds an [`Fx`] for a map or set.
pub type FxBuild = BuildHasherDefault<Fx>;

/// A map hashed by [`Fx`].
pub type FxMap<K, V> = HashMap<K, V, FxBuild>;

/// A set hashed by [`Fx`].
pub type FxSet<K> = HashSet<K, FxBuild>;
