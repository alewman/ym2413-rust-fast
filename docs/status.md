<!-- SPDX-License-Identifier: MIT -->
# Status

## This fork (ym2413-rust-fast), 2026-12-24

**The quick way** (`OPLL::run_quick`; branch `vrc7-speed-2026-12-24`). `run` takes it when no test bit is set,
the words are not kept (`trace`) and no percussion is heard: on a VRC7 always, but for its test
register. Else every slot runs in full (`run_slot`), as in ym2413-rust. What it leaves out:

- the phase step and the attenuation from volume, total level and key scaling are worked out after a
  write, and the steps at each new vibrato position, not in every slot;
- an envelope is looked at only when its rate's counter bits say it may move, or it just did;
- the slots of channels that are not there cost nothing (six of a VRC7's eighteen), and the noise
  register is shifted for all of them up to nine steps at once.

`take_last()` is new: the newest sample, for a host that wants no other, without two lists made anew.
None of this is in the state: a saved state is byte for byte ym2413-rust's.

| Where | Before | After |
| --- | ---: | ---: |
| Desktop, a VRC7 with notes, a sample at a time, 828 samples | 229 to 238 us | 55 to 58 us: x4.1 to x4.2 on each of three code layouts |
| New Nintendo 3DS, Lagrange Point in famicom-rust-turbo, two threads, a frame | 21.0 ms, 47.7 fps | 14.4 ms, 59.9 fps |

(On the 3DS, with the FM not computed but its level still made to move: 14.3 ms.)

**What checks it.** Rung 2 keeps the words for part of its samples only: the others go the quick way, and are
compared with the reference's. Rung 3 keeps them all, so it judges `run_slot`. `tests/quick.rs`, in rung 1,
compares the two ways: samples and whole state, 300 random streams on both chips, rhythm mode and test bits in some. At `ec18b3e`: rung 1, 132 test functions; rung 2, 96 of 96; rung 3, 40 of
40; rung 4, 43 of 43 faults, thirteen of them for the quick way (rung 2 sees eleven of those).
Four of the 43 kept a test waiting for ever and were stopped by hand; the script has a limit since. Beside it, against ym2413-rust `94df223` itself: 3,000 streams, 327 million samples, the saved states
byte for byte. (`94df223` and `4df0796`, where this fork begins, differ in comments only.)

## The fast full path (2026-12-26)

`run_full`: the path a board takes when the quick way does not apply (rhythm mode heard on the
YM2413, or a test bit set) and no words are kept (`trace` None). With `trace` set, `run_slot`
still runs every slot as the transcription (rung 3 and the slow side of the tests).

- `src/opll.rs`: `Quick` caches the five effective rates per operator (`rate_attack`,
  `rate_decay`, `rate_sustain`, `rate_keyoff`, `rate_damp`), worked out in `work_out` at every
  write and reset (the only place a rate's steps or a channel's block and F-number move; keys
  move only at writes too). `still()` and `step_envelope_cached` use them: the envelope is
  stepped only when its counter's bits say a move is possible or its state just changed
  (`full_envelope`, with the two-operator modulator waiting on its carrier's damp as in
  `quick_envelope`, and the rhythm mode's single-operator channels 7 and 8 not waiting).
  `run_full` mirrors `run_quick`'s loop: cached phase steps renewed at writes and at each new
  vibrato position, cached steady attenuation, `full_operate` (with the test register's bit 0
  level override), test bit 2 zeroing the phase, `melodic_word_fast` / `percussion_word_fast`
  (bass drum as the two-operator voice of channel 6, held words and `COPY_SLOT` repeats as in
  `run_slot`), the noise register stepped one bit a slot as `run_slot` does (not batched: the
  snare and the hi-hat read it inside the sample; left out as asked).
- `tests/full.rs` (new; rung 1): 300 random streams on both chips, rhythm mode, drum keys and
  test bits in every stream, `run_full` (trace None) against `run_slot` (trace Some): the whole
  state and the samples equal. `cargo test --release --features serde`: **134 pass** (131
  transcribed + quick + full + save_state); fmt and clippy clean.
- `scripts/seeded_faults.py` 43 -> **51**: eight faults for the full path, each caught by
  `tests/full.rs` (and `quick.rs`, where the text is shared) on the dev PC: a decay uses the
  sustain rate; damp uses the sustain rate; key-off release uses the sustain rate; the
  modulator not waiting for the carrier's damp; test bit 2 ignored; the phase step kept across
  a vibrato change; the snare and hi-hat read the next noise bit; the steady attenuation misses
  the key scaling. Eight existing entries whose text now matches both paths got `every=True`
  (the same rule broken in both), and the two still-mask entries follow the lines moved into
  `still_decay`. Locally each of the eight is also caught by the rung 2 lockstep (29 to 49 of
  the 96 scripts differ); rung 3 does not see them (trace kept, so `run_slot`).
- Judge on the dev PC, with the fork's own ladder scripts and the reference ym2413-python
  `49d8e43` in `external/ym2413-python` run under CPython 3.12 (not PyPy; Linux and PyPy are
  stern's): rung 2 **96 of 96** traces identical (48 per variant, seed 1, 3000 steps; reference
  55 s, this core 6 s); rung 3 **40 of 40** stream runs identical (20 streams x 2 variants;
  reference 31 s, this core 1 s).
- Benchmark on the dev PC (a board-shaped bench: 59,736-clock frames run in 8 pieces of 7,467
  writes between, outputs taken once a frame; `ps-rhythm` = rhythm mode on, 9 ROM voices, drum
  and volume writes; `rhythm-busy` = all drums and channels keyed and toggled; `test-register`
  = `$0F` bits 0, 1, 3 cycling; `melody-quick` = the quick way; base `4796cb9` against this
  change, 3000 frames, 8 alternating rounds pinned high priority on one core, best of 8, check
  equal both sides `f0074d9efb00e5db`):

| layout | ps-rhythm | rhythm-busy | test-register | melody-quick | total |
| --- | ---: | ---: | ---: | ---: | ---: |
| default | 102.46 -> 64.02 (x1.600) | 120.25 -> 78.42 (x1.533) | 110.97 -> 56.51 (x1.964) | 27.49 -> 27.47 (x1.001) | 1.0835 -> 0.6793 s **x1.595** |
| nf5 | 103.06 -> 61.61 (x1.673) | 121.03 -> 77.33 (x1.565) | 110.27 -> 55.33 (x1.993) | 27.69 -> 27.96 (x0.990) | 1.0861 -> 0.6667 s **x1.629** |
| nf6 | 102.48 -> 61.91 (x1.655) | 122.39 -> 77.43 (x1.581) | 111.15 -> 55.15 (x2.015) | 27.87 -> 28.02 (x0.995) | 1.0917 -> 0.6675 s **x1.636** |

  The full path's 14,934 slots a frame fall from about 6.9 to 4.2 ns a slot; the quick way is
  unchanged within noise. MEASURED on the dev PC, not stern.

## ym2413-rust's status, to the fork

Every check, its command, its count, and the commit and date it was measured. This repository
is the Rust transcription of ym2413-python, the Python reference. Read the counts for what
they are: each one is agreement with ym2413-python at the pin below, or with ym2413-python's
own tests. None adds evidence about a real chip; what the reference itself rests on is in
its README, `docs/claims.md` and `docs/validation.md`.

**All four checks ("rungs") pass.** They were last run in full on 2026-12-22 by the new
`scripts/ladder.sh --faults` (they first passed on 2026-11-13). Used by famicom-rust and
famicom-rust-fast (the VRC7).

## Checks, with commit and date

| Check | Command | Count | Commit, date |
| --- | --- | --- | --- |
| Format, lints, the save-state test and all four rungs | `scripts/ladder.sh --faults` | clean; 1 of 1; rung 1, 131 of 131 (130 test functions and the `PyRandom` check), none skipped; rung 2, 96 of 96; rung 3, 40 of 40; rung 4, 30 of 30 faults caught | the commit that added the script, the child of `2989a6b`, 2026-12-22 |
| Rung 1 and the save-state test | `cargo test --release --features serde` | 131 passed in the five transcribed files (130 test functions and the `PyRandom` check), 1 in `tests/save_state.rs`, 0 failed (20 s with the build) | `44b592d`, 2026-12-22 |
| Rung 3 | `scripts/rung3.sh` | 40 of 40 identical: 2,344,658 output pairs, 42,203,844 slot words | `44b592d`, 2026-12-22, reference `49d8e43` |
| README example | extracted from the README into a new cargo project, with the README's git dependency line and again with a path dependency on this tree | builds and runs; its assertion holds; `note.wav` is byte for byte the file ym2413-python's README example writes | `44b592d`, 2026-12-22 |
| Rung 1 | `scripts/rung1.sh` | 130 of 130 test functions, none skipped | `9efb845`, 2026-12-02 |
| Rung 2 | `scripts/rung2.sh` | 96 of 96 identical | `9efb845`, 2026-12-02 |
| Rung 3 | `scripts/rung3.sh` | 40 of 40 identical | `9efb845`, 2026-12-02 |
| Rung 4 | `scripts/rung4.sh` | 30 of 30 faults caught | `9efb845`, 2026-12-02 |

The detail of each rung is in "How it was built" below.

A skip is not counted by cargo: the two tests that parse the NESdev wiki's file from a
famicom-python checkout print `SKIPPED` (seen only with `-- --nocapture`) and pass when the
file is absent, as in a clone on its own. The 2026-12-22 run above was such a run; run again
that day with `FAMICOM_PYTHON_DIR` and `SMS_PYTHON_DIR` naming the checkouts,
`tests/community.rs` printed no `SKIPPED` and its 12 tests passed.

Reference: ym2413-python `49d8e436c0d021fac183a9540c7282b4e1e653f5` (2026-12-02: the fixed
`test_table_iii_6_modulation_index`, below; from the previous pin `67fdb1e` the core changed only
in comments and SPDX headers. `67fdb1e` was `f88dccf` until the core's 2026-11-22
history rewrite took its GPL harness out of every commit; the same code. The module headers
named `f88dccf` until 2026-12-22, and name `49d8e43` since: apart from docstrings and comments
the reference's four modules, `helpers.py` and three of its five test files are the same
program at both, and the changes in the other two, `test_manual.py` (the test above) and
`test_community.py` (where it looks for sibling checkouts), are carried here), cloned into the
git-ignored `external/ym2413-python` (`scripts/fetch_ym2413python.sh`); its `reference/`
directory was not opened (and is not in the clone). Run on Linux x86_64, rustc 1.93.1 (clippy 0.1.99 from the
rustup stable toolchain), the reference on PyPy 7.3.23 (Python 3.11.15, the `.venv-pypy` of a
ym2413-python checkout beside this repository).

## How it was built

A transcription of ym2413-python alone, under that repository's `docs/restart.md` rules:

- The only source is ym2413-python at the pin: its code, tests, scripts and docs. No GPL or
  LGPL source, no Nuked model and none of the withdrawn earlier cores were read, and no
  closed-box model was run.
- Transcribed, not redesigned: function for function, same order, same names (Rust case
  conventions aside), same comments, spec citations and CHOICE / PROVISIONAL labels. Where
  Rust forces a difference the module header says so (summarised below).
- The variants stay data; emu2413's MIT notice travels with its instrument table into
  `src/variants.rs` and the README.
- Where the Python looks wrong it is not fixed here: behaviour stays identical, and the case
  is listed under "Suspected errors in the reference".

| Rung | What | Result | Command |
| --- | --- | --- | --- |
| 1 | Every test in ym2413-python's `tests/` transcribed (`tests/contract.rs`, `manual.rs`, `measured.rs`, `community.rs`, `provisional.rs`; parametrized cases folded into loops), the strict `xfail` kept as `#[should_panic]` | 130 of 130 test functions pass (Python's 515 cases), plus one check that the test helper `PyRandom` draws what Python's `random.Random` draws. The two wiki-parsing tests ran (famicom-python and sms-python are beside this repository), none skipped | `scripts/rung1.sh` |
| 2 | Register-stream lockstep: 96 seeded scripts (48 per variant) of random and scripted writes to every address $00-$FF (registers, aliases, unmapped, the test register, rhythm mode and keys), data without an address, ports 0-3, `run()` by odd amounts inside slots, long runs, resets, `trace` switched on and off mid-sample, `take_samples()`; both cores' traces (every slot word, every output pair, the whole state at checkpoints, the computed ROM tables) compared byte for byte | 96 of 96 identical: 158,528 writes, 8,349,361 output pairs, 6,632,402 traced samples of 18 slot words, 1,257 state checkpoints | `scripts/rung2.sh [count] [seed] [steps]` |
| 3 | Every stream of ym2413-python's `validation/streams.py` (20), on both variants, replayed as its harness replays them; per-take FNV-1a hashes of the output pairs and of every slot word, and the final state | 40 of 40 identical: 2,344,658 output pairs, 42,203,844 slot words | `scripts/rung3.sh` |
| 4 | The 30 seeded faults of ym2413-python's `validation/faults.py`, the same rules broken in `src/` (`scripts/seeded_faults.py`); the unbroken copy is judged first | 30 of 30 caught (below) | `scripts/rung4.sh` |

`cargo test --release` (rung 1) needs nothing else; CI runs it with `cargo fmt --check` and
`cargo clippy --all-targets -D warnings`, with the `serde` feature. Rungs 2 to 4 need the
reference (PyPy is found in `../ym2413-python/.venv-pypy` or as `pypy3`; `PYTHON=` overrides,
`YM2413_PYTHON=` names another reference checkout, `JOBS=` sets the parallelism, default 8).
The two wiki-parsing tests of rung 1 look for famicom-python and sms-python beside this
repository; `FAMICOM_PYTHON_DIR` and `SMS_PYTHON_DIR` name other checkouts. Traces go to the git-ignored `external/lockstep/` and
`external/streams/`.

### Rung 4: which rungs catch the faults

| Rung | Faults caught |
| --- | --- |
| rung 1, any test file | 30 of 30 |
| rung 1 contract | 4 |
| rung 1 manual | 19 (17 before the fixed modulation-index test) |
| rung 1 measured | 24 |
| rung 1 community | 9 |
| rung 1 provisional | 12 |
| rung 2 (lockstep) | 30 of 30 |
| rung 3 (streams) | 28 of 30: not "no register aliases" (no stream writes an alias) nor "VRC7 reset clears the vibrato" (no stream resets) |

Every fault is caught by rung 1 and by rung 2 independently. The Rust text of each fault is the
Python fault's, translated; two differ beyond syntax and say so in the script: "test bit 0
ignored" tests `& 0x00` (Python's `& 0x100` cannot be written on a `u8`; both are never true) and
"total attenuation not clipped" deletes the line (Python replaces it with `pass`).

The first run of the fault script attributed rung 1 wrongly (it joined cargo's stdout and stderr,
so result lines lost their file headers and a fallback marked every file); its rung 2, rung 3 and
"caught at all" results were right. The script was fixed to merge the streams in order and to
stamp every copied file's modification time before building (copies keep the sources' old times,
and cargo judges freshness by them); the counts above are from that fixed run. Each fault copy
has its own build directory.

