#!/usr/bin/env python3
"""mkindex.py — text INDEX generator for kppm.

Scans a directory of built .kpkg files, reads PKGINFO from each archive,
computes sha256 and produces blocks:

    name=...
    version=...
    desc=...
    deps=...
    url=<BASE_URL>/<file>.kpkg
    sha256=...
    ---

Example:
    python3 scripts/mkindex.py out \
        --base-url https://github.com/USER/REPO/releases/download/packages \
        --output INDEX
"""

import argparse
import hashlib
import os
import sys
import tarfile

DEFAULT_BASE_URL = (
    "https://github.com/sostavosvizitelya-ops/kernelplus-repo"
    "/releases/download/packages"
)


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def read_pkginfo(archive):
    """Return a dict of PKGINFO fields (name, version, desc, deps, ...)."""
    with tarfile.open(archive, "r:gz") as tar:
        candidates = [
            m for m in tar.getmembers()
            if m.isfile() and os.path.basename(m.name) == "PKGINFO"
        ]
        if not candidates:
            return {}
        candidates.sort(key=lambda m: m.name.count("/"))
        raw = tar.extractfile(candidates[0]).read().decode("utf-8", "replace")

    info = {}
    for line in raw.splitlines():
        line = line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, value = line.split("=", 1)
        info[key.strip()] = value.strip().strip('"')
    return info


def normalized_deps(value):
    parts = []
    for item in value.replace(",", " ").split():
        item = item.strip()
        if item and item not in parts:
            parts.append(item)
    return ",".join(parts)


def main():
    ap = argparse.ArgumentParser(description="Generate INDEX from .kpkg files")
    ap.add_argument("packages_dir", help="directory with .kpkg files")
    ap.add_argument("--base-url", default=DEFAULT_BASE_URL,
                    help="base URL where the .kpkg files live (default: releases)")
    ap.add_argument("--output", "-o", default="INDEX",
                    help="where to write INDEX (default: ./INDEX)")
    args = ap.parse_args()

    if not os.path.isdir(args.packages_dir):
        sys.exit(f"mkindex: no such directory {args.packages_dir}")

    files = sorted(
        f for f in os.listdir(args.packages_dir) if f.endswith(".kpkg")
    )
    if not files:
        print(f"mkindex: no .kpkg files in {args.packages_dir}", file=sys.stderr)

    base = args.base_url.rstrip("/")
    blocks = []
    seen = {}
    for filename in files:
        path = os.path.join(args.packages_dir, filename)
        info = read_pkginfo(path)
        name = info.get("name", "")
        version = info.get("version", "")
        if not name or not version:
            print(f"mkindex: skipping {filename}: no name/version in PKGINFO",
                  file=sys.stderr)
            continue

        lines = [f"name={name}", f"version={version}"]
        if info.get("desc"):
            lines.append(f"desc={info['desc']}")
        deps = normalized_deps(info.get("deps", ""))
        if deps:
            lines.append(f"deps={deps}")
        lines.append(f"url={base}/{filename}")
        lines.append(f"sha256={sha256_file(path)}")
        if name in seen:
            print(f"mkindex: duplicate {name}: {filename} replaces "
                  f"{seen[name][0]}", file=sys.stderr)
            blocks[seen[name][1]] = None
        seen[name] = (filename, len(blocks))
        blocks.append("\n".join(lines) + "\n")
        print(f"  {name} {version}  {filename}", file=sys.stderr)

    blocks = [b for b in blocks if b is not None]
    with open(args.output, "w", encoding="utf-8") as f:
        f.write("---\n".join(blocks))

    print(f"mkindex: {len(blocks)} package(s) -> {args.output}", file=sys.stderr)


if __name__ == "__main__":
    main()
