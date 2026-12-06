# Общие функции для рецептов packages/*/build.sh.
# Подключается как: . ../../scripts/lib.sh

# fetch_cached URL ИМЯ — скачать в общий кэш (KPPM_CACHE) и вывести путь.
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
            echo "нужен curl или wget" >&2
            return 1
        fi
        mv "$path.part" "$path"
    fi
    printf '%s\n' "$path"
}

# linux_firmware_tarball — последний официальный архив linux-firmware с kernel.org.
# LINUX_FIRMWARE_TARBALL=путь позволяет подставить готовый архив (офлайн/тест).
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
        echo "не удалось определить версию linux-firmware" >&2
        return 1
    fi
    fetch_cached "$listing$latest" "$latest"
}

# pkg_version — version= из PKGINFO текущего рецепта.
pkg_version() {
    sed -n 's/^version=//p' PKGINFO | head -1
}