## Speed

`cargo run --release --example speed` (a YM2413, nine channels on ROM voices 1-9 at full volume,
20 s of chip time): **about 80 to 120 times real time** on a shared Linux machine, loaded (load
average 15-27 while measured; three runs gave 77x, 81x, 107x; an earlier run at lower load 122x).
`scripts/speed_ref.py` runs the same set-up on ym2413-python under PyPy: 8.4x to 9.0x at the same
time (its README says about 11x). Correct, not fast: the core computes slot by slot (T16), as the
reference does.

On 2026-12-22 at `44b592d`, load average above 40: two runs gave 65x and 90x, and
`speed_ref.py` on the reference 3.9x and 4.2x. These are one machine under varying load, not
a benchmark; ym2413-rust's README gives the range 65 to 120.

## Suspected errors in the reference

None in the core: no case where `src/ym2413_python/` looked wrong, and nothing was changed.
In its tests:

- **`test_manual.py::test_table_iii_6_modulation_index`, second half** (found here, fixed
  upstream in ym2413-python `49d8e43`, carried here at the new pin). `first`, the first sample
  where the fed-back modulator differs from the one without feedback, was 0 for every FB (the
  notes were keyed by `note()`, whose writes run four samples before `attribute()` starts
  reading), so `b[first - 1] + b[first - 2]` read Python's `b[-1] + b[-2]` and the `all(...)`
  over `range(2, first)` checked nothing. The test now keys with `press()`, keeps the key-on
  history, checks the first difference against the term that caused it, checks every output
  against the tests' own writing of spec 6.2-6.9 at its phase plus the term, and checks the
  largest term against Table III-6.
