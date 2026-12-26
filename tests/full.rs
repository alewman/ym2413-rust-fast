// SPDX-License-Identifier: MIT
//! `run_full` against `run_slot`: a chip that keeps its words (`trace`) runs every slot in the
//! transcription (`run_slot`, as rung 3 judges it); one that keeps no words and cannot go the
//! quick way (rhythm mode heard on the YM2413, or a test bit set) takes the fast full path
//! (`run_full`). The same samples and the same whole state, for random writes at random clocks,
//! rhythm mode, drum keys and test bits in every stream.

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

/// Put the chip on the full path: rhythm mode on for the YM2413 (with some percussion keys),
/// a test bit for the DS1001 (its rhythm mode has no output).
fn full_path(chip: &mut OPLL, variant: &ym2413::OPLLVariant, value: u8) {
    if variant.channels == 9 {
        chip.write(0, 0x0E);
        chip.write(1, 0x20 | (value & 0x1E));
    } else {
        chip.write(0, 0x0F);
        chip.write(1, 1 + (value & 0x0F));
    }
}

fn compare(seed: u64, steps: u32) {
    let mut r = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let variant = if seed % 3 == 0 { DS1001 } else { YM2413 };
    let mut fast = OPLL::new(variant.clone());
    let mut slow = fast.clone();
    slow.trace = Some(Vec::new());
    full_path(&mut fast, &variant, seed as u8);
    full_path(&mut slow, &variant, seed as u8);
    let longest = [2_000, 40_000, 400_000][(seed % 3) as usize];
    for step in 0..steps {
        for _ in 0..r.below(5) {
            let channel = r.below(9) as u8;
            let (address, value) = match r.below(14) {
                0 => (r.below(8) as u8, r.byte()),
                1..=3 => (0x10 + channel, r.byte()),
                4..=7 => (0x20 + channel, r.byte()),
                8..=9 => (0x30 + channel, r.byte()),
                10 => (0x0E, r.byte()),
                11 => (0x0F, r.below(16) as u8),
                _ => (0x10 + r.below(9) as u8, r.byte()),
            };
            let gap = r.below(100);
            for chip in [&mut fast, &mut slow] {
                chip.write(0, address);
                chip.write(1, value);
                chip.run(gap);
            }
        }
        if r.below(300) == 0 {
            fast.reset();
            slow.reset();
        }
        if r.below(40) == 0 {
            let value = r.byte();
            full_path(&mut fast, &variant, value);
            full_path(&mut slow, &variant, value);
        }
        let limit = if r.below(4) == 0 { longest } else { 3_000 };
        let mut clocks = r.below(limit);
        while clocks != 0 {
            let some = (1 + r.below(200)).min(clocks);
            fast.run(some);
            slow.run(some);
            clocks -= some;
        }
        slow.trace = Some(Vec::new());
        assert!(
            state(&fast) == state(&slow),
            "seed {seed}: the state after step {step}"
        );
        let all = slow.take_outputs();
        if r.below(2) == 0 {
            assert_eq!(
                fast.take_outputs(),
                all,
                "seed {seed}: the samples of step {step}"
            );
        } else {
            assert_eq!(
                fast.take_last(),
                all.last().copied(),
                "seed {seed}, step {step}"
            );
            assert_eq!(fast.take_last(), None);
        }
    }
}

#[test]
fn the_full_path_is_the_slow_one() {
    for seed in 1..=300 {
        compare(seed, 120);
    }
}
