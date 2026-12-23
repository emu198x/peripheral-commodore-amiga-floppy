# peripheral-commodore-amiga-floppy

The Amiga's floppy drive mechanism, as a Rust crate you can use on its own:
stepping, motor, disk change and MFM track encoding.

| Crate | Registry |
|---|---|
| [`emu198x-peripheral-commodore-amiga-floppy`](https://github.com/emu198x/peripheral-commodore-amiga-floppy/tree/main/crates/emu198x-peripheral-commodore-amiga-floppy) | [crates.io](https://crates.io/crates/emu198x-peripheral-commodore-amiga-floppy) |

Part of [Emu198x](https://emu198x.github.io/), a family of cycle-accurate
retro-computing emulators. The Amiga machines use it.

## What it models

This is a drive, not a chip. Control signals come from CIA-B port B and status
signals go back to CIA-A port A; the machine moves those pins between ticks.

- **Mechanism:** head stepping, side select, the motor, and the index pulse.
- **Status:** disk change, write protect and the drive identification.
- **Drives:** a chain of DF0 and up to three external drives, each with its
  own select line.
- **Tracks:** MFM encoding of an ADF image, and decoding of written MFM back
  into sectors.
- **Disks:** ADF images, read with
  [`format198x-commodore-amiga-adf`](https://crates.io/crates/format198x-commodore-amiga-adf).
  Writes change the image in memory only, never the file it came from.

The crate knows nothing about the rest of the machine. The caller supplies
the clock and moves the pins.

It models the standard 3.5-inch Amiga drive. The source does not
distinguish other drive models, and I have not checked whether they behave
differently.

## Using it

```rust
use emu198x_peripheral_commodore_amiga_floppy::{Adf, AmigaFloppyDrive};

let mut drive = AmigaFloppyDrive::new();
let adf = Adf::from_bytes(vec![0; 880 * 1024]).expect("a double-density ADF");
drive.insert_disk(adf);
assert!(drive.has_disk());
```

The [API documentation](https://docs.rs/emu198x-peripheral-commodore-amiga-floppy)
is on docs.rs.

## How it is checked

Each row is a group of tests in
[`tests/`](https://github.com/emu198x/peripheral-commodore-amiga-floppy/tree/main/crates/emu198x-peripheral-commodore-amiga-floppy/tests).
"Reference emulators" means behaviour compared with WinUAE or vAmiga, which
are implementations, not measurements of hardware.

| Area | Checked against |
|---|---|
| Stepping, motor spin-up, index pulse, disk change, side select | Behaviour the tests describe; no source is named in the file header |
| Drive identification | *Amiga Hardware Reference Manual*, appendix E |
| MFM track encoding | A direct port of vAmiga's encoder; the tests fix its byte counts, sync positions and header layout |
| Writing decoded sectors back to the image | Round trip through the crate's own encoder |

The chain of drives follows appendix E and the CIA-B port B description in
the *Amiga Hardware Reference Manual* (1989), as its source comments say.

No test here compares the crate with a recording from a real Amiga.

## Known accuracy bugs

Every Emu198x chip shares one issue tracker, in the
[emulator's repository](https://github.com/emu198x/emu198x/issues?q=is%3Aissue%20is%3Aopen%20label%3Achip%3Acommodore-amiga-floppy),
where this drive's issues carry the `chip:commodore-amiga-floppy`
label. This list was last checked against it on 10 December 2026.

No accuracy bugs are open against this drive.

## Uncertainties

These are places where I don't know that the crate is right.

- **Step speed.** The head accepts step pulses faster than the mechanism
  allows. vAmigaTS shows it in `step3` and `step4`, and no photo of an A500
  has settled it.
  ([emu198x#2475](https://github.com/emu198x/emu198x/issues/2475))
- **How far the head travels.** It stops at cylinder 83, as in vAmiga and
  WinUAE. I found no drive maker's figure. Disks written to cylinder 81 show
  that real drives go at least that far.
- **Unformatted tracks.** Past a disk's last track the head reads noise. The
  crate repeats the same noise on every turn, and a real drive would not.

## Not modelled

- **Internal drives that answer the identification sequence.** Such as the
  A3000's and A4000's high-density drive. DF0 answers as a drive that does
  not.
- **Full magnetic write persistence.** Written MFM words go into a simplified
  capture buffer.
- **Copy-protected and non-standard tracks.** Extended ADF is an open issue.
  ([emu198x#104](https://github.com/emu198x/emu198x/issues/104))
- **IPF images.** Mounting them is not done yet, and they need the track
  structure kept rather than flattened to sectors.
  ([emu198x#1284](https://github.com/emu198x/emu198x/issues/1284))

## Reporting a difference from real hardware

Open an issue on
[emu198x/emu198x](https://github.com/emu198x/emu198x/issues/new/choose),
whether you use this crate on its own or inside the emulator. This
repository takes pull requests but not issues, so that every report is in
one place and nobody has to know which chip is at fault before filing.

The most useful reports name the Amiga model and drive, include the program
or register sequence, and say what real hardware does and how you know: a
manual page, a recording, or a test from a suite such as vAmigaTS.

## Contributing

See the [contributing guide](https://github.com/emu198x/.github/blob/main/CONTRIBUTING.md).
A fix should cite the hardware source it follows and come with a test that
fails without it.

## Releases and licence

The crate is versioned on its own and bumps only when it changes; see the
[changelog](https://github.com/emu198x/peripheral-commodore-amiga-floppy/blob/main/crates/emu198x-peripheral-commodore-amiga-floppy/CHANGELOG.md).
Releases go through release-plz: merging its release pull request tags the
crate and publishes it.

Licensed GPL-2.0-or-later.
