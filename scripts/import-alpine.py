#!/usr/bin/env python3
"""import-alpine.py — import ready-made musl packages from Alpine Linux as .kpkg.

Downloads APKINDEX.tar.gz from main/community for x86_64, resolves
transitive dependencies, unpacks .apk into root/, strips Alpine service
files, generates PKGINFO and builds the packages with `kppm build`.

Example:
    python3 scripts/import-alpine.py musl busybox mc neovim \
        xorg-server xfce4 xfce4-terminal mesa-dri-gallium
"""

import argparse
import gzip
import os
import shutil
import subprocess
import sys
import tarfile
import urllib.request

ALPINE_MIRROR = "https://dl-cdn.alpinelinux.org/alpine"
SERVICE_FILES = (".PKGINFO", ".trigger")
SERVICE_PREFIXES = (".SIGN", ".pre-", ".post-")


def fetch(url, dest, retries=3):
    """Download url into dest (with cache); return dest."""
    if os.path.isfile(dest) and os.path.getsize(dest) > 0:
        return dest
    os.makedirs(os.path.dirname(dest) or ".", exist_ok=True)
    tmp = dest + ".part"
    last = None
    for attempt in range(1, retries + 1):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "kppm-import/1.0"})
            with urllib.request.urlopen(req, timeout=120) as r, open(tmp, "wb") as f:
                shutil.copyfileobj(r, f)
            os.replace(tmp, dest)
            return dest
        except Exception as e:  # noqa: BLE001
            last = e
            print(f"  ! {url}: attempt {attempt}/{retries}: {e}", file=sys.stderr)
    if os.path.exists(tmp):
        os.remove(tmp)
    raise RuntimeError(f"failed to download {url}: {last}")


def strip_version(token):
    # Strip the version constraint at the earliest operator:
    # "exo>=4.20" -> "exo", "bash=5.3.9-r2" -> "bash".
    cut = len(token)
    for op in ("=", "~", "<", ">"):
        i = token.find(op)
        if i >= 0 and i < cut:
            cut = i
    return token[:cut]


def parse_apkindex(text, repo):
    packages = {}
    for block in text.split("\n\n"):
        fields = {}
        for line in block.splitlines():
            if len(line) < 2 or line[0] == "#" or line[1] != ":":
                continue
            fields.setdefault(line[0], []).append(line[2:])
        name = (fields.get("P") or [""])[0]
        if not name:
            continue
        packages[name] = {
            "name": name,
            "version": (fields.get("V") or [""])[0],
            "desc": (fields.get("T") or [""])[0],
            "deps": " ".join(fields.get("D") or []).split(),
            "provides": " ".join(fields.get("p") or []).split(),
            "repo": repo,
        }
    return packages


class Resolver:
    def __init__(self, packages):
        self.packages = packages
        self.provides = {}
        for name, pkg in packages.items():
            self.provides.setdefault(name, name)
            for prov in pkg["provides"]:
                self.provides.setdefault(strip_version(prov), name)
        # it is also useful to resolve "cmd:" and "so:" through the package name
        self.order = []
        self.seen = set()
        self.stack = []
        self.missing = set()

    def lookup(self, token):
        if token in self.packages:
            return token
        if token in self.provides:
            return self.provides[token]
        base = strip_version(token)
        if base in self.packages:
            return base
        return self.provides.get(base)

    def resolve(self, token):
        # In Alpine a dependency prefixed with "!" is a conflict, not a dependency.
        if not token or token.startswith("!"):
            return
        name = self.lookup(token)
        if name is None:
            self.missing.add(token)
            return
        if name in self.seen:
            return
        if name in self.stack:
            print(f"  ! dependency cycle, breaking: "
                  f"{' -> '.join(self.stack + [name])}", file=sys.stderr)
            return
        pkg = self.packages[name]
        self.stack.append(name)
        for dep in pkg["deps"]:
            self.resolve(dep)
        self.stack.pop()
        self.seen.add(name)
        self.order.append(pkg)

    def direct_deps(self, pkg):
        out = []
        for dep in pkg["deps"]:
            if not dep or dep.startswith("!"):
                continue
            name = self.lookup(dep)
            if name and name != pkg["name"] and name not in out:
                out.append(name)
        return out


def safe_members(tar):
    for m in tar.getmembers():
        name = m.name
        while name.startswith("./"):
            name = name[2:]
        if not name or name.startswith("/") or ".." in name.split("/"):
            continue
        m.name = name
        yield m


