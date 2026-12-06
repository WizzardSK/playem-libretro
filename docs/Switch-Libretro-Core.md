# Switch Libretro Core

PlaydiaEmu builds for both Nintendo Switch generations. Both builds are
experimental CI artifacts: neither has been run inside RetroArch on a console
yet, so nothing here is a support claim.

| Console | Artifact | Shape |
|---------|----------|-------|
| Switch 2 (libounce) | `playdiaemu_libretro_libounce.nro` | core NRO |
| Switch 1 (libnx) | `playdiaemu_libretro_libnx.a` | static library |

The nightly and release workflows ship them as
`playdia-emu-switch2-libretro.tar.gz` and
`playdia-emu-switch1-libretro.tar.gz`. The libretro buildbot runs the two
builds as `allow_failure` jobs; in this repository's GitHub workflows they are
part of the release pipeline.

## Switch 2 (libounce)

The core is built for `aarch64-unknown-linux-gnu` with the devkitA64 linker and
libounce's shared specs, converted to an NRO with `elf2nro`. Rust has no
libounce target, so the glibc functions std expects come from the `libounce`
feature (see [newlib shims](#newlib-shims)).

Every undefined symbol of the core is checked against libounce and libstdc++
before the NRO is produced, so a missing runtime function fails the build
instead of the console. It has not been loaded on hardware; treat load
failures in RetroArch until console testing has happened as expected.

## Switch 1 (libnx)

RetroArch on Switch 1 does not load core files at runtime: each core NRO is a
RetroArch build with that core statically linked, assembled from
`<core>_libretro_libnx.a` (in upstream that is `make platform=libnx`). There is
no drop-in core file, so CI ships the static library itself:
`playdiaemu_libretro_libnx.a`, the input a Switch RetroArch build links into
its NRO.

The archive is built as `--crate-type staticlib` for
`aarch64-unknown-linux-gnu` (no target linker is involved) with the `libnx`
feature. Everything the archive leaves undefined must come from libnx, newlib
(`libc`, `libsysbase`, `libm`) or libgcc; anything else would only fail when
RetroArch links its NRO. It has not been linked into a RetroArch build or run
on a console yet.

## newlib shims

The devkitPro toolchains use newlib, while Rust's standard library expects the
glibc ABI, so both builds enable a shim module (`src/newlib.rs`, built by the
`libnx` or `libounce` feature): open flags, `struct stat` layout conversion,
errno, `getrandom` from the console's `randomGet`, futex waits as yields,
`statx` reported as unsupported so std falls back, `posix_memalign`,
`readv`/`writev` built from single `read`/`write` calls, and panics aborting
instead of unwinding (there is no unwinder).

Two conversions are also what make the filesystem usable from a core:

- `readdir64`: newlib's `struct dirent` is `{ u16 d_ino; u8 d_type;
  char d_name[256] }`, while std decodes the glibc layout. The shim repacks
  every entry (`src/switch_dirent.rs`, unit-tested on the host) so directory
  listing and exact-name matching work.
- `clock_gettime`: newlib answers `CLOCK_MONOTONIC` with `EINVAL` and
  `Instant::now()` panics, so monotonic clocks come from the system tick
  (19.2 MHz) and real time from `gettimeofday`.

On any target other than aarch64 Linux the features are a compile error, where
the shims cannot work.

## Known limitations

- Neither image has been run inside RetroArch on a console. The Switch 2 NRO
  has not been loaded anywhere yet.
- `mprotect` is a no-op: cores that generate or remap executable pages (JIT)
  cannot run on this build; a real port would need libnx's JIT API.
- There is no unwinder, so any panic aborts. Cores that rely on
  `catch_unwind` for recoverable panics need a per-core decision.
- `dirfd`/`fdopendir` are unsupported (newlib keeps `DIR` opaque), so
  recursive deletion through std (`remove_dir_all`) fails cleanly; listing
  directories works.

## Verification

- Switch 1: the archive was linked into a minimal libnx frontend NRO (the same
  libretro callbacks RetroArch uses) and run with a retail disc in an
  emulator. All 120 frames ran; the 248×216 XRGB8888 framebuffer CRC32
  (`bda525ed`) and the audio sample count (178,752 stereo frames) match the
  same disc in the host `--headless` player, and the captured frame is
  pixel-identical.
- Switch 2: builds and passes the symbol check in CI. No Switch 2 emulator is
  available to load the NRO, so it has not run at all yet.

Neither build has been exercised inside RetroArch on a console.

## Building locally

Both builds cross-compile to `aarch64-unknown-linux-gnu` and need devkitPro's
devkitA64; the Switch 2 build also needs libounce.

Switch 1 archive:

```bash
export RUSTFLAGS="-C target-cpu=cortex-a57"
cargo rustc --release --target aarch64-unknown-linux-gnu \
  -p playdiaemu-libretro --features libnx --crate-type staticlib
```

The archive lands at
`target/aarch64-unknown-linux-gnu/release/libplaydiaemu.a`.

Switch 2 NRO: with `OUNCE_SHARED=1` and `switch2vars.sh` sourced, the
remaining flags (devkitA64 linker, cortex-a78c, stub archives for the
libraries libounce does not ship, soname) live in the
`.libretro-rust-libounce-aarch64` job in `.gitlab-ci.yml`. The same job also
performs the symbol check and the `elf2nro` conversion.
