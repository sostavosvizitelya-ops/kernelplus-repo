# kppm — the KernelPlus package manager

A static (musl) package manager for the KernelPlus distribution.
The `.kpkg` package format is `gzip(tar)` with `PKGINFO`, a `root/` tree and
an optional `POSTINST`.

## Features

- `kppm build <dir> <out.kpkg>` — build a package from `PKGINFO` + `root/`;
- `kppm install <file.kpkg>|<name>` — install a local file or a package from
  the repository together with all dependencies (into `KPPM_ROOT`);
- `kppm remove <name>` / `kppm list` — remove and list packages;
- `kppm search [query]` — packages available in the repository from `$DB/INDEX`
  (filtered by name and description); runs `sync` when INDEX is missing;
- `kppm sync` — download and merge the `INDEX` of every repository listed in
  `$KPPM_ROOT/etc/kppm/repos` (or the default URL);
- `kppm repo list` / `kppm repo add <url>` / `kppm repo remove <url|number>` —
  manage the list of connected repositories;
- `kppm get <name>` — recursively install a package with all dependencies
  (`sha256` verification, downloads via `curl`/`wget`; INDEX is fetched
  automatically when missing);
- `kppm upgrade [name...]` — upgrade outdated packages and install new
  dependencies in the right order;
- the `POSTINST` from the archive is saved to `$DB/<name>.postinst` and executed
  through `/bin/sh` with `KPPM_ROOT` set (for example `depmod -a`).

Environment variables: `KPPM_ROOT` (install root), `KPPM_DB` (installed
package database).

## Custom repositories

`kppm` supports several repositories at once. The list of `INDEX` URLs is kept
in `$KPPM_ROOT/etc/kppm/repos` (one per line, `#` starts a comment) and managed
with these commands:

```sh
kppm repo list
kppm repo add https://example.org/kernelplus/INDEX
kppm repo remove https://example.org/kernelplus/INDEX
kppm repo remove 2
kppm sync
```

If the file is empty or missing, the built-in KernelPlus repository is used.
When a repository is added with `kppm repo add`, it is stored first and new
repositories are appended at the end. On `sync`/search/install a later
repository overrides a package with the same name from an earlier one.
The `http://`, `https://` and `file://` schemes are supported.

Building your own repository from ready-made `.kpkg` files:

```sh
python3 scripts/mkindex.py /path/to/pkgs \
    --base-url https://example.org/kernelplus --output INDEX
# publish the .kpkg files and INDEX on an HTTP(S) server, then:
kppm repo add https://example.org/kernelplus/INDEX
kppm sync
kppm search
```

## Metadata

`PKGINFO`:

```
name=mc
version=4.8.32-r0
desc=Midnight Commander
deps=musl,ncurses-libs
```

`INDEX` — blocks separated by a `---` line with the fields `name`, `version`,
`desc`, `deps`, `url` (direct link to the `.kpkg`), `sha256`.

## Package storage

- `INDEX` and the recipes live in the `main` branch of this repository;
- binary `.kpkg` files live in GitHub Releases under the `packages` tag.

## Scripts

- `scripts/mkindex.py` — generate `INDEX` from a directory of `.kpkg` files;
- `scripts/import-alpine.py` — import Alpine (`main`/`community`) musl packages
  with all dependencies as `.kpkg`;
- `scripts/build-repo.sh` — build every recipe from `packages/`;
- `scripts/lib.sh` — shared recipe helpers (download cache, linux-firmware).

Building kppm:

```sh
cargo build --release --target x86_64-unknown-linux-musl
cp target/x86_64-unknown-linux-musl/release/kppm ./kppm
```

Building the repository:

```sh
sh scripts/build-repo.sh
python3 scripts/import-alpine.py --out out \
    musl busybox mc neovim xorg-server xfce4 xfce4-terminal mesa-dri-gallium \
    git vim emacs-nox nano htop tmux curl wget openssh sudo python3 gcc make \
    xinit xterm i3wm sway mousepad ristretto btrfs-progs iwd
python3 scripts/mkindex.py out --output INDEX
```

`build-repo.sh` builds every recipe; `ONLY="bash microcode-intel"` limits the
list. `kernel-driver-example` is skipped when kernel headers are missing
(exit code 3). Ready `.kpkg` files go to the `packages` Release, `INDEX` goes
to `main`.

## CI

`.github/workflows/build.yml` builds `kppm` and the packages in Alpine (`musl`),
imports a base set from Alpine (CLI tools, editors, X11/Wayland/Xfce, network
and build tools; the full list is in the workflow itself), checks `sync` +
`get mc` through a local HTTP server, publishes the `.kpkg` files to the
`packages` Release and commits the updated `INDEX` to `main`.
