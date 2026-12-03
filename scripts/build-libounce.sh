#!/usr/bin/env bash
# Nintendo Switch 2 (libounce) core, in the buildbot's libounce image:
# playdiaemu_libretro_libounce.nro in the current directory.
#
# Rust has no libounce target, so the core is built for aarch64-unknown-linux-gnu
# with the devkitA64 linker and libounce's shared specs; the glibc functions std
# expects come from the `libounce` feature (src/libounce.rs). std also asks for
# a few system libraries libounce does not split out: empty stand-ins satisfy
# the linker.
set -euo pipefail

export OUNCE_SHARED=1
# shellcheck disable=SC1091
source "$DEVKITPRO/switch2vars.sh"

stub=$(mktemp -d)
for lib in gcc_s util rt dl pthread; do
  ar rc "$stub/lib$lib.a"
done

flags="-C target-cpu=cortex-a78c -L $stub"
for f in $LDFLAGS; do flags="$flags -C link-arg=$f"; done
flags="$flags -C link-arg=-Wl,-soname,playdiaemu_libretro_libounce.nro"

RUSTFLAGS="$flags" cargo build --release --target aarch64-unknown-linux-gnu \
  -p playdiaemu-libretro --features libounce -j "${NUMPROC:-2}"

elf=target/aarch64-unknown-linux-gnu/release/libplaydiaemu.so
tools=$DEVKITPRO/devkitA64/bin/aarch64-none-elf

# Every symbol the core needs must be in libounce: anything else would only
# fail when the console loads it.
have=$(mktemp)
for lib in $(find "$DEVKITPRO/libounce" "$DEVKITPRO/portlibs/switch2" -name 'libounce.so*' -o -name 'libstdc++.so*'); do
  "$tools-nm" -D --defined-only "$lib" 2>/dev/null || true
done | sed 's/.* //;s/@.*//' | sort -u > "$have"
missing=$("$tools-nm" -D --undefined-only "$elf" | sed 's/.* //;s/@.*//' | sort -u | comm -23 - "$have")
if [ -n "$missing" ]; then
  echo "symbols libounce does not have:"
  echo "$missing"
  exit 1
fi

"$DEVKITPRO/tools/bin/elf2nro" "$elf" playdiaemu_libretro_libounce.nro
ls -l playdiaemu_libretro_libounce.nro
