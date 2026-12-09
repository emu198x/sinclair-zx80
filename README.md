# sinclair-zx80

The Sinclair ZX80 family: shared ZX80 wiring, the UK and US boards, and the headless runtime.

| Crate | Registry |
|---|---|
| [`emu198x-common-sinclair-zx80`](crates/emu198x-common-sinclair-zx80) | [crates.io](https://crates.io/crates/emu198x-common-sinclair-zx80) |
| [`emu198x-machine-sinclair-zx80`](crates/emu198x-machine-sinclair-zx80) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx80) |
| [`emu198x-machine-sinclair-zx80-usa`](crates/emu198x-machine-sinclair-zx80-usa) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx80-usa) |
| [`emu198x-runtime-sinclair-zx80`](crates/emu198x-runtime-sinclair-zx80) | [crates.io](https://crates.io/crates/emu198x-runtime-sinclair-zx80) |

Part of [Emu198x](https://github.com/emu198x/emu198x), a family of
cycle-accurate retro-computing emulators. Used by the Emu198x ZX80 binary and the browser fleet.

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
