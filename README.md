# PlaydiaEmu — A Bandai Playdia emulator written in Rust

<p align="center">
  <img src="res/logo-banner.png" alt="PlaydiaEmu" width="600">
</p>

<p align="center">
  <a href="https://aloysHF.github.io/PlaydiaEmu/"><img src="https://img.shields.io/badge/Website-PlaydiaEmu-E8553A?logo=githubpages&logoColor=white" alt="Website"></a>
  <a href="https://github.com/AloysHF/PlaydiaEmu/actions/workflows/ci.yml"><img src="https://github.com/AloysHF/PlaydiaEmu/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://git.libretro.com/libretro/playdiaemu/-/pipelines"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fgit.libretro.com%2Fapi%2Fv4%2Fprojects%2Flibretro%252Fplaydiaemu%2Fpipelines%3Fref%3Dmaster%26per_page%3D1&query=%24%5B0%5D.status&label=Pipeline%20Status&logo=gitlab&cacheSeconds=300" alt="Gitlab Pipeline Status" ></a>
  <a href="https://github.com/AloysHF/PlaydiaEmu/releases/latest"><img src="https://img.shields.io/github/v/release/AloysHF/PlaydiaEmu" alt="Release"></a>
  <a href="https://github.com/AloysHF/PlaydiaEmu/releases"><img src="https://img.shields.io/github/downloads/AloysHF/PlaydiaEmu/total" alt="Downloads"></a>
  <a href="https://sonarcloud.io/dashboard?id=AloysHF_PlaydiaEmu"><img src="https://sonarcloud.io/api/project_badges/measure?project=AloysHF_PlaydiaEmu&metric=alert_status" alt="Quality Gate Status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-BSD%203--Clause-blue.svg" alt="License: BSD 3-Clause"></a>
  <a href="https://discord.gg/E4SQjXUkZy"><img src="https://img.shields.io/badge/Discord-Join%20Us-5865F2?logo=discord&logoColor=white" alt="Discord"></a>
  <a href="https://qm.qq.com/q/LAO7DKAWUC"><img src="https://img.shields.io/badge/QQ%E7%BE%A4-Join%20Us-12B7F5?logo=tencent-qq&logoColor=white" alt="QQ Group"></a>
</p>

Playdia is a 1990s Japanese interactive CD console from Bandai. Titles are
largely full-motion video driven by a CD-XA disc stream, with audio and video
decoded on a co-processor board. PlaydiaEmu is a Rust workspace that plays
real CDS-XA content through an HLE disc player with no BIOS required.

## Status

Research-grade but usable for disc playback:

- **HLE disc player** — dual-track MODE2 CUE/BIN streaming, F1/F2/F3 video markers, XA ADPCM audio
- **Interactive stream control** — finish embedded video before F2 jumps or button choices; held buttons select immediately, choices time out to an F2 80 fallback (or the default slot) after ~10 s
- **Video** — recovered AK8000 row/VLC decoding produces recognizable 248×216 XRGB8888 game pictures (eight bits per color channel), presented at 4:3; hardware pixel accuracy and display geometry remain unverified
- **Audio** — Green Book CD-XA ADPCM, resampled to 44100 Hz stereo
- **Headless playback** — deterministic `run_frame`, save states, and stream diagnostics
- **Standalone CLI / window** — window / `--headless` HLE player
- **Libretro core** — RetroArch-compatible cdylib shell

## Features

