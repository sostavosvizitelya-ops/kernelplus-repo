#!/bin/sh
# Kernel module packaging template.
#   KVER=<kernel version> ./build.sh
# If a built example.ko is next to the recipe, it is simply copied.
# If kernel headers are available (/lib/modules/$KVER/build), the module is built.
set -eu

KVER="${KVER:-$(uname -r)}"
MOD="${MODULE:-example.ko}"

if [ ! -f "$MOD" ] && [ -f example.c ] && [ -d "/lib/modules/$KVER/build" ]; then
    make -C "/lib/modules/$KVER/build" M="$PWD" modules
fi
[ -f "$MOD" ] || {
    echo "kernel-driver-example: no $MOD (KVER=$KVER)" >&2
    echo "build the module or set MODULE=path/to/module.ko" >&2
    # Exit code 3 means "skip without error" for scripts/build-repo.sh.
    exit 3
}

mkdir -p "root/lib/modules/$KVER"
install -m 0644 "$MOD" "root/lib/modules/$KVER/$MOD"
