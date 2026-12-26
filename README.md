<!-- SPDX-License-Identifier: MIT -->
# ym2413-rust-fast

> **The -fast fork of [ym2413-rust](https://github.com/alewman/ym2413-rust), forked at `4df0796`
> on 2026-12-24.** Same crate library name (`ym2413`), same outputs, checked by the same
> `scripts/ladder.sh`; only speed may change here. Behaviour is fixed upstream, in ym2413-python
> first. What is faster, by how much, and what checks it: docs/status.md. Everything below is
> ym2413-rust's own text, but where it speaks of this fork.

> **Lineage:** ym2413-python → ym2413-rust → **ym2413-rust-fast** ·
> fixes start in ym2413-python and flow down by merges ·
> [family charter](https://github.com/alewman/emulator-lineage/blob/main/docs/charter.md)

The Yamaha YM2413, also called OPLL, is the FM synthesis sound chip of the Sega Mark III's FM
Sound Unit and the Japanese Master System; Konami's VRC7 cartridge chip for the Famicom holds
a cut-down relative, the DS1001. This repository is both in Rust, transcribed module by module
from [ym2413-python](https://github.com/alewman/ym2413-python), the Python reference where the
behaviour is defined, and checked to compute what it computes: the same words, samples, state.

**Choose this repository** for an OPLL in a Rust program. To learn the chip, or to see what
is known about it and on what evidence, start with ym2413-python, which has the specification
and the record of sources. This is the fast one; ym2413-rust is the plain one, to read.

## What works, and what does not

**Works.** Everything the reference's core has, on both chips: the registers and write
protocol, nine channels of two-operator FM (six heard on the DS1001), the YM2413's rhythm
mode, the test register and reset. No dependencies; an optional `serde` feature serialises the
chip for save states. What this fork gains, with numbers: docs/status.md.

**Not here.** Everything after the chip's pins (converter, filtering, mix level): the machine's.
No other emulator or model was run or read for this crate. The quick way is for melody only;
with percussion heard or a test bit set the fast full path (`run_full`) runs, and with the
words kept (`trace`) every slot runs in the transcription (`run_slot`). Version 0.1.0, not on crates.io: depend on it by git revision. wasm32 is untried.

**Not known.** This repository adds no evidence about the real chips: every check compares it
with ym2413-python, so it is as right as the reference and no more. The reference's limits
carry over: no console recording is in hand, **the YM2413's fifteen built-in voices are an
emulator's hand-tuned table, not a read-out of the chip**, and several behaviours are decisions.

## A short example

```toml
[dependencies]
ym2413-rust-fast = { git = "https://github.com/alewman/ym2413-rust-fast" }
```

```rust
use ym2413::{OPLL, YM2413};

fn main() -> std::io::Result<()> {
    let mut chip = OPLL::new(YM2413);
    for (register, value) in [(0x30, 0x30), (0x10, 0x20), (0x20, 0x17)] {
        chip.write(0, register); // port 0: latch a register address
        chip.write(1, value); // port 1: piano, full volume; F-number $120, block 3, key on
        chip.run(84); // the 84 clocks Yamaha asks a program to wait after data
    }
    chip.run(3_579_545); // one second of the chip's clock
    let samples = chip.take_samples(); // one number for each 72 clocks: 49,716 a second
    assert_eq!((samples.len(), samples.iter().max()), (49_719, Some(&255)));

    let bytes = 2 * samples.len() as u32; // a 44-byte WAV header: mono, 16 bits, 49,716 Hz
    let mut wav = b"RIFF".to_vec();
    wav.extend(&(36 + bytes).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    wav.extend(&49_716u32.to_le_bytes());
    wav.extend(&(2 * 49_716u32).to_le_bytes());
    wav.extend(b"\x02\0\x10\0data");
    wav.extend(&bytes.to_le_bytes());
    wav.extend(samples.iter().flat_map(|&s| (64 * s as i16).to_le_bytes()));
    std::fs::write("note.wav", wav)
}
```

`note.wav` is one second of built-in voice 3 (the piano) near 218 Hz, dying away: the digital
output times 64, unfiltered, byte for byte the file ym2413-python's README example writes
(compared 2026-12-22). `OPLL::new(DS1001)` is the VRC7's chip. The crate is `ym2413`; Rust 1.85.

## How it is tested, and what each test proves

Four checks ("rungs"), each a script. They show that this crate is the reference in another
language, not that either matches a chip: every comparison is of integers with the Python's
integers, exact, with no tolerance, and none is with a recording or another model.

| Rung | What runs | Passing shows |
| --- | --- | --- |
| 1 | the reference's own tests, transcribed (its 515 cases folded into 130 test functions, the one expected failure kept as one), and this fork's quick way against its slow one | 132 of 132: this crate gives the answers those tests expect; where those answers came from is the reference's README |
| 2 | 96 generated register scripts on both cores side by side, both chips: every output word, every sample, the whole state at checkpoints, the computed tables | 96 of 96 identical, over 8,349,361 samples |
| 3 | the reference's 20 validation streams, both chips, on both cores | 40 of 40 identical, over 42,203,844 output words (compared as a hash of each batch) |
| 4 | the reference's 30 faults and thirteen for the quick way, put into this code one at a time | 43 of 43 caught by rung 1; rung 2 alone sees eleven of the thirteen |

All four last ran in full on 2026-12-24, against ym2413-python `49d8e43`
([docs/status.md](docs/status.md)). Continuous integration runs rung 1 and lints.

```console
cargo test --release             # rung 1: seconds, needs nothing else
scripts/fetch_ym2413python.sh    # the reference at its pinned commit, into external/
scripts/ladder.sh                # format, lints, rungs 1 to 3; needs the reference and a Python (PyPy is quickest)
scripts/ladder.sh --faults       # the same, then rung 4
```

## Where it sits in the family

This is one of a family of emulators that keeps three versions of each part. The Python one
is the specification, where hardware behaviour is defined and corrected; the Rust one
transcribes it line by line and must match it on every output word; the fast one (this) makes that
faster without changing a word. A wrong behaviour found here is
reported to ym2413-python with a way to reproduce it, fixed there, and carried down. This
crate follows ym2413-python `49d8e43`. [famicom-rust](https://github.com/alewman/famicom-rust)
and [famicom-rust-fast](https://github.com/alewman/famicom-rust-fast) (the NES, for the VRC7)
depend on ym2413-rust at `94df223`, whose core this fork answers to.

## More to read

- [docs/status.md](docs/status.md): every check and count, the API, where Rust differs, speed.
- [docs/provenance.md](docs/provenance.md): where each part came from and its licence.
- The chip itself: ym2413-python's `docs/spec.md`, `docs/claims.md` and `docs/provenance.md`.

## Licence and credits

MIT (`LICENSE`), like the reference. ym2413-python was rebuilt in November 2026. Its
predecessor followed a GPL-licensed model's source code too closely to be published under the
MIT licence, and was withdrawn, as was the Rust port made from it. The Python core is now
written from manufacturer documents and hardware measurements under the rules in its
`docs/restart.md`; this crate is transcribed from that rebuilt core alone, under the same
rules. No GPL or LGPL source, no Nuked model and none of the withdrawn earlier cores were
read; no closed-box model was run. The sources are the reference's (Yamaha's manual, the
openMSX project's measurements, the NESdev wiki; its README names each). `src/variants.rs`
also carries emu2413's MIT notice, for its instrument table used as data
(ym2413-python's T1, T3 and U22), reproduced here:

```text
The MIT License (MIT)

Copyright (c) 2001-2019 Mitsutaka Okazaki

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
