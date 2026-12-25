// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Run with cargo bench --locked -p tacet --bench allocations. Counts heap requests, which no machine changes.

extern crate tacet;
mod work;

use std::hint::black_box;

fn main() {
    println!("{:40} {:>10} {:>12} {:>12}", "", "requests", "total bytes", "peak bytes");
    work::each(&mut |name, run| {
        black_box(run());
        let counted = allocation_counter::measure(|| _ = black_box(run()));
        println!("{name:40} {:10} {:12} {:12}", counted.count_total, counted.bytes_total, counted.bytes_max);
    });
}
