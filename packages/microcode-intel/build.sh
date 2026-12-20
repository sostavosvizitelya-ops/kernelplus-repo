#!/bin/sh
# Intel Linux Processor Microcode Data Files -> /lib/firmware/intel-ucode.
set -eu
. ../../scripts/lib.sh

URL="https://github.com/intel/Intel-Linux-Processor-Microcode-Data-Files/archive/refs/heads/main.tar.gz"
TARBALL=$(fetch_cached "$URL" "intel-ucode-main.tar.gz")

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
tar -xzf "$TARBALL" -C "$TMP"
SRC=$(find "$TMP" -maxdepth 1 -type d -name 'Intel-Linux-Processor-Microcode-Data-Files-*' | head -1)
[ -n "$SRC" ] || { echo "intel-ucode: archive directory not found" >&2; exit 1; }

mkdir -p root/lib/firmware/intel-ucode
cp -a "$SRC/intel-ucode/." root/lib/firmware/intel-ucode/
if [ -f "$SRC/releasenote" ]; then
    cp -f "$SRC/releasenote" root/lib/firmware/intel-ucode/releasenote
fi
