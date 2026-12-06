#!/bin/sh
# Шаблон упаковки модуля ядра.
#   KVER=<версия ядра> ./build.sh
# Если рядом с рецептом лежит собранный example.ko — он просто копируется.
# Если доступны заголовки ядра (/lib/modules/$KVER/build), модуль собирается.
set -eu

KVER="${KVER:-$(uname -r)}"
MOD="${MODULE:-example.ko}"

if [ ! -f "$MOD" ] && [ -f example.c ] && [ -d "/lib/modules/$KVER/build" ]; then
    make -C "/lib/modules/$KVER/build" M="$PWD" modules
fi
[ -f "$MOD" ] || {
    echo "kernel-driver-example: нет $MOD (KVER=$KVER)" >&2
    echo "постройте модуль или задайте MODULE=путь/к/модулю.ko" >&2
    # Код 3 — «пропустить без ошибки» для scripts/build-repo.sh.
    exit 3
}

mkdir -p "root/lib/modules/$KVER"
install -m 0644 "$MOD" "root/lib/modules/$KVER/$MOD"