- **CDS-XA Form 2 streaming** — 2352-byte Mode2 sectors, dual-track CUE/BIN
- **F1/F2/F3 routing** — video fragments including F2 overflow, F3 padding, and F2 scene navigation
- **XA ADPCM audio** — 4-bit ADPCM sound groups, 37800/18900 Hz → stereo 44100
- **Native game video** — 27 rows of 4×4 transform blocks, run/level coefficients, macroblock DC prediction and separate Y/C quantizers; invalid pictures preserve the previous frame
- **Save states** — disc identity + CRC envelope; version 6 stores the complete HLE playback state
- **Headless / inspect tooling** — sector and packet diagnostics without a window
- **RetroArch integration** — libretro core for frontend use
- **Browser play** — EmulatorJS core compiled to WebAssembly, with a ready-to-use [online player](https://AloysHF.github.io/PlaydiaEmu/play.html) that runs disc images without uploading them
- **Cross-crate core** — platform-independent `playdiaemu-core` with no host I/O

## Usage

### Standalone Mode (HLE, no BIOS)

```powershell
cargo run --release -p playdiaemu -- path\to\game.cue --headless --frames 180
# Redump-style ZIP works too (CUE+BIN inside; no extract needed)
cargo run --release -p playdiaemu -- path\to\game.zip --headless --frames 180
```

For a reproducible button choice in headless playback, add for example
`--press-at 120:a` (zero-based host frame; repeat the option for more presses).

Windowed playback:

```powershell
cargo run --release -p playdiaemu -- path\to\game.cue
cargo run --release -p playdiaemu -- path\to\game.zip
```

See the [Standalone Emulator](docs/Standalone-Emulator.md) guide for
installation, keyboard controls, headless mode, screenshots/PPM dumps, and all
command-line options.

### RetroArch Mode

Build the libretro core and load a disc image through RetroArch's
**Load Content** menu. The core uses the same HLE disc player as the
standalone emulator (no BIOS) and batches XA audio at the host frame rate
for smooth playback. See [RetroArch Core](docs/RetroArch-Core.md)
for build, install (cdylib rename + `.info`), RetroPad mapping, features,
and limitations.

### Browser (EmulatorJS)

Open <https://AloysHF.github.io/PlaydiaEmu/play.html>, then pick a single-file
`.iso` or a `.zip` containing CUE + BIN. It runs locally in the browser through
the PlaydiaEmu WebAssembly core with no BIOS; nothing is uploaded. See the
[EmulatorJS Core](docs/EmulatorJS-Core.md) guide for embedding the core in your
own EmulatorJS deployment, bundle contents, and controls.

## Building

Requires [Rust](https://www.rust-lang.org/tools/install) (stable).

| Target | Command | Details |
|--------|---------|---------|
| Standalone (`playdia-emu`) | `cargo build --release -p playdiaemu` | Binary: `target/release/playdia-emu` (`.exe` on Windows). Full CLI, keys, headless: [Standalone Emulator](docs/Standalone-Emulator.md) |
| Libretro core | `cargo build --release -p playdiaemu-libretro` | Rename cdylib → `playdiaemu_libretro.<ext>` and install `.info`: [RetroArch Core](docs/RetroArch-Core.md) |
| EmulatorJS core | `scripts/build-emulatorjs-core.sh` | Needs emsdk, `p7zip`, and the wasm staticlib build: [EmulatorJS Core](docs/EmulatorJS-Core.md) |

### EmulatorJS Core (for the browser)

The browser core links the libretro core into EmulatorJS's RetroArch fork. It
needs an activated emsdk, `p7zip`, and the pinned nightly toolchain:

```bash
cargo +nightly build -p playdiaemu-libretro \
  --target wasm32-unknown-emscripten --profile wasm-release \
  -Zbuild-std=std,panic_abort

scripts/build-emulatorjs-core.sh
```

The bundle is written to `out/playdia-emu-emulatorjs.zip`. See
[EmulatorJS Core](docs/EmulatorJS-Core.md) for details.

## Testing

Run the unit tests:

```powershell
cargo test --workspace
```

CI runs formatting, clippy, tests, and a release build on every push and pull
request (see `.github/workflows/ci.yml`). Prefer `--release` for any real-disc
decode or visual check; debug builds are for unit tests and fast iteration only.

## Architecture

```
crates/
├── playdiaemu-core/            # Platform-independent HLE engine (library)
│   └── src/
│       ├── lib.rs              # Crate root
│       ├── player.rs           # HLE DiscPlayer (Track 2 stream)
│       ├── cd.rs               # Disc image / CUE/BIN helpers
│       ├── content.rs          # Disc load (CUE/BIN, ZIP, raw/cooked) + demux types
│       ├── audio.rs            # XA ADPCM decode + resample
│       ├── video.rs            # F1 packet assembly / presentation path
│       ├── video/
│       │   ├── ak8000.rs       # Native AK8000 entropy / pixel decode
│       │   └── structure.rs    # Picture header, row markers, F1/F2 fragments
│       ├── bitstream.rs        # Bit reader
│       ├── ac_tables.rs        # Coefficient / VLC tables
│       ├── input.rs            # Button state
│       └── state.rs            # Save-state envelope
├── playdiaemu/                 # Standalone binary (→ playdia-emu)
│   └── src/
│       ├── main.rs             # Window + CLI (window / --headless)
│       ├── keyboard.rs         # Default keys + --remap
│       ├── gamepad.rs          # Physical gamepad (gilrs)
│       └── gamepad_overlay.rs  # On-screen button overlay
├── playdiaemu-libretro/        # libretro cdylib (→ playdiaemu_libretro.{dll,so,dylib})
│   ├── playdiaemu_libretro.info
│   └── src/
│       ├── lib.rs              # C ABI entry + core state
│       ├── api.rs              # retro_* implementation
│       ├── callbacks.rs        # Frontend callback storage
│       ├── constants.rs        # Timing, device IDs, performance level
│       ├── logger.rs           # log → RetroArch log bridge
│       └── types.rs            # libretro C types
└── playdiaemu-tools/           # Inspector and research utilities
    └── src/bin/
        ├── playdia_inspect.rs  # Sector / F1–F3 / audio counts
        ├── playdia_scan.rs     # Research scan helper
        └── playdia_frame.rs    # Decode one packet or --check-all
```

Standalone and the libretro core both drive the same HLE `DiscPlayer` (no
BIOS). Sector layout, video markers, and codec notes live in
[Game File Formats](docs/Game-File-Formats.md).

## Game Compatibility

For the detailed matrix, see [Game Compatibility](docs/Game-Compatibility.md).

## Contributing

Contributions are welcome — compatibility testing, codec research, HLE
playback, docs, and bug reports. See [CONTRIBUTING.md](docs/CONTRIBUTING.md)
for details, code style, and the local CI checks.

## License

This project is licensed under the [BSD 3-Clause License](LICENSE).
