# RetroArch Core

This guide covers installing and running the PlaydiaEmu libretro core for
RetroArch, loading content, supported features, controls, and current
limitations.

## Supported Platforms

Columns match the [release workflow](https://github.com/AloysHF/PlaydiaEmu/blob/master/.github/workflows/release.yml):
desktop rows build both a standalone binary and a libretro core; mobile, webOS
and Switch rows are libretro artifacts only.

| Platform | Architecture | Standalone | Libretro |
|----------|-------------|------------|----------|
| Windows | x86_64 | ✅ Built in CI | ✅ Built in CI |
| Linux | x86_64 | ✅ Built in CI | ✅ Built in CI |
| Linux | aarch64 | ✅ Built in CI | ✅ Built in CI |
| macOS | x86_64 | ✅ Built in CI | ✅ Built in CI |
| macOS | aarch64 | ✅ Built in CI | ✅ Built in CI |
| Android | arm64-v8a, armeabi-v7a, x86, x86_64 | — | ✅ Built in CI (artifact only) |
| iOS | arm64 + x86_64 device, arm64 simulator | — | ✅ Built in CI (artifact only) |
| webOS | armv7 | — | ✅ Built in CI (artifact only) |
| Switch 1 | aarch64 (libnx) | — | Static core built in CI (experimental) |
| Switch 2 | aarch64 (libounce) | — | Built in CI (experimental, not yet run on hardware) |

The Switch 2 core is built for RetroArch with libounce. It has not been run on
a console yet, so it is an experimental CI artifact: treat load failures in
RetroArch on Switch 2 as expected until console testing has happened.

RetroArch on Switch 1 does not load core files at runtime: each core NRO is a
RetroArch build with that core statically linked. The Switch 1 CI artifact is
therefore `playdiaemu_libretro_libnx.a`, the core's static library for building
such a RetroArch NRO, not a drop-in core. It has not been linked into a
RetroArch build or run on a console yet, so it is experimental as well.

## Installation

### Manual Installation

Build the libretro core:

```powershell
cargo build --release -p playdiaemu-libretro
```

Cargo names the cdylib after its lib target, so this produces
`playdiaemu.dll` on Windows (`libplaydiaemu.so` on Linux,
`libplaydiaemu.dylib` on macOS) under `target/release/`.

Rename it to `playdiaemu_libretro.<ext>` before placing it into RetroArch's
`cores/` directory. Copy `crates/playdiaemu-libretro/playdiaemu_libretro.info`
to RetroArch's `info/playdiaemu_libretro.info` so the frontend can display
core metadata.

## Loading Content

1. Open RetroArch and select **Load Core > Playdia (PlaydiaEmu)**.
2. Select **Load Content**.
3. Choose a `.cue` (preferred), Redump-style `.zip`, `.iso`, or raw `.bin` disc image.

> The core advertises `cue|zip|iso|bin` and requires the full content path
> (`need_fullpath`, `block_extract`). Content loading uses the same HLE
> `DiscPlayer` path as the standalone emulator: dual-track MODE2 CUE/BIN
> (also when the CUE/BIN pair is inside a ZIP), F1/F2/F3 routing, XA audio.
> No BIOS is required. ZIP paths are passed to the core so the frontend does
> not extract archives.

## Mobile Platforms

The same libretro core architecture is available on mobile platforms, with
platform-specific installation requirements:

- [Android Libretro Core](Android-Libretro-Core.md)
- [iOS Libretro Core](iOS-Libretro-Core.md)

## Supported Features

- HLE disc player (`DiscPlayer`) aligned with the standalone emulator
- Video output using XRGB8888 (248×216, eight bits per channel, 992-byte row pitch)
- Stereo audio output at 44100 Hz
- RetroPad input handling (including interactive F2 choice mapping)
- Input descriptors for the frontend key-remap UI
- Performance level 4 (same as SPMP8000/Dingoo HLE shells)
- Rust `log` messages forwarded to the RetroArch log interface
- Host pacing at 30 fps (matches standalone HLE video slot rate)
- Save states via libretro serialize / unserialize (version 6 envelope; disc CRC must match)

## Core Options

| Option key | Values | Default |
|---|---|---|
| `playdiaemu_volume` | 100…0% | 100% |
| `playdiaemu_swap_ab` | disabled / enabled | disabled |
| `playdiaemu_debug_logging` | disabled / enabled | disabled |

Volume scales host PCM before submit. Swap A/B exchanges RetroPad A and B.
Debug logging raises the `log` crate level to Debug so more records reach
the RetroArch log.

## RetroPad Button Mapping

| RetroPad Button | Playdia Button |
|---|---|
| D-Pad Up / Down / Left / Right | Up / Down / Left / Right |
| A | A |
| B | B |
| Start | Start |
| Select | Select |
| X / Y | Unused |

At interactive F2 choice screens destinations use the reference button slots:
Start, Up, Down, Left, Right, A, B. The held RetroPad state is polled while
waiting (not only the press edge). Choices also time out (~10 s) to the F2 80
timeout destination, or slot 1 (Start/default) when no timeout is set.

## Timing

| Field | Value |
|-------|-------|
| Base resolution | 248×216 |
| Aspect ratio | 4:3 |
| Frame rate | 30 fps (HLE host frames; matches standalone) |
| Sample rate | 44100 Hz |

The core submits 1,470 stereo audio frames per host frame, including silence
when no decoded audio is queued. This spreads XA sector bursts across several
host frames so synchronous audio output does not stall video playback.

## Limitations

- Cheats are stubbed (`retro_cheat_*` no-ops)
- No memory maps (HLE player has no fixed guest address space)
- Android / iOS / webOS cores are built as CI artifacts; no webOS install
  guide is documented yet

## Building notes

The core is a `cdylib` with no extra host dependencies beyond `playdiaemu-core`:

```powershell
cargo build --release -p playdiaemu-libretro
```
