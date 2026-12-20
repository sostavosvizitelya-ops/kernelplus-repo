# Shared helpers for the packages/*/build.sh recipes.
# Sourced as: . ../../scripts/lib.sh

# fetch_cached URL NAME — download into the shared cache (KPPM_CACHE) and print the path.
fetch_cached() {
    url="$1"
    name="$2"
    cache="${KPPM_CACHE:-${TMPDIR:-/tmp}/kppm-cache}"
    mkdir -p "$cache"
    path="$cache/$name"
    if [ ! -s "$path" ]; then
        echo "==> download: $url" >&2
        if command -v curl >/dev/null 2>&1; then
            curl -fsSL --retry 3 -o "$path.part" "$url"
        elif command -v wget >/dev/null 2>&1; then
            wget -q -O "$path.part" "$url"
        else
            echo "curl or wget is required" >&2
            return 1
        fi
        mv "$path.part" "$path"
    fi
    printf '%s\n' "$path"
}

# linux_firmware_tarball — the latest official linux-firmware archive from kernel.org.
# LINUX_FIRMWARE_TARBALL=path lets you use an existing archive (offline/test).
linux_firmware_tarball() {
    if [ -n "${LINUX_FIRMWARE_TARBALL:-}" ]; then
        printf '%s\n' "$LINUX_FIRMWARE_TARBALL"
        return 0
    fi
    listing="https://www.kernel.org/pub/linux/kernel/firmware/"
    if command -v curl >/dev/null 2>&1; then
        latest=$(curl -fsSL "$listing" | grep -oE 'linux-firmware-[0-9]+\.tar\.gz' \
            | sort -uV | tail -1)
    else
        latest=$(wget -q -O - "$listing" | grep -oE 'linux-firmware-[0-9]+\.tar\.gz' \
            | sort -uV | tail -1)
    fi
    if [ -z "$latest" ]; then
        echo "failed to determine the linux-firmware version" >&2
        return 1
    fi
    fetch_cached "$listing$latest" "$latest"
}

# pkg_version — version= from the PKGINFO of the current recipe.
pkg_version() {
    sed -n 's/^version=//p' PKGINFO | head -1
}
