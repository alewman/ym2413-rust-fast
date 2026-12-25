// SPDX-License-Identifier: MIT
//! `run_quick` against `run_slot`: a chip that keeps its words (`trace`) runs every slot in full,
//! as the plain crate does and as rungs 2 and 3 judge it; one that does not takes the quick way
//! where it may. The same samples and the same whole state, for random writes at random
//! clocks. (Rungs 2 and 3 keep the words, so they never see the quick way.)

use ym2413::{DS1001, OPLL, YM2413};

struct Random(u64);

impl Random {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % limit
    }
    fn byte(&mut self) -> u8 {
        self.below(256) as u8
    }
}

/// The state without what tells the two apart: the words kept.
fn state(chip: &OPLL) -> OPLL {
    let mut chip = chip.clone();
    chip.trace = None;
    chip
}

fn compare(seed: u64, steps: u32) {
    let mut r = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut quick = OPLL::new(if seed % 3 == 0 { YM2413 } else { DS1001 });
    let mut slow = quick.clone();
    slow.trace = Some(Vec::new());
    // Test bits and rhythm mode in some streams only: they end the quick way.
    let (test, rhythm) = (seed % 11 == 0, seed % 7 == 0);
    let longest = [2_000, 40_000, 400_000][(seed % 3) as usize];
    for step in 0..steps {
        for _ in 0..r.below(5) {
            let channel = r.below(9) as u8;
            let (address, value) = match r.below(12) {
                0 => (r.below(8) as u8, r.byte()),
                1..=3 => (0x10 + channel, r.byte()),
                4..=7 => (0x20 + channel, r.byte()),
                10 if rhythm => (0x0E, r.byte()),
                11 if test => (0x0F, r.below(16) as u8),
                _ => (0x30 + channel, r.byte()),
            };
            let gap = r.below(100);
            for chip in [&mut quick, &mut slow] {
                chip.write(0, address);
                chip.write(1, value);
                chip.run(gap);
            }
        }
        if r.below(300) == 0 {
            quick.reset();
            slow.reset();
        }
        let limit = if r.below(4) == 0 { longest } else { 3_000 };
        let mut clocks = r.below(limit);
        while clocks != 0 {
            let some = (1 + r.below(200)).min(clocks);
            quick.run(some);
            slow.run(some);
            clocks -= some;
        }
        if r.below(4) == 0 {
            // The quick one keeps its words for a while too, and no longer.
            let some = r.below(5_000);
            quick.trace = Some(Vec::new());
            quick.run(some);
            slow.run(some);
            quick.trace = None;
        }
        slow.trace = Some(Vec::new());
        assert!(
            state(&quick) == state(&slow),
            "seed {seed}: the state after step {step}"
        );
        let all = slow.take_outputs();
        if r.below(2) == 0 {
            assert_eq!(
                quick.take_outputs(),
                all,
                "seed {seed}: the samples of step {step}"
            );
        } else {
            assert_eq!(
                quick.take_last(),
                all.last().copied(),
                "seed {seed}, step {step}"
            );
            assert_eq!(quick.take_last(), None);
        }
    }
}

#[test]
fn the_quick_way_is_the_slow_one() {
    for seed in 1..=300 {
        compare(seed, 120);
    }
}
