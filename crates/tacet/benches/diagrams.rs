// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Run with cargo bench --locked -p tacet --bench diagrams. Synthetic work, nothing read from disk.

extern crate tacet;
mod work;

use std::hint::black_box;
use std::time::Instant;

const BATCHES: usize = 15;
const BATCH_MS: u128 = 5;

fn main() {
    println!("{:34} {:>12}", "", "median us");
    work::each(&mut |name, run| {
        run();
        let mut times = [0.0; BATCHES];
        for time in &mut times {
            let (start, mut count) = (Instant::now(), 0u32);
            while start.elapsed().as_millis() < BATCH_MS {
                black_box(run());
                count += 1;
            }
            *time = start.elapsed().as_secs_f64() * 1e6 / f64::from(count);
        }
        times.sort_by(f64::total_cmp);
        println!("{name:34} {:12.3}", times[BATCHES / 2]);
    });
}
