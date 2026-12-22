# sinclair-zx80

The Sinclair ZX80: shared wiring, the UK and US boards, and a headless
runtime, as Rust crates you can use on their own.

| Crate | Registry |
|---|---|
| [`emu198x-common-sinclair-zx80`](https://github.com/emu198x/sinclair-zx80/tree/main/crates/emu198x-common-sinclair-zx80) | [crates.io](https://crates.io/crates/emu198x-common-sinclair-zx80) |
| [`emu198x-machine-sinclair-zx80`](https://github.com/emu198x/sinclair-zx80/tree/main/crates/emu198x-machine-sinclair-zx80) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx80) |
| [`emu198x-machine-sinclair-zx80-usa`](https://github.com/emu198x/sinclair-zx80/tree/main/crates/emu198x-machine-sinclair-zx80-usa) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx80-usa) |
| [`emu198x-runtime-sinclair-zx80`](https://github.com/emu198x/sinclair-zx80/tree/main/crates/emu198x-runtime-sinclair-zx80) | [crates.io](https://crates.io/crates/emu198x-runtime-sinclair-zx80) |

Part of [Emu198x](https://emu198x.github.io/), a family of cycle-accurate
retro-computing emulators. The Emu198x ZX80 binary and the browser fleet use
these crates.

## What it models

This is a whole machine, not one chip. The ZX80 has no video chip: a
character latch, a pair of multiplexers and some inverters do the work, and
the CPU does the timing. The picture exists only while the CPU executes
forced NOPs through the display file, so a ZX80 blanks during input,
calculation and tape. The crates model that mechanism and do not borrow the
ZX81's ULA.

- **`emu198x-common-sinclair-zx80`** holds the shared wiring and state: a
  Z80A at 3.25 MHz, a 4 KB ROM, 1 KB of RAM or 16 KB with the RAM pack, the
  CPU-driven display, the 8 by 5 keyboard matrix, and the cassette pulse
  encoding. The ROM is supplied by the caller. The ZX80 has no audio and no
  NMI generator.
- **`emu198x-machine-sinclair-zx80`** fixes one physical board: the UK
  board, 50 Hz.
- **`emu198x-machine-sinclair-zx80-usa`** fixes the American board, 60 Hz.
  It differs by one diode, D11, which pulls a data line low on a keyboard
  read. The ROM reads it and pads the field differently.
- **`emu198x-runtime-sinclair-zx80`** is the headless runtime: the three
  profiles (`sinclair-zx80`, `sinclair-zx80-usa` and `sinclair-zx80-16k`),
  snapshots, tape loading and typing.

The crates cover the UK and US boards, which differ only in that strap. The
ROM is the caller's, and I have not checked whether different ROM versions
behave differently.

The runtime recognises the ROMs in MAME's `zx80` set by checksum, so it finds
them in the ROM directory as zips or loose files under any name.

## Using it

```rust
use emu198x_machine_sinclair_zx80::Zx80;

// A blank 4 KB ROM and 1 KB of RAM. A real ZX80 ROM goes here.
let mut zx80 = Zx80::new(vec![0; 4096], 1024).expect("ROM is 4096 bytes");
zx80.run_frame();
assert_eq!(zx80.frame_count(), 1);
```

The [API documentation](https://docs.rs/emu198x-machine-sinclair-zx80) is on
docs.rs. The other crates are documented at
[`emu198x-common-sinclair-zx80`](https://docs.rs/emu198x-common-sinclair-zx80),
[`emu198x-machine-sinclair-zx80-usa`](https://docs.rs/emu198x-machine-sinclair-zx80-usa)
and
[`emu198x-runtime-sinclair-zx80`](https://docs.rs/emu198x-runtime-sinclair-zx80).

## How it is checked

Each row is a test file in the
[`tests/` folders](https://github.com/emu198x/sinclair-zx80/tree/main/crates).
No test here compares the crates with a recording from a real ZX80. Where a
row says another emulator, that is an implementation, not a measurement of
hardware. The manufacturer's ROM cannot be copied to a public runner, so
tests that need it skip when none is staged.

| Area | Checked against |
|---|---|
| Boot with synthetic firmware (common) | Project-owned firmware, built from `test-data/synthetic-firmware/`; proves the CPU-driven display path runs, and no hardware source |
| Boot to the power-on screen with the real ROM (common) | The real ROM's own behaviour; skips without a ROM |
| Boot screen, golden frame (common) | A committed PNG of Emu198x output: a regression baseline, not an accuracy reference by itself |
| Boot screen text area, 256x192 (common) | MAME 0.289, pixel-identical; runs only when a capture is supplied |
| Boot screen, per scan line (common) | ZEsarUX; runs only when a capture is supplied |
| CPU rate (common) | The cost of `NOP` against a known figure; no source named |
| Keyword entry layout (common) | Sinclair's own ROM; the table is in the family's reference notes (not public), with `PRINT` on `O`, `NEW` on `Q` and `IF` on `U` corroborated by *The ZX80 Companion*; needs a ROM |
| Loading a `.o` tape through the ROM's loader (common) | The ROM's own loader; pulse timings were measured from the ROM saving an empty program; needs a ROM |
| Board identity and the 50 Hz or 60 Hz strap (machine crates) | Synthetic firmware and a probe program; no source named |
| Snapshot round trip, profile restore, variants, tape transport, typed quotes, display region (runtime) | The crate's own behaviour; no source named |
| Original board states (runtime) | Output captured from the engine before it was split into these crates, replayed exactly. It freezes existing behaviour and does not certify it |

The tests that read a capture refer to scripts under `tools/` that are not
in this repository.

## Known accuracy bugs

Every Emu198x chip shares one issue tracker, in the
[emulator's repository](https://github.com/emu198x/emu198x/issues?q=is%3Aissue%20is%3Aopen%20label%3Achip%3Asinclair-zx80),
where this machine's issues carry the `chip:sinclair-zx80` label. This list
was last checked against it on 10 December 2026.

No accuracy bugs are open against these crates.

## Uncertainties

These are places where I don't know that the crates are right.

- **Polarity of the cassette input.** The crate presents a tape pulse as a
  high on bit 7 of the port read, because the loader waits for carry before
  timing a burst. A real ZX80's ear input may invert. The source says the
  polarity is not established.
- **Where the picture sits across the line.** MAME puts the ZX80 text at
  x=80, 26 pixels right of the ZX81's x=54. ZEsarUX puts the two within a
  couple of pixels of each other. The crate keeps MAME's full 384-pixel
  line. Neither emulator is a measurement of hardware.
- **The character-generator gate on `/HALT`.** The reference note gives the
  forcing condition as A15 and D6 and does not mention `/HALT`. The crate
  inhibits the character generator while `/HALT` is low because the real
  ROM's output requires it. Without the gate, the boot screen's cursor
  repeated 33 times.
- **Frames that never sync.** The ROM decides when a field ends. When
  firmware never syncs, the engine completes the frame itself. The stored
  test data says this does not certify every completion as a physical VSYNC
  edge.

## Not modelled

- **Shifted key chords that give a keyword or two glyphs in typed text.**
  Shift-N1 (NOT), Shift-B (OR) and Shift-H (`**`) are not single
  characters, so the runtime's typing leaves them out. Use `press_keys` for
  them.

## Reporting a difference from real hardware

Open an issue on
[emu198x/emu198x](https://github.com/emu198x/emu198x/issues/new/choose),
whether you use these crates on their own or inside the emulator. This
repository takes pull requests but not issues, so that every report is in
one place and nobody has to know which chip is at fault before filing.

The most useful reports name the ZX80 board and ROM, include the program or
key sequence, and say what real hardware does and how you know: a manual
page, a recording, or a measurement.

## Contributing

See the [contributing guide](https://github.com/emu198x/.github/blob/main/CONTRIBUTING.md).
A fix should cite the hardware source it follows and come with a test that
fails without it.

## Releases and licence

Each crate is versioned on its own and bumps only when it changes; see the
changelog in each crate's folder, for example the
[common crate's](https://github.com/emu198x/sinclair-zx80/blob/main/crates/emu198x-common-sinclair-zx80/CHANGELOG.md).
Releases go through release-plz: merging its release pull request tags the
crates and publishes them.

Licensed GPL-2.0-or-later.
