// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

const NONE: u32 = u32::MAX;
const FIRST: usize = 64;
const SMALL: usize = 1024;

#[derive(Clone, Copy)]
struct Slot {
    hash: u32,
    at: u32,
}

const EMPTY: Slot = Slot { hash: 0, at: NONE };

#[derive(Default)]
pub(super) struct Index {
    slots: Vec<Slot>,
    held: usize,
}

impl Index {
    #[inline]
    pub(super) fn find(&self, hash: u64, same: impl Fn(u32) -> bool) -> Option<u32> {
        if self.slots.is_empty() {
            return None;
        }
        let (hash, last) = (hash as u32, self.slots.len() - 1);
        let mut place = hash as usize & last;
        loop {
            let slot = self.slots[place];
            if slot.at == NONE {
                return None;
            }
            if slot.hash == hash && same(slot.at) {
                return Some(slot.at);
            }
            place = (place + 1) & last;
        }
    }

    pub(super) fn add(&mut self, hash: u64, at: u32) {
        if self.held * 2 >= self.slots.len() {
            let wider = vec![EMPTY; (self.slots.len() * 2).max(FIRST)];
            let had = std::mem::replace(&mut self.slots, wider);
            had.into_iter().filter(|slot| slot.at != NONE).for_each(|slot| self.put(slot));
        }
        self.put(Slot { hash: hash as u32, at });
        self.held += 1;
    }

    fn put(&mut self, slot: Slot) {
        let last = self.slots.len() - 1;
        let mut place = slot.hash as usize & last;
        while self.slots[place].at != NONE {
            place = (place + 1) & last;
        }
        self.slots[place] = slot;
    }

    // Emptying costs what is allocated, not what was held, so one large answer would slow every one after it.
    pub(super) fn empty(&mut self) {
        if self.slots.len() > SMALL && self.slots.len() > 8 * self.held {
            self.slots = Vec::new();
        }
        if self.held > 0 {
            self.slots.fill(EMPTY);
        }
        self.held = 0;
    }
}