- Dead or idle code, harmless: `test_tremolo_is_3_7_hz` builds a `trace` it only checks for
  `not None`; `test_the_snare_at_f_number_0_shows_the_noise_alone` collects `heard` and checks
  only its length; `test_the_top_cymbal_is_two_peaks_and_reaches_full_scale` builds a first chip
  and writes $38 to it, then never uses it. Kept (the first as a comment).

## The API a board uses

Crate `ym2413` (package `ym2413-rust`; `ym2413-rust = { path = "../ym2413-rust" }` or a git
revision, then
`use ym2413::...`). No dependencies. The names are ym2413-python's (its `docs/api.md`):

```rust
use ym2413::{OPLL, OPLLVariant, YM2413, DS1001, CLOCKS_PER_CYCLE, CYCLES_PER_SAMPLE};

let mut chip = OPLL::new(YM2413);          // OPLL::new(variant: OPLLVariant); DS1001 for the VRC7
chip.write(0, 0x30);                        // write(port: u8, value: u8): bit 0 of port is A0
chip.write(1, 0x10);                        // data to the latched address (it stays latched)
chip.run(clocks);                           // run(clocks: u64): input clocks, 3.579545 MHz
let pairs: Vec<(i32, i32)> = chip.take_outputs(); // (melody, rhythm) per finished sample
let values: Vec<i32> = chip.take_samples(); // melody + rhythm, the same samples
chip.reset();                               // /IC, or the VRC7's $E000 bit 6

chip.trace = Some(Vec::new());              // validation: each sample's 18 (melody, rhythm) words
let words = chip.trace.take();              // one's complement (-1 is minus zero); None = off

// CLOCKS_PER_CYCLE: u64 = 4, CYCLES_PER_SAMPLE: usize = 18 (72 clocks a sample)
// A new variant: OPLLVariant { snare_last_byte: 0x48, ..YM2413 } (Python's dataclasses.replace)
```

