// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

const NONE: u32 = u32::MAX;
const FIRST: usize = 32;
const KEPT: usize = 128;
const SMALL: usize = 1 << 14;

#[derive(Clone, Copy)]
struct Slot {
    hash: u32,
    at: u32,
}

const EMPTY: Slot = Slot { hash: 0, at: NONE };

// The slots past `used` stay empty. What is used starts at what the last answer needed, so that only the first small
// answer after a large one pays for it.
#[derive(Default)]
pub(super) struct Index {
    slots: Vec<Slot>,
    used: usize,
    held: usize,
    likely: usize,
}

impl Index {
    #[inline]
    pub(super) fn find(&self, hash: u64, same: impl Fn(u32) -> bool) -> Option<u32> {
        if self.held == 0 {
            return None;
        }
        let slots = &self.slots[..self.used];
        let (hash, last) = (hash as u32, slots.len() - 1);
        let mut place = hash as usize & last;
        loop {
            let slot = slots[place];
            if slot.at == NONE {
                return None;
            }
            if slot.hash == hash && same(slot.at) {
                return Some(slot.at);
            }
            place = (place + 1) & last;
        }
    }

    #[inline]
    pub(super) fn add(&mut self, hash: u64, at: u32) {
        if self.held * 2 >= self.used {
            self.widen();
        }
        self.put(Slot { hash: hash as u32, at });
        self.held += 1;
    }

    // An index that outgrows what it has takes room for `count` at once, so a small answer pays nothing for a large guess.
    pub(super) fn expect(&mut self, count: usize) {
        self.likely = (count * 2 + 1).next_power_of_two();
    }

    fn widen(&mut self) {
        let had: Vec<Slot> = self.slots[..self.used].iter().copied().filter(|slot| slot.at != NONE).collect();
        self.slots[..self.used].fill(EMPTY);
        self.used = (self.used * 2).max(FIRST).max(self.likely);
        if self.slots.len() < self.used {
            self.slots.resize(self.used, EMPTY);
        }
        had.into_iter().for_each(|slot| self.put(slot));
    }

    fn put(&mut self, slot: Slot) {
        let slots = &mut self.slots[..self.used];
        let last = slots.len() - 1;
        let mut place = slot.hash as usize & last;
        while slots[place].at != NONE {
            place = (place + 1) & last;
        }
        slots[place] = slot;
    }

    pub(super) fn empty(&mut self) {
        let need = (self.held * 2 + 1).next_power_of_two().max(KEPT);
        if self.slots.len() > SMALL.max(8 * need) {
            self.slots = Vec::new();
        } else if self.held > 0 {
            self.slots[..self.used].fill(EMPTY);
        }
        (self.used, self.held, self.likely) = (need.min(self.slots.len()), 0, 0);
    }
}
