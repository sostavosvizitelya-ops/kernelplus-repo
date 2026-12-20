#!/bin/sh
# build-repo.sh — build every package from packages/ into out/.
#
# Each recipe packages/<name>/ contains PKGINFO and build.sh, which prepares
# the root/ tree (relative to the recipe directory). Then `kppm build` is
# called.
#
# Variables:
#   KPPM          path to kppm (default <repo>/kppm)
#   OUT           output directory (default <repo>/out)
#   KPPM_CACHE    cache of downloaded archives (default <repo>/.cache)
#   ONLY          space-separated list of names to build (optional)

set -eu

ROOT_DIR=$(cd "$(dirname "$0")/.." && pwd)
KPPM=${KPPM:-$ROOT_DIR/kppm}
OUT=${OUT:-$ROOT_DIR/out}
KPPM_CACHE=${KPPM_CACHE:-$ROOT_DIR/.cache}
export KPPM_CACHE

if [ ! -x "$KPPM" ]; then
    echo "build-repo: kppm not found: $KPPM" >&2
    echo "first run: cargo build --release && cp target/release/kppm $ROOT_DIR/kppm" >&2
    exit 1
fi

mkdir -p "$OUT" "$KPPM_CACHE"

for dir in "$ROOT_DIR"/packages/*/; do
    [ -f "$dir/PKGINFO" ] || continue
    [ -f "$dir/build.sh" ] || continue

    name=$(sed -n 's/^name=//p' "$dir/PKGINFO" | head -1)
    version=$(sed -n 's/^version=//p' "$dir/PKGINFO" | head -1)
    [ -n "$name" ] || { echo "build-repo: no name in $dir/PKGINFO" >&2; exit 1; }
    [ -n "$version" ] || { echo "build-repo: no version in $dir/PKGINFO" >&2; exit 1; }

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
        echo "    (skipped: the recipe reported that it cannot be built)"
        continue
    fi
    if [ "$rc" -ne 0 ]; then
        echo "build-repo: recipe $name exited with code $rc" >&2
        exit "$rc"
    fi
    "$KPPM" build "$dir" "$OUT/$name-$version.kpkg"
    rm -rf "$dir/root"
done

echo ""
echo "build-repo: done, packages in $OUT"