Every piece of state is a public field, as every Python attribute is public (`registers`,
`level`, `phase`, `counter`, ...); `variant` is configuration. `OPLL` is `Clone + PartialEq`, so
a save-state walker can copy it whole. The modules `opll`, `tables` and `variants` are public
because the tests reach into them (`tables::tables()`, `variants::VIBRATO_OFFSETS`, ...).

**Save states** (the `serde` feature; ym2413-python relies on plain attributes): `OPLL` and
`OPLLVariant` derive `Serialize`/`Deserialize` over every field, `trace` included, the variant in
full (its name as a `Cow<'static, str>`, so a restored variant owns it), the 64 register bytes as
bytes. `tests/save_state.rs` saves a chip half way through four streams on YM2413, DS1001 and a
third variant, inside a slot, restores it with bincode and checks it carries on identically.
Provisional: the format is serde's, so a field change changes it; a host should version its own
states.

## Where Rust differs from the Python (the module headers say the same)

- Integers are `i32` (registers `u8`, the clock `u64`); every value stays far inside them.
  Negative `>>` is arithmetic and `!` is Python's `~`, as the operator arithmetic needs.
- `write` takes `u8`s (Python masks the value and reads bit 0 of the port).
- `LOG_SIN`, `EXP` and `KEY_SCALE_STEPS` are computed once on first use (`tables::tables()`,
  a `OnceLock`) from the same formulas, rounding halves to even as Python's `round()`; rung 2
  compares them with Python's value for value. `TREMOLO` and the slot maps are `const`.
