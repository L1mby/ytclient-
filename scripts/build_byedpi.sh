#!/usr/bin/env bash
# Кросс-компиляция byedpi под Android (aarch64) с помощью NDK.
# Использование: NDK=/path/to/ndk ./scripts/build_byedpi.sh
set -euo pipefail

: "${NDK:?Укажите NDK=/path/to/ndk}"
API="${API:-24}"
OUT="${OUT:-dist}"

mkdir -p "$OUT"
if [ ! -d "$OUT/byedpi" ]; then
  git clone --depth 1 https://github.com/hufrea/byedpi "$OUT/byedpi"
fi

TARGET="aarch64-linux-android${API}-clang"
make -C "$OUT/byedpi" CC="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/$TARGET"
cp "$OUT/byedpi/byedpi" "$OUT/byedpi-android-aarch64"
echo "Готово: $OUT/byedpi-android-aarch64"