def extract_apk(apk_path, dest):
    os.makedirs(dest, exist_ok=True)
    with tarfile.open(apk_path, "r:gz") as tar:
        members = list(safe_members(tar))
        try:
            tar.extractall(dest, members=members, filter="tar")
        except TypeError:  # Python < 3.12
            tar.extractall(dest, members=members)

    # Alpine service files live at the root of the archive.
    for entry in list(os.listdir(dest)):
        p = os.path.join(dest, entry)
        if not os.path.isfile(p):
            continue
        if entry in SERVICE_FILES or entry.startswith(SERVICE_PREFIXES):
            os.remove(p)


def main():
    ap = argparse.ArgumentParser(description="Import Alpine packages as .kpkg")
    ap.add_argument("packages", nargs="+", help="Alpine package names")
    ap.add_argument("--out", default="out", help="directory for .kpkg files (default: out)")
    ap.add_argument("--work", default=".import-work", help="work directory")
    ap.add_argument("--branch", default="latest-stable",
                    help="Alpine branch (default: latest-stable)")
    ap.add_argument("--arch", default="x86_64")
    ap.add_argument("--repos", default="main community",
                    help="space-separated repositories")
    ap.add_argument("--kppm", default=None, help="path to kppm (default: ./kppm)")
    ap.add_argument("--keep", action="store_true", help="keep the unpacked tree")
    args = ap.parse_args()

    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    kppm = args.kppm or os.path.join(root, "kppm")
    if not os.path.isfile(kppm):
        sys.exit(f"import-alpine: kppm not found: {kppm} (build it first)")

    repos = args.repos.split()
    cache = os.path.join(args.work, "cache")
    os.makedirs(cache, exist_ok=True)
    os.makedirs(args.out, exist_ok=True)

    packages = {}
    for repo in repos:
        base = f"{ALPINE_MIRROR}/{args.branch}/{repo}/{args.arch}"
        dest = os.path.join(cache, f"APKINDEX-{repo}-{args.arch}.tar.gz")
        print(f"== Alpine index: {repo}")
        fetch(f"{base}/APKINDEX.tar.gz", dest)
        with gzip.open(dest, "rb") as f:
            text = f.read().decode("utf-8", "replace")
        found = parse_apkindex(text, base)
        for name, pkg in found.items():
            packages.setdefault(name, pkg)
        print(f"   {len(found)} package(s)")

    resolver = Resolver(packages)
    for name in args.packages:
        if name not in packages:
            sys.exit(f"import-alpine: package '{name}' not found in {args.repos}")
        resolver.resolve(name)

    if resolver.missing:
        print("   warning, unresolved virtual dependencies:",
              file=sys.stderr)
        for token in sorted(resolver.missing):
            print(f"     - {token}", file=sys.stderr)

    print(f"== to build: {len(resolver.order)} package(s)")
    for pkg in resolver.order:
        name, version = pkg["name"], pkg["version"]
        filename = f"{name}-{version}.apk"
        url = f"{pkg['repo']}/{filename}"
        apk = os.path.join(cache, filename)
        try:
            fetch(url, apk)
        except RuntimeError as e:
            print(f"  ! skipping {name}: {e}", file=sys.stderr)
            continue

        workdir = os.path.join(args.work, name)
        if os.path.isdir(workdir):
            shutil.rmtree(workdir)
        try:
            extract_apk(apk, os.path.join(workdir, "root"))
        except Exception as e:  # noqa: BLE001
            print(f"  ! unpacking {filename}: {e}", file=sys.stderr)
            shutil.rmtree(workdir, ignore_errors=True)
            continue

        deps = resolver.direct_deps(pkg)
        pkginfo = [
            f"name={name}",
            f"version={version}",
            f"desc={pkg['desc'] or ('Alpine ' + name)}",
        ]
        if deps:
            pkginfo.append("deps=" + ",".join(deps))
        with open(os.path.join(workdir, "PKGINFO"), "w", encoding="utf-8") as f:
            f.write("\n".join(pkginfo) + "\n")

        outfile = os.path.join(args.out, f"{name}-{version}.kpkg")
        subprocess.run([kppm, "build", workdir, outfile], check=True)
        if not args.keep:
            shutil.rmtree(workdir, ignore_errors=True)

    print(f"== done: {args.out}")


if __name__ == "__main__":
    main()
