#!/bin/sh
# Wi-Fi/Ethernet and other firmware except GPU and AMD microcode.
set -eu
. ../../scripts/lib.sh

TARBALL=$(linux_firmware_tarball)

mkdir -p root/lib/firmware
tar -xzf "$TARBALL" -C root/lib/firmware --strip-components=1 \
    --exclude='linux-firmware-*/amd-ucode/*' \
    --exclude='linux-firmware-*/amdgpu/*' \
    --exclude='linux-firmware-*/i915/*' \
    --exclude='linux-firmware-*/xe/*' \
    --exclude='linux-firmware-*/radeon/*' \
    --exclude='linux-firmware-*/nouveau/*' \
    --exclude='linux-firmware-*/nvidia/*'

# linux-firmware service texts and scripts are not needed in the package.
rm -rf root/lib/firmware/linux-firmware-* 2>/dev/null || true
for n in WHENCE LICENSE LICENSE.* README README.* Makefile configure \
         copy-firmware.sh link-firmware.sh dedup-firmware.sh \
         check_whence.py .gitignore; do
    rm -rf "root/lib/firmware/$n"
done

# --exclude leaves empty directories of the excluded sets — remove them.
find root/lib/firmware -mindepth 1 -depth -type d -empty -exec rmdir {} \; \
    2>/dev/null || true
