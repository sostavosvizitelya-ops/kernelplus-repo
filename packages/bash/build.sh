#!/bin/sh
# Сборка статического bash для KernelPlus.
set -eu
. ../../scripts/lib.sh

VER=$(pkg_version)
SRC="bash-$VER"
TARBALL=$(fetch_cached "https://ftp.gnu.org/gnu/bash/$SRC.tar.gz" "$SRC.tar.gz")

# Собираем во временном каталоге, чтобы исходники не попадали в рецепт.
BUILD=".build"
rm -rf "$BUILD"
mkdir -p "$BUILD"
tar -xzf "$TARBALL" -C "$BUILD"
cd "$BUILD/$SRC"
./configure --prefix=/usr \
    --without-bash-malloc \
    --disable-nls \
    --enable-static-link \
    LDFLAGS="-static"
make -j"$(nproc 2>/dev/null || echo 2)"
cd ../..

mkdir -p root/bin
install -m 0755 "$BUILD/$SRC/bash" root/bin/bash
strip root/bin/bash 2>/dev/null || true
ln -sf bash root/bin/sh
rm -rf "$BUILD"
