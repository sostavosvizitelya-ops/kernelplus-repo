(function () {
  "use strict";

  var I18N = {
    ru: {
      "title": "KernelPlus a.27.3 — минималистичный классический Linux",
      "description": "KernelPlus — минималистичный классический Linux с BusyBox, статическим Rust-окружением, TUI-установщиком и собственным пакетным менеджером kppm. Текущая версия — a.27.3 (A-Alpha).",
      "skip": "Перейти к содержимому",
      "aria.nav": "Основная навигация",
      "nav.menuOpen": "Открыть меню",
      "nav.menuClose": "Закрыть меню",
      "nav.features": "Возможности",
      "nav.install": "Установка",
      "nav.packages": "Пакеты",
      "hero.eyebrow": "A-Alpha · релиз a.27.3",
      "hero.h1a": "Минималистичный",
      "hero.h1b": "классический Linux",
      "hero.lead": "KernelPlus — простая и предсказуемая система без лишних слоёв. Ядро Linux 7.3.7, статический BusyBox 1.38, TUI-установщик на Rust и собственный пакетный менеджер <code>kppm</code>.",
      "cta.download": "Скачать a.27.3",
      "cta.downloadMeta": "ISO · 90 МБ",
      "cta.sources": "Исходники и пакеты ↗",
      "facts.checksum": "контрольная сумма",
      "facts.loginLabel": "Вход",
      "terminal.body": "<span class=\"t-dim\">KernelPlus (/dev/tty1) — Kernel 7.3.7</span>\n<span class=\"t-dim\">---------------------------------------------</span>\n<span class=\"t-dim\"> Вход по умолчанию: root / root или user / user</span>\n\n<span class=\"t-green\">kernelplus login:</span> root\n<span class=\"t-green\">Password:</span>\n\n<span class=\"t-cyan\">root@kernelplus</span>:<span class=\"t-blue\">~</span># kfetch\n<span class=\"t-green\">KernelPlus</span> a.27.3 <span class=\"t-dim\">(A-Alpha)</span>\n<span class=\"t-dim\">OS:</span>      KernelPlus a.27.3\n<span class=\"t-dim\">Kernel:</span>  Linux 7.3.7 x86_64\n<span class=\"t-dim\">Shell:</span>   BusyBox ash 1.38\n<span class=\"t-dim\">FS:</span>      ext4 / btrfs\n<span class=\"t-dim\">Pkg:</span>     kppm 1.3.0\n\n<span class=\"t-cyan\">root@kernelplus</span>:<span class=\"t-blue\">~</span># kppm sync &amp;&amp; kppm get mc\n<span class=\"t-dim\">Синхронизация INDEX…</span>\n<span class=\"t-green\">Установлено 3 пакета: mc, musl, ncurses-libs</span>\n\n<span class=\"t-cyan\">root@kernelplus</span>:<span class=\"t-blue\">~</span># <span class=\"cursor\">█</span>",
      "strip.kernel": "ядро Linux",
      "strip.busybox": "BusyBox, без PAM",
      "strip.kppm": "kppm · 400+ пакетов",
      "strip.fs": "на выбор установщика",
      "features.kicker": "Возможности",
      "features.h2": "Всё нужное — ничего лишнего",
      "features.sub": "KernelPlus собирается из простых и понятных компонентов: статического BusyBox, статических Rust-утилит и ядра Linux с поддержкой btrfs.",
      "f1.title": "TUI-установщик",
      "f1.text": "Пошаговая установка в терминале: выбор диска, файловой системы, имени хоста и пользователей. Разметка MBR, загрузчик extlinux.",
      "f2.title": "ext4 или btrfs",
      "f2.text": "Файловая система выбирается при установке. btrfs встроен прямо в ядро (<code>CONFIG_BTRFS_FS=y</code>), <code>rootfstype=</code> прописывается в загрузчик и <code>fstab</code>.",
      "f3.title": "Пакетный менеджер kppm",
      "f3.text": "Статический бинарник на Rust: <code>install</code>, <code>remove</code>, <code>search</code>, <code>sync</code>, <code>get</code>, <code>upgrade</code>. Разрешение зависимостей, проверка SHA-256, <code>POSTINST</code>.",
      "f4.title": "Сеть из коробки",
      "f4.text": "Проводной интерфейс поднимается автоматически: DHCP, маршрут и <code>/etc/resolv.conf</code> настраиваются при загрузке. Ручной запуск — <code>kplus-net</code>.",
      "f5.title": "BusyBox без PAM",
      "f5.text": "Классический <code>getty</code> и <code>login</code>, SHA-512 пароли, консоль на <code>tty1</code> и <code>ttyS0</code>, кириллический шрифт в VGA-консоли.",
      "f6.title": "Статический стек",
      "f6.text": "Системные утилиты и установщик собраны под <code>x86_64-unknown-linux-musl</code>. Никаких динамических зависимостей у базовых инструментов.",
      "install.kicker": "Быстрый старт",
      "install.h2": "Запуск и установка",
      "install.sub": "Образ гибридный: загружается и на BIOS, и на UEFI. В Live-режиме доступен весь набор утилит и установщик <code>kplus-install</code>.",
      "step1.title": "Скачайте образ",
      "step1.text": "Получите <code>kernelplus-a.27.3-x86_64.iso</code> и при желании сверьте контрольную сумму:",
      "step2.title": "Запишите на USB или запустите в QEMU",
      "step3.title": "Войдите и установите систему",
      "step3.text": "В Live-режиме войдите как <code>root / root</code> или <code>user / user</code> и запустите установщик. Он создаст раздел, скопирует систему и настроит extlinux.",
      "note.requirements": "<strong>Требования:</strong> x86_64, не менее 1 ГБ ОЗУ для Live-режима и около 512 МБ на диске для установки.",
      "pkg.kicker": "Пакеты",
      "pkg.h2": "Репозиторий kppm",
      "pkg.sub": "Более 400 пакетов в формате <code>.kpkg</code>: окружения, редакторы, инструменты разработки, X11/Wayland и Xfce. <code>INDEX</code> и рецепты — в основной ветке репозитория, бинарные пакеты — в GitHub Releases.",
      "pkg.code": "kppm sync                # обновить INDEX репозитория\nkppm search editor       # поиск пакетов по имени и описанию\nkppm get mc              # установить пакет со всеми зависимостями\nkppm install ./app.kpkg  # установить локальный файл\nkppm upgrade             # обновить систему\nkppm list                # список установленных пакетов",
      "pkg.c1": "Разрешение зависимостей и порядок установки",
      "pkg.c2": "Проверка SHA-256 каждого пакета",
      "pkg.c3": "Автоматический <code>sync</code> при отсутствии <code>INDEX</code>",
      "pkg.c4": "Скрипты <code>POSTINST</code> после распаковки",
      "pkg.c5": "Пакеты из Alpine Linux (musl) и собственные рецепты",
      "dl.kicker": "Загрузка",
      "dl.sub": "A-Alpha · ядро Linux 7.3.7 · x86_64 · BIOS + UEFI · ISO ≈ 90 МБ",
      "dl.button": "Скачать ISO",
      "dl.notes": "Заметки о релизе ↗",
      "footer.meta": "Версия <strong>a.27.3</strong> (A-Alpha) · схема версий: <code>a</code> — Alpha, <code>27</code> — год, <code>2</code> — номер релиза в году.",
      "footer.releases": "Релизы",
      "footer.top": "Наверх ↑",
      "copy.aria": "Скопировать команду",
      "copy.ariaAll": "Скопировать команды",
      "copy.label": "Копировать",
      "copy.labelAll": "Копировать",
      "copy.done": "Скопировано",
      "copy.error": "Ошибка"
    },
    en: {
      "title": "KernelPlus a.27.3 — a minimalist classic Linux",
      "description": "KernelPlus is a minimalist classic Linux with BusyBox, a static Rust userland, a TUI installer and its own package manager kppm. Current version — a.27.3 (A-Alpha).",
      "skip": "Skip to content",
      "aria.nav": "Main navigation",
      "nav.menuOpen": "Open menu",
      "nav.menuClose": "Close menu",
      "nav.features": "Features",
      "nav.install": "Install",
      "nav.packages": "Packages",
      "hero.eyebrow": "A-Alpha · release a.27.3",
      "hero.h1a": "A minimalist",
      "hero.h1b": "classic Linux",
      "hero.lead": "KernelPlus is a simple, predictable system with no extra layers. Linux kernel 7.3.7, static BusyBox 1.38, a Rust TUI installer and its own package manager <code>kppm</code>.",
      "cta.download": "Download a.27.3",
      "cta.downloadMeta": "ISO · 90 MB",
      "cta.sources": "Sources & packages ↗",
      "facts.checksum": "checksum",
      "facts.loginLabel": "Login",
      "terminal.body": "<span class=\"t-dim\">KernelPlus (/dev/tty1) — Kernel 7.3.7</span>\n<span class=\"t-dim\">---------------------------------------------</span>\n<span class=\"t-dim\"> Default login: root / root or user / user</span>\n\n<span class=\"t-green\">kernelplus login:</span> root\n<span class=\"t-green\">Password:</span>\n\n<span class=\"t-cyan\">root@kernelplus</span>:<span class=\"t-blue\">~</span># kfetch\n<span class=\"t-green\">KernelPlus</span> a.27.3 <span class=\"t-dim\">(A-Alpha)</span>\n<span class=\"t-dim\">OS:</span>      KernelPlus a.27.3\n<span class=\"t-dim\">Kernel:</span>  Linux 7.3.7 x86_64\n<span class=\"t-dim\">Shell:</span>   BusyBox ash 1.38\n<span class=\"t-dim\">FS:</span>      ext4 / btrfs\n<span class=\"t-dim\">Pkg:</span>     kppm 1.3.0\n\n<span class=\"t-cyan\">root@kernelplus</span>:<span class=\"t-blue\">~</span># kppm sync &amp;&amp; kppm get mc\n<span class=\"t-dim\">Syncing INDEX…</span>\n<span class=\"t-green\">Installed 3 packages: mc, musl, ncurses-libs</span>\n\n<span class=\"t-cyan\">root@kernelplus</span>:<span class=\"t-blue\">~</span># <span class=\"cursor\">█</span>",
      "strip.kernel": "Linux kernel",
      "strip.busybox": "BusyBox, no PAM",
      "strip.kppm": "kppm · 400+ packages",
      "strip.fs": "chosen in the installer",
      "features.kicker": "Features",
      "features.h2": "Everything you need, nothing you don't",
      "features.sub": "KernelPlus is built from simple, understandable components: static BusyBox, static Rust tools and a Linux kernel with btrfs support.",
      "f1.title": "TUI installer",
      "f1.text": "Step-by-step terminal installation: pick a disk, a filesystem, a hostname and users. MBR partitioning and the extlinux bootloader.",
      "f2.title": "ext4 or btrfs",
      "f2.text": "Choose the filesystem during installation. btrfs is built into the kernel (<code>CONFIG_BTRFS_FS=y</code>), and <code>rootfstype=</code> is written to the bootloader config and <code>fstab</code>.",
      "f3.title": "kppm package manager",
      "f3.text": "A static Rust binary: <code>install</code>, <code>remove</code>, <code>search</code>, <code>sync</code>, <code>get</code>, <code>upgrade</code>. Dependency resolution, SHA-256 verification, <code>POSTINST</code>.",
      "f4.title": "Networking out of the box",
      "f4.text": "Wired interfaces come up automatically: DHCP, routes and <code>/etc/resolv.conf</code> are configured at boot. Run <code>kplus-net</code> to retry manually.",
      "f5.title": "BusyBox, no PAM",
      "f5.text": "Classic <code>getty</code> and <code>login</code>, SHA-512 passwords, consoles on <code>tty1</code> and <code>ttyS0</code>, with a Cyrillic font in the VGA console.",
      "f6.title": "Static stack",
      "f6.text": "System utilities and the installer are built for <code>x86_64-unknown-linux-musl</code>. No dynamic dependencies in the base tools.",
      "install.kicker": "Quick start",
      "install.h2": "Run and install",
      "install.sub": "The image is hybrid: it boots on both BIOS and UEFI. In Live mode you get the full set of tools and the <code>kplus-install</code> installer.",
      "step1.title": "Download the image",
      "step1.text": "Get <code>kernelplus-a.27.3-x86_64.iso</code> and optionally verify the checksum:",
      "step2.title": "Write to USB or run in QEMU",
      "step3.title": "Log in and install the system",
      "step3.text": "In Live mode log in as <code>root / root</code> or <code>user / user</code> and launch the installer. It creates a partition, copies the system and sets up extlinux.",
      "note.requirements": "<strong>Requirements:</strong> x86_64, at least 1 GB RAM for Live mode and about 512 MB of disk space for installation.",
      "pkg.kicker": "Packages",
      "pkg.h2": "The kppm repository",
      "pkg.sub": "Over 400 packages in the <code>.kpkg</code> format: desktops, editors, development tools, X11/Wayland and Xfce. <code>INDEX</code> and recipes live in the main branch; binary packages are in GitHub Releases.",
      "pkg.code": "kppm sync                # refresh the repository INDEX\nkppm search editor       # search packages by name and description\nkppm get mc              # install a package with all dependencies\nkppm install ./app.kpkg  # install a local package file\nkppm upgrade             # upgrade the system\nkppm list                # list installed packages",
      "pkg.c1": "Dependency resolution and install order",
      "pkg.c2": "SHA-256 verification for every package",
      "pkg.c3": "Automatic <code>sync</code> when <code>INDEX</code> is missing",
      "pkg.c4": "<code>POSTINST</code> scripts run after unpacking",
      "pkg.c5": "Alpine Linux (musl) packages and custom recipes",
      "dl.kicker": "Download",
      "dl.sub": "A-Alpha · Linux kernel 7.3.7 · x86_64 · BIOS + UEFI · ISO ≈ 90 MB",
      "dl.button": "Download ISO",
      "dl.notes": "Release notes ↗",
      "footer.meta": "Version <strong>a.27.3</strong> (A-Alpha) · version scheme: <code>a</code> — Alpha, <code>27</code> — year, <code>3</code> — release number of the year.",
      "footer.releases": "Releases",
      "footer.top": "Back to top ↑",
      "copy.aria": "Copy command",
      "copy.ariaAll": "Copy commands",
      "copy.label": "Copy",
      "copy.labelAll": "Copy",
      "copy.done": "Copied",
      "copy.error": "Error"
    }
  };

  var STORAGE_KEY = "kp-lang";
  var currentLang = "ru";

  function t(key) {
    var dict = I18N[currentLang] || I18N.ru;
    return Object.prototype.hasOwnProperty.call(dict, key) ? dict[key] : (I18N.ru[key] || "");
  }

  function applyLang(lang) {
    if (!I18N[lang]) lang = "ru";
    currentLang = lang;
    document.documentElement.lang = lang;

    document.title = t("title");
    var desc = document.querySelector('meta[name="description"]');
    if (desc) desc.setAttribute("content", t("description"));
    var ogTitle = document.querySelector('meta[property="og:title"]');
    if (ogTitle) ogTitle.setAttribute("content", "KernelPlus a.27.3");
    var ogDesc = document.querySelector('meta[property="og:description"]');
    if (ogDesc) ogDesc.setAttribute("content", t("description"));

    document.querySelectorAll("[data-i18n]").forEach(function (el) {
      el.textContent = t(el.getAttribute("data-i18n"));
    });
    document.querySelectorAll("[data-i18n-html]").forEach(function (el) {
      el.innerHTML = t(el.getAttribute("data-i18n-html"));
    });
    document.querySelectorAll("[data-i18n-aria]").forEach(function (el) {
      el.setAttribute("aria-label", t(el.getAttribute("data-i18n-aria")));
    });

    var toggleBtn = document.getElementById("nav-toggle");
    if (toggleBtn) {
      var open = toggleBtn.getAttribute("aria-expanded") === "true";
      toggleBtn.setAttribute("aria-label", t(open ? "nav.menuClose" : "nav.menuOpen"));
    }

    document.querySelectorAll(".lang-switch button").forEach(function (btn) {
      var active = btn.getAttribute("data-lang") === lang;
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-pressed", String(active));
    });

    try { localStorage.setItem(STORAGE_KEY, lang); } catch (e) { /* ignore */ }
  }

  // Выбор языка: сохранённый → ?lang= → язык браузера → ru
  var initial = "ru";
  try {
    var saved = localStorage.getItem(STORAGE_KEY);
    var urlLang = new URLSearchParams(window.location.search).get("lang");
    if (saved && I18N[saved]) {
      initial = saved;
    } else if (urlLang && I18N[urlLang]) {
      initial = urlLang;
    } else if (navigator.language && !/^ru\b/i.test(navigator.language)) {
      initial = "en";
    }
  } catch (e) { /* ignore */ }
  applyLang(initial);

  document.querySelectorAll(".lang-switch button").forEach(function (btn) {
    btn.addEventListener("click", function () {
      applyLang(btn.getAttribute("data-lang"));
    });
  });

  // Мобильное меню
  var toggle = document.getElementById("nav-toggle");
  var links = document.getElementById("nav-links");
  if (toggle && links) {
    toggle.addEventListener("click", function () {
      var open = links.classList.toggle("open");
      toggle.setAttribute("aria-expanded", String(open));
      toggle.setAttribute("aria-label", t(open ? "nav.menuClose" : "nav.menuOpen"));
    });
    links.addEventListener("click", function (e) {
      if (e.target.tagName === "A") {
        links.classList.remove("open");
        toggle.setAttribute("aria-expanded", "false");
        toggle.setAttribute("aria-label", t("nav.menuOpen"));
      }
    });
  }

  // Кнопки «Копировать» у блоков кода
  function fallbackCopy(text) {
    var ta = document.createElement("textarea");
    ta.value = text;
    ta.setAttribute("readonly", "");
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    document.body.appendChild(ta);
    ta.select();
    var ok = false;
    try { ok = document.execCommand("copy"); } catch (e) { ok = false; }
    document.body.removeChild(ta);
    return ok;
  }

  document.querySelectorAll(".copy").forEach(function (btn) {
    btn.addEventListener("click", function () {
      var code = btn.parentElement.querySelector("code");
      if (!code) return;
      var text = code.innerText;
      var key = btn.getAttribute("data-i18n") || "copy.label";
      var done = function (ok) {
        btn.textContent = t(ok ? "copy.done" : "copy.error");
        btn.classList.toggle("done", ok);
        setTimeout(function () {
          btn.textContent = t(key);
          btn.classList.remove("done");
        }, 1800);
      };
      if (navigator.clipboard && window.isSecureContext) {
        navigator.clipboard.writeText(text).then(function () { done(true); }, function () { done(fallbackCopy(text)); });
      } else {
        done(fallbackCopy(text));
      }
    });
  });
})();