- `COPY_SLOT` is an array of `Option`s; `percussion` is a method; Python's `hasattr` in
  `reset()` is `new()` setting `vibrato_time` first; `trace` is an `Option<Vec<Vec<_>>>` that
  fills exactly as Python's list of lists.
- The tests: Python's `random.Random` is `common::PyRandom`; keyword arguments are a `Tone`
  record and a few named helpers; the two regular expressions of `test_community.py` are small
  parsers; a skip prints `SKIPPED` and returns; `tests/common/mod.rs` carries
  `rhythm_chip` and `two_operator_reference`, which `test_provisional.py` imports from
  `test_measured.py`. The three contract tests about Python objects (frozen dataclass, plain
  attributes, PyPy's 80-attribute limit) check the Rust counterpart of what they guard.

## Open

- The wasm32 build is untried; the library is plain `std` with no dependencies.
- Speed: correct, not fast (this was ym2413-rust; what the fork adds is at the top).

## Upstream and downstream

- Upstream: ym2413-python at `49d8e43`. Nothing is waiting to be carried down: ym2413-python
  has changed only documents since (checked 2026-12-22).
- Downstream: famicom-rust and famicom-rust-fast depend on this crate at `94df223` with the
  `serde` feature (their `Cargo.toml` files, read 2026-12-22). From `94df223` to `44b592d`
  `src/` changed only in comments and licence header lines
  (`git diff 94df223 44b592d -- src`); the tests changed with the reference's fixed
  modulation-index test. sms-rust, an unpublished machine, uses the crate by path.

## Branches

`main` is the line; it includes the documentation pass of 2026-12-22.
