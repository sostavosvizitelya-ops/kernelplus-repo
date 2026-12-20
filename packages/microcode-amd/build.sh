#!/bin/sh
# amd-ucode from the official linux-firmware -> /lib/firmware/amd-ucode.
set -eu
. ../../scripts/lib.sh

TARBALL=$(linux_firmware_tarball)

mkdir -p root/lib/firmware
tar -xzf "$TARBALL" -C root/lib/firmware --strip-components=1 \
    --wildcards 'linux-firmware-*/amd-ucode/*'

[ -d root/lib/firmware/amd-ucode ] || {
    echo "microcode-amd: no amd-ucode in the archive" >&2
    exit 1
}
