# kppm — пакетный менеджер KernelPlus

Статический (musl) пакетный менеджер для дистрибутива KernelPlus.
Формат пакета `.kpkg` — `gzip(tar)` с `PKGINFO`, деревом `root/` и
необязательным `POSTINST`.

## Возможности

- `kppm build <dir> <out.kpkg>` — собрать пакет из `PKGINFO` + `root/`;
- `kppm install <file.kpkg>` — установить пакет (в `KPPM_ROOT`);
- `kppm remove <name>` / `kppm list` — удаление и список;
- `kppm search [query]` — доступные в репозитории пакеты из `$DB/INDEX`
  (фильтр по имени и описанию);
- `kppm sync` — скачать и объединить `INDEX` всех репозиториев из
  `$KPPM_ROOT/etc/kppm/repos` (или из URL по умолчанию);
- `kppm get <name>` — рекурсивно установить пакет со всеми зависимостями
  (проверка `sha256`, скачивание через `curl`/`wget`);
- `POSTINST` из архива сохраняется в `$DB/<name>.postinst` и выполняется
  через `/bin/sh` с `KPPM_ROOT` (например, `depmod -a`).

Переменные окружения: `KPPM_ROOT` (корень установки), `KPPM_DB` (база
установленных пакетов).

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

## Хранение пакетов (схема Prism Launcher)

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
python3 scripts/import-alpine.py musl busybox mc neovim xorg-server xfce4 xfce4-terminal mesa-dri-gallium
python3 scripts/mkindex.py out --output INDEX
```

`build-repo.sh` собирает все рецепты; `ONLY="bash microcode-intel"` ограничивает
список. `kernel-driver-example` без заголовков ядра пропускается (код 3).
Готовые `.kpkg` уходят в Release `packages`, `INDEX` — в `main`.

## CI

`.github/workflows/build.yml` собирает `kppm` и пакеты в Alpine (`musl`),
импортирует базовый набор из Alpine, проверяет `sync` + `get mc` через
локальный HTTP-сервер, публикует `.kpkg` в Release `packages` и коммитит
обновлённый `INDEX` в `main`.
