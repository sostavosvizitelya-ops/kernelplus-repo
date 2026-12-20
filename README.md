# kppm — пакетный менеджер KernelPlus

Статический (musl) пакетный менеджер для дистрибутива KernelPlus.
Формат пакета `.kpkg` — `gzip(tar)` с `PKGINFO`, деревом `root/` и
необязательным `POSTINST`.

## Возможности

- `kppm build <dir> <out.kpkg>` — собрать пакет из `PKGINFO` + `root/`;
- `kppm install <file.kpkg>|<name>` — установить локальный файл или пакет
  из репозитория со всеми зависимостями (в `KPPM_ROOT`);
- `kppm remove <name>` / `kppm list` — удаление и список;
- `kppm search [query]` — доступные в репозитории пакеты из `$DB/INDEX`
  (фильтр по имени и описанию); при отсутствии INDEX выполняется `sync`;
- `kppm sync` — скачать и объединить `INDEX` всех репозиториев из
  `$KPPM_ROOT/etc/kppm/repos` (или из URL по умолчанию);
- `kppm repo list` / `kppm repo add <url>` / `kppm repo remove <url|номер>` —
  управление списком подключённых репозиториев;
- `kppm get <name>` — рекурсивно установить пакет со всеми зависимостями
  (проверка `sha256`, скачивание через `curl`/`wget`; INDEX при отсутствии
  скачивается автоматически);
- `kppm upgrade [name...]` — обновить устаревшие пакеты и доустановить новые
  зависимости в правильном порядке;
- `POSTINST` из архива сохраняется в `$DB/<name>.postinst` и выполняется
  через `/bin/sh` с `KPPM_ROOT` (например, `depmod -a`).

Переменные окружения: `KPPM_ROOT` (корень установки), `KPPM_DB` (база
установленных пакетов).

## Свои репозитории

`kppm` поддерживает несколько репозиториев одновременно. Список URL `INDEX`
хранится в `$KPPM_ROOT/etc/kppm/repos` (по строке, `#` — комментарий) и
управляется командами:

```sh
kppm repo list
kppm repo add https://example.org/kernelplus/INDEX
kppm repo remove https://example.org/kernelplus/INDEX
kppm repo remove 2
kppm sync
```

Если файл пуст или отсутствует, используется встроенный репозиторий
KernelPlus. При добавлении через `kppm repo add` он сохраняется первым,
а новые репозитории дописываются в конец. При `sync`/поиске/установке
более поздний репозиторий перекрывает пакет с тем же именем из более
раннего. Поддерживаются схемы `http://`, `https://` и `file://`.

Собрать собственный репозиторий из готовых `.kpkg`:

```sh
python3 scripts/mkindex.py /path/to/pkgs \
    --base-url https://example.org/kernelplus --output INDEX
# выложить .kpkg и INDEX на HTTP(S)-сервер, затем:
kppm repo add https://example.org/kernelplus/INDEX
kppm sync
kppm search
```

## Метаданные

`PKGINFO`:

```
name=mc
version=4.8.32-r0
desc=Midnight Commander
deps=musl,ncurses-libs
```

`INDEX` — блоки, разделённые строкой `---`, с полями `name`, `version`,
`desc`, `deps`, `url` (прямая ссылка на `.kpkg`), `sha256`.

## Хранение пакетов

- `INDEX` и рецепты — в ветке `main` этого репозитория;
- бинарные `.kpkg` — в GitHub Releases с тегом `packages`.

## Скрипты

- `scripts/mkindex.py` — генерация `INDEX` из папки с `.kpkg`;
- `scripts/import-alpine.py` — импорт musl-пакетов Alpine (`main`/`community`)
  со всеми зависимостями в `.kpkg`;
- `scripts/build-repo.sh` — сборка всех рецептов из `packages/`;
- `scripts/lib.sh` — общие функции рецептов (кэш загрузок, linux-firmware).

Сборка kppm:

```sh
cargo build --release --target x86_64-unknown-linux-musl
cp target/x86_64-unknown-linux-musl/release/kppm ./kppm
```

Сборка репозитория:

```sh
sh scripts/build-repo.sh
python3 scripts/import-alpine.py --out out \
    musl busybox mc neovim xorg-server xfce4 xfce4-terminal mesa-dri-gallium \
    git vim emacs-nox nano htop tmux curl wget openssh sudo python3 gcc make \
    xinit xterm i3wm sway mousepad ristretto btrfs-progs iwd
python3 scripts/mkindex.py out --output INDEX
```

`build-repo.sh` собирает все рецепты; `ONLY="bash microcode-intel"` ограничивает
список. `kernel-driver-example` без заголовков ядра пропускается (код 3).
Готовые `.kpkg` уходят в Release `packages`, `INDEX` — в `main`.

## CI

`.github/workflows/build.yml` собирает `kppm` и пакеты в Alpine (`musl`),
импортирует базовый набор из Alpine (CLI, редакторы, X11/Wayland/Xfce,
сеть и инструменты сборки; полный список — в самом workflow), проверяет
`sync` + `get mc` через локальный HTTP-сервер, публикует `.kpkg` в
Release `packages` и коммитит обновлённый `INDEX` в `main`.
