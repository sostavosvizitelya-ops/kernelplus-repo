#!/bin/sh
# build-repo.sh — собрать все пакеты из packages/ в out/.
#
# Каждый рецепт packages/<имя>/ содержит PKGINFO и build.sh, который
# подготавливает дерево root/ (относительно каталога рецепта). После этого
# вызывается `kppm build`.
#
# Переменные:
#   KPPM          путь к kppm (по умолчанию <repo>/kppm)
#   OUT           папка вывода (по умолчанию <repo>/out)
#   KPPM_CACHE    кэш скачанных архивов (по умолчанию <repo>/.cache)
#   ONLY          список имён для сборки через пробел (опционально)

set -eu

ROOT_DIR=$(cd "$(dirname "$0")/.." && pwd)
KPPM=${KPPM:-$ROOT_DIR/kppm}
OUT=${OUT:-$ROOT_DIR/out}
KPPM_CACHE=${KPPM_CACHE:-$ROOT_DIR/.cache}
export KPPM_CACHE

if [ ! -x "$KPPM" ]; then
    echo "build-repo: не найден kppm: $KPPM" >&2
    echo "сначала: cargo build --release && cp target/release/kppm $ROOT_DIR/kppm" >&2
    exit 1
fi

mkdir -p "$OUT" "$KPPM_CACHE"

for dir in "$ROOT_DIR"/packages/*/; do
    [ -f "$dir/PKGINFO" ] || continue
    [ -f "$dir/build.sh" ] || continue

    name=$(sed -n 's/^name=//p' "$dir/PKGINFO" | head -1)
    version=$(sed -n 's/^version=//p' "$dir/PKGINFO" | head -1)
    [ -n "$name" ] || { echo "build-repo: нет name в $dir/PKGINFO" >&2; exit 1; }
    [ -n "$version" ] || { echo "build-repo: нет version в $dir/PKGINFO" >&2; exit 1; }

    if [ -n "${ONLY:-}" ]; then
        case " $ONLY " in
            *" $name "*) ;;
            *) continue ;;
        esac
    fi

    echo ""
    echo "==> $name $version"
    rc=0
    (
        cd "$dir"
        rm -rf root
        sh build.sh
    ) || rc=$?
    if [ "$rc" -eq 3 ]; then
        echo "    (пропущено: рецепт сообщил о невозможности сборки)"
        continue
    fi
    if [ "$rc" -ne 0 ]; then
        echo "build-repo: рецепт $name завершился с кодом $rc" >&2
        exit "$rc"
    fi
    "$KPPM" build "$dir" "$OUT/$name-$version.kpkg"
    rm -rf "$dir/root"
done

echo ""
echo "build-repo: готово, пакеты в $OUT"
