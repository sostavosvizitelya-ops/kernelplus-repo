#!/bin/sh
# GPU firmware for amdgpu, i915 (Intel) and radeon.
set -eu
. ../../scripts/lib.sh

TARBALL=$(linux_firmware_tarball)

mkdir -p root/lib/firmware
tar -xzf "$TARBALL" -C root/lib/firmware --strip-components=1 --wildcards \
    'linux-firmware-*/amdgpu/*' \
    'linux-firmware-*/i915/*' \
    'linux-firmware-*/radeon/*'

[ -d root/lib/firmware/amdgpu ] || [ -d root/lib/firmware/i915 ] || {
    echo "linux-firmware-gpu: firmware directories not found" >&2
    exit 1
}
