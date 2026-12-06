// kppm — KernelPlus Package Manager
// Формат пакета .kpkg: gzip(tar), внутри PKGINFO, root/<дерево для /> и
// необязательный POSTINST.
// Сборка: cargo build --release --target x86_64-unknown-linux-musl
//
// Сеть и хеши — через системные curl/wget и sha256sum, без тяжёлых крейтов.

use std::env;
use std::fs;
use std::io::{self, BufReader, BufWriter, Write};
use std::os::unix::fs as unixfs;
use std::path::{Component, Path, PathBuf};
use std::process::{exit, Command};

const VERSION: &str = "1.2";

// Репозиторий по умолчанию: INDEX в ветке main.
const DEFAULT_INDEX_URL: &str =
    "https://raw.githubusercontent.com/sostavosvizitelya-ops/kernelplus-repo/main/INDEX";

fn usage() {
    eprintln!("KernelPlus Package Manager (kppm) {}", VERSION);
    eprintln!("usage:");
    eprintln!("  kppm build <dir> <out.kpkg>   собрать пакет из папки (PKGINFO + root/)");
    eprintln!("  kppm install <file.kpkg>      установить пакет в /");
    eprintln!("  kppm remove <name>            удалить пакет");
    eprintln!("  kppm list                     список установленных пакетов");
    eprintln!("  kppm search [query]           доступные в репозитории пакеты (INDEX)");
    eprintln!("  kppm sync                     скачать INDEX всех репозиториев");
    eprintln!("  kppm get <name>               установить пакет со всеми зависимостями");
}

fn die(msg: &str) -> ! {
    eprintln!("kppm: {}", msg);
    exit(1);
}

// Корень установки (для отладки можно переопределить KPPM_ROOT).
fn root() -> PathBuf {
    env::var_os("KPPM_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

// База данных (по умолчанию $ROOT/var/lib/kppm/installed, либо KPPM_DB).
fn db_dir() -> PathBuf {
    if let Some(d) = env::var_os("KPPM_DB") {
        PathBuf::from(d)
    } else {
        root().join("var/lib/kppm/installed")
    }
}

fn repos_file() -> PathBuf {
    root().join("etc/kppm/repos")
}

#[derive(Clone, Default)]
struct PkgInfo {
    name: String,
    version: String,
    desc: String,
    deps: Vec<String>,
    url: String,
    sha256: String,
}

fn parse_deps(v: &str) -> Vec<String> {
    let mut out = Vec::new();
    for item in v.split(|c: char| c == ',' || c.is_whitespace()) {
        let item = item.trim();
        if !item.is_empty() && !out.iter().any(|d| d == item) {
            out.push(item.to_string());
        }
    }
    out
}

fn parse_pkginfo(text: &str) -> PkgInfo {
    let mut info = PkgInfo::default();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (k, v) = if let Some(i) = line.find('=') {
            (&line[..i], &line[i + 1..])
        } else if let Some(i) = line.find(':') {
            (&line[..i], &line[i + 1..])
        } else {
            (line, "")
        };
        let k = k.trim();
        let v = v.trim().trim_matches('"');
        match k {
            "name" => info.name = v.to_string(),
            "version" => info.version = v.to_string(),
            "desc" | "description" => info.desc = v.to_string(),
            "deps" | "depends" => info.deps = parse_deps(v),
            "url" => info.url = v.to_string(),
            "sha256" | "sha256sum" => info.sha256 = v.to_string(),
            _ => {}
        }
    }
    info
}

// INDEX — блоки, разделённые строкой "---".
fn parse_index(text: &str) -> Vec<PkgInfo> {
    let mut out = Vec::new();
    let mut block = String::new();
    let flush = |block: &mut String, out: &mut Vec<PkgInfo>| {
        if block.trim().is_empty() {
            block.clear();
            return;
        }
        let info = parse_pkginfo(block);
        if !info.name.is_empty() {
            out.push(info);
        }
        block.clear();
    };
    for line in text.lines() {
        if line.trim() == "---" {
            flush(&mut block, &mut out);
        } else {
            block.push_str(line);
            block.push('\n');
        }
    }
    flush(&mut block, &mut out);
    out
}

fn format_index_entry(info: &PkgInfo) -> String {
    let mut s = format!("name={}\nversion={}\n", info.name, info.version);
    if !info.desc.is_empty() {
        s.push_str(&format!("desc={}\n", info.desc));
    }
    if !info.deps.is_empty() {
        s.push_str(&format!("deps={}\n", info.deps.join(",")));
    }
    if !info.url.is_empty() {
        s.push_str(&format!("url={}\n", info.url));
    }
    if !info.sha256.is_empty() {
        s.push_str(&format!("sha256={}\n", info.sha256));
    }
    s.push_str("---\n");
    s
}

// Адреса INDEX из $ROOT/etc/kppm/repos (по строке, # — комментарий).
fn index_urls() -> Vec<String> {
    let p = repos_file();
    let mut urls = Vec::new();
    if let Ok(text) = fs::read_to_string(&p) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            urls.push(line.to_string());
        }
    }
    if urls.is_empty() {
        urls.push(DEFAULT_INDEX_URL.to_string());
    }
    urls
}

fn safe_rel(p: &Path) -> bool {
    !p.as_os_str().is_empty() && p.components().all(|c| matches!(c, Component::Normal(_)))
}

fn make_temp() -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    env::temp_dir().join(format!("kppm-{}-{}", std::process::id(), nanos))
}

// ---------------------------------------------------------------------------
// Сеть и хеши через системные утилиты (curl/wget/sha256sum).
fn fetch(url: &str, dest: &Path) -> Result<(), String> {
    let _ = fs::remove_file(dest);
    let mut last_err = String::new();

    let attempts: [(&str, Vec<&str>); 2] = [
        ("curl", vec!["-fsSL", "--retry", "2", "-o"]),
        ("wget", vec!["-q", "-O"]),
    ];
    for (prog, mut args) in attempts {
        let dest_s = dest.to_string_lossy().to_string();
        args.push(&dest_s);
        args.push(url);
        match Command::new(prog).args(&args).output() {
            Ok(out) if out.status.success() => {
                if dest.is_file() {
                    return Ok(());
                }
                last_err = format!("{prog}: пустой ответ");
            }
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr);
                last_err = format!("{prog}: {}", err.trim().lines().last().unwrap_or("ошибка"));
            }
            Err(e) => last_err = format!("{prog}: {e}"),
        }
    }
    let _ = fs::remove_file(dest);
    Err(if last_err.is_empty() {
        "не удалось скачать".to_string()
    } else {
        last_err
    })
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let out = Command::new("sha256sum")
        .arg(path)
        .output()
        .map_err(|e| format!("sha256sum: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "sha256sum: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .next()
        .map(|s| s.to_lowercase())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "sha256sum: пустой вывод".to_string())
}

// ---------------------------------------------------------------------------
fn cmd_build(dir: &Path, out: &Path) {
    if !dir.is_dir() {
        die("папка пакета не найдена");
    }
    let info_path = dir.join("PKGINFO");
    if !info_path.is_file() {
        die("в папке нет PKGINFO");
    }
    if !dir.join("root").is_dir() {
        die("в папке нет каталога root/");
    }
    let text = fs::read_to_string(&info_path).unwrap_or_else(|e| die(&format!("PKGINFO: {e}")));
    let info = parse_pkginfo(&text);
    if info.name.is_empty() {
        die("PKGINFO: не указан name");
    }
    if info.version.is_empty() {
        die("PKGINFO: не указан version");
    }

    let file = fs::File::create(out).unwrap_or_else(|e| die(&format!("создать {}: {e}", out.display())));
    let enc = flate2::write::GzEncoder::new(BufWriter::new(file), flate2::Compression::default());
    let mut builder = tar::Builder::new(enc);
    // Симлинки пакуем как симлинки, даже если цель пока отсутствует в root/.
    builder.follow_symlinks(false);
    // В пакет попадают только PKGINFO, POSTINST и дерево root/ — прочие файлы
    // рецепта (исходники, объектники) остаются за бортом.
    builder
        .append_path_with_name(&info_path, "PKGINFO")
        .unwrap_or_else(|e| die(&format!("tar PKGINFO: {e}")));
    let postinst = dir.join("POSTINST");
    if postinst.is_file() {
        builder
            .append_path_with_name(&postinst, "POSTINST")
            .unwrap_or_else(|e| die(&format!("tar POSTINST: {e}")));
    }
    builder
        .append_dir_all("root", dir.join("root"))
        .unwrap_or_else(|e| die(&format!("tar root: {e}")));
    let enc = builder.into_inner().unwrap_or_else(|e| die(&format!("tar finish: {e}")));
    let mut w = enc.finish().unwrap_or_else(|e| die(&format!("gzip finish: {e}")));
    w.flush().unwrap_or_else(|e| die(&format!("flush: {e}")));

    println!("built: {} ({} {})", out.display(), info.name, info.version);
}

// ---------------------------------------------------------------------------
fn collect_entries(base: &Path, rel: &Path, out: &mut Vec<(PathBuf, PathBuf)>) -> io::Result<()> {
    let full = base.join(rel);
    let md = fs::symlink_metadata(&full)?;
    if md.file_type().is_symlink() {
        out.push((rel.to_path_buf(), full));
    } else if md.is_dir() {
        let mut names: Vec<_> = fs::read_dir(&full)?
            .filter_map(|e| e.ok())
            .map(|e| e.file_name())
            .collect();
        names.sort();
        for name in names {
            collect_entries(base, &rel.join(name), out)?;
        }
    } else if md.is_file() {
        out.push((rel.to_path_buf(), full));
    }
    Ok(())
}

fn install_tree(src_root: &Path, dest_root: &Path, files_out: &mut Vec<String>) -> io::Result<()> {
    let mut entries = Vec::new();
    collect_entries(src_root, Path::new(""), &mut entries)?;
    for (rel, src) in entries {
        if !safe_rel(&rel) {
            continue;
        }
        let dest = dest_root.join(&rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        let md = fs::symlink_metadata(&src)?;
        if md.file_type().is_symlink() {
            let target = fs::read_link(&src)?;
            let _ = fs::remove_file(&dest);
            unixfs::symlink(&target, &dest)?;
        } else {
            fs::copy(&src, &dest)?;
        }
        files_out.push(format!("/{}", rel.display()));
    }
    Ok(())
}

fn remove_pkg_files(name: &str) -> bool {
    let db = db_dir();
    let meta = db.join(format!("{name}.meta"));
    let files = db.join(format!("{name}.files"));
    let installed = meta.exists() || files.exists();
    if let Ok(text) = fs::read_to_string(&files) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let rel = line.trim_start_matches('/');
            let target = root().join(rel);
            let _ = fs::remove_file(target);
        }
    }
    let _ = fs::remove_file(meta);
    let _ = fs::remove_file(files);
    let _ = fs::remove_file(db.join(format!("{name}.postinst")));
    installed
}

fn is_installed(name: &str) -> bool {
    db_dir().join(format!("{name}.meta")).is_file()
}

// Установка пакета из файла. Ошибки возвращаются строкой.
fn install_package(file: &Path) -> Result<(), String> {
    if !file.is_file() {
        return Err("файл пакета не найден".to_string());
    }
    let tmp = make_temp();
    fs::create_dir_all(&tmp).map_err(|e| format!("temp: {e}"))?;

    let res = install_from_dir(file, &tmp);
    let _ = fs::remove_dir_all(&tmp);
    res
}

fn install_from_dir(file: &Path, tmp: &Path) -> Result<(), String> {
    let f = fs::File::open(file).map_err(|e| format!("open: {e}"))?;
    let gz = flate2::read::GzDecoder::new(BufReader::new(f));
    let mut ar = tar::Archive::new(gz);
    ar.unpack(tmp).map_err(|e| format!("распаковка: {e}"))?;

    // PKGINFO может лежать в корне или на один уровень вглубь.
    let mut base = tmp.to_path_buf();
    let mut info_path = base.join("PKGINFO");
    if !info_path.is_file() {
        if let Ok(rd) = fs::read_dir(tmp) {
            for ent in rd.filter_map(|e| e.ok()) {
                let p = ent.path();
                if p.is_dir() && p.join("PKGINFO").is_file() {
                    base = p;
                    info_path = base.join("PKGINFO");
                    break;
                }
            }
        }
    }
    if !info_path.is_file() {
        return Err("в пакете нет PKGINFO".to_string());
    }
    let text = fs::read_to_string(&info_path).map_err(|e| format!("PKGINFO: {e}"))?;
    let info = parse_pkginfo(&text);
    if info.name.is_empty() {
        return Err("PKGINFO: нет name".to_string());
    }
    let src_root = base.join("root");
    if !src_root.is_dir() {
        return Err("в пакете нет root/".to_string());
    }

    // если пакет уже стоит — снимаем старую версию
    let _ = remove_pkg_files(&info.name);

    let dest_root = root();
    let mut files_out = Vec::new();
    install_tree(&src_root, &dest_root, &mut files_out)
        .map_err(|e| format!("установка файлов: {e}"))?;

    let db = db_dir();
    fs::create_dir_all(&db).map_err(|e| format!("создать базу {}: {e}", db.display()))?;
    let mut meta = format!(
        "name={}\nversion={}\ndesc={}\n",
        info.name, info.version, info.desc
    );
    if !info.deps.is_empty() {
        meta.push_str(&format!("deps={}\n", info.deps.join(",")));
    }
    fs::write(db.join(format!("{}.meta", info.name)), meta)
        .map_err(|e| format!("meta: {e}"))?;
    fs::write(
        db.join(format!("{}.files", info.name)),
        files_out.join("\n") + "\n",
    )
    .map_err(|e| format!("files: {e}"))?;

    println!(
        "installed: {} {} ({} file(s))",
        info.name,
        info.version,
        files_out.len()
    );

    // POSTINST: сохраняем в базе и выполняем с KPPM_ROOT.
    let postinst_src = base.join("POSTINST");
    if postinst_src.is_file() {
        let postinst = db.join(format!("{}.postinst", info.name));
        fs::copy(&postinst_src, &postinst)
            .map_err(|e| format!("POSTINST сохранить: {e}"))?;
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&postinst, fs::Permissions::from_mode(0o755));
        }
        println!("postinst: {}", postinst.display());
        let status = Command::new("/bin/sh")
            .arg(&postinst)
            .env("KPPM_ROOT", root())
            .env("KPPM_DB", &db)
            .env("PATH", "/bin:/sbin:/usr/bin:/usr/sbin")
            .status()
            .map_err(|e| format!("POSTINST запуск: {e}"))?;
        if !status.success() {
            eprintln!(
                "kppm: предупреждение: POSTINST {} завершился с кодом {:?}",
                info.name, status.code()
            );
        }
    }

    Ok(())
}

fn cmd_install(file: &Path) {
    if let Err(e) = install_package(file) {
        die(&e);
    }
}

fn cmd_remove(name: &str) {
    if !remove_pkg_files(name) {
        die(&format!("пакет '{name}' не установлен"));
    }
    println!("removed: {name}");
}

fn cmd_list() {
    let db = db_dir();
    if !db.is_dir() {
        println!("no packages installed");
        return;
    }
    let mut items: Vec<PathBuf> = Vec::new();
    if let Ok(rd) = fs::read_dir(&db) {
        for ent in rd.filter_map(|e| e.ok()) {
            let p = ent.path();
            if p.extension().and_then(|s| s.to_str()) == Some("meta") {
                items.push(p);
            }
        }
    }
    items.sort();
    if items.is_empty() {
        println!("no packages installed");
        return;
    }
    for p in items {
        if let Ok(t) = fs::read_to_string(&p) {
            let info = parse_pkginfo(&t);
            if info.desc.is_empty() {
                println!("{} {}", info.name, info.version);
            } else {
                println!("{} {} - {}", info.name, info.version, info.desc);
            }
        }
    }
}

// Поиск по INDEX репозитория: без аргумента — все доступные пакеты.
fn cmd_search(query: Option<&str>) {
    let index_path = db_dir().join("INDEX");
    let text = fs::read_to_string(&index_path).unwrap_or_else(|_| {
        die(&format!(
            "нет {}; выполните 'kppm sync'",
            index_path.display()
        ))
    });
    let mut items = parse_index(&text);
    items.sort_by(|a, b| a.name.cmp(&b.name));

    let needle = query.unwrap_or("").to_lowercase();
    let mut found = 0usize;
    for p in &items {
        if !needle.is_empty()
            && !p.name.to_lowercase().contains(&needle)
            && !p.desc.to_lowercase().contains(&needle)
        {
            continue;
        }
        found += 1;
        if p.desc.is_empty() {
            println!("{} {}", p.name, p.version);
        } else {
            println!("{} {} - {}", p.name, p.version, p.desc);
        }
    }
    if found == 0 {
        println!("no packages found");
    }
}

// ---------------------------------------------------------------------------
fn cmd_sync() {
    let db = db_dir();
    if let Err(e) = fs::create_dir_all(&db) {
        die(&format!("создать базу {}: {e}", db.display()));
    }

    let mut merged: Vec<PkgInfo> = Vec::new();
    let mut order: Vec<String> = Vec::new();
    let mut ok_repos = 0usize;

    for url in index_urls() {
        let tmp = make_temp();
        match fetch(&url, &tmp) {
            Ok(()) => match fs::read_to_string(&tmp) {
                Ok(text) => {
                    let entries = parse_index(&text);
                    if entries.is_empty() {
                        eprintln!("kppm: {url}: INDEX пуст или не распознан");
                    } else {
                        ok_repos += 1;
                        for entry in entries {
                            // поздние репозитории перекрывают ранние
                            if let Some(pos) = merged.iter().position(|p| p.name == entry.name) {
                                merged[pos] = entry;
                            } else {
                                order.push(entry.name.clone());
                                merged.push(entry);
                            }
                        }
                        println!("sync: {} — {} package(s)", url, merged.len());
                    }
                }
                Err(e) => eprintln!("kppm: {url}: {e}"),
            },
            Err(e) => eprintln!("kppm: не удалось скачать {url}: {e}"),
        }
        let _ = fs::remove_file(&tmp);
    }

    if ok_repos == 0 {
        die("sync: не удалось получить ни один INDEX");
    }

    let mut out = String::new();
    for name in &order {
        if let Some(p) = merged.iter().find(|p| &p.name == name) {
            out.push_str(&format_index_entry(p));
        }
    }
    let path = db.join("INDEX");
    if let Err(e) = fs::write(&path, out) {
        die(&format!("записать {}: {e}", path.display()));
    }
    println!(
        "synced: {} package(s) from {} repo(s) -> {}",
        merged.len(),
        ok_repos,
        path.display()
    );
}

struct Resolver<'a> {
    index: &'a [PkgInfo],
    done: Vec<String>,
    stack: Vec<String>,
    order: Vec<PkgInfo>,
}

impl<'a> Resolver<'a> {
    fn resolve(&mut self, name: &str) -> Result<(), String> {
        if self.done.iter().any(|d| d == name) {
            return Ok(());
        }
        if self.stack.iter().any(|d| d == name) {
            let mut chain = self.stack.clone();
            chain.push(name.to_string());
            eprintln!(
                "kppm: цикл зависимостей, разрываю: {}",
                chain.join(" -> ")
            );
            return Ok(());
        }
        if is_installed(name) {
            println!("already installed: {name}");
            self.done.push(name.to_string());
            return Ok(());
        }
        let entry = self
            .index
            .iter()
            .find(|p| p.name == name)
            .cloned()
            .ok_or_else(|| format!("пакет '{name}' не найден в INDEX (нужен kppm sync?)"))?;
        if entry.url.is_empty() {
            return Err(format!("у пакета '{name}' нет url в INDEX"));
        }

        self.stack.push(name.to_string());
        for dep in &entry.deps {
            self.resolve(dep)?;
        }
        self.stack.pop();

        self.done.push(name.to_string());
        self.order.push(entry);
        Ok(())
    }
}

fn cmd_get(name: &str) {
    let index_path = db_dir().join("INDEX");
    let text = fs::read_to_string(&index_path).unwrap_or_else(|_| {
        die(&format!(
            "нет {}; выполните 'kppm sync'",
            index_path.display()
        ))
    });
    let index = parse_index(&text);

    let mut resolver = Resolver {
        index: &index,
        done: Vec::new(),
        stack: Vec::new(),
        order: Vec::new(),
    };
    if let Err(e) = resolver.resolve(name) {
        die(&e);
    }

    if resolver.order.is_empty() {
        println!("nothing to do");
        return;
    }

    for entry in &resolver.order {
        println!("fetch: {} {} ({})", entry.name, entry.version, entry.url);
        let tmp = make_temp();
        let file = tmp.with_extension("kpkg");
        let result = (|| -> Result<(), String> {
            fetch(&entry.url, &file)?;
            if !entry.sha256.is_empty() {
                let got = sha256_file(&file)?;
                if got != entry.sha256.to_lowercase() {
                    return Err(format!(
                        "sha256 не совпал для {}: ожидался {}, получен {}",
                        entry.name, entry.sha256, got
                    ));
                }
            }
            install_package(&file)
        })();
        let _ = fs::remove_file(&file);
        if let Err(e) = result {
            die(&format!("{}: {}", entry.name, e));
        }
    }

    println!("done: {} package(s)", resolver.order.len());
}

// ---------------------------------------------------------------------------
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        usage();
        exit(2);
    }
    match args[1].as_str() {
        "build" => {
            if args.len() != 4 {
                usage();
                exit(2);
            }
            cmd_build(Path::new(&args[2]), Path::new(&args[3]));
        }
        "install" => {
            if args.len() != 3 {
                usage();
                exit(2);
            }
            cmd_install(Path::new(&args[2]));
        }
        "remove" => {
            if args.len() != 3 {
                usage();
                exit(2);
            }
            cmd_remove(&args[2]);
        }
        "list" => cmd_list(),
        "search" => {
            if args.len() > 3 {
                usage();
                exit(2);
            }
            cmd_search(args.get(2).map(|s| s.as_str()));
        }
        "sync" => cmd_sync(),
        "get" => {
            if args.len() != 3 {
                usage();
                exit(2);
            }
            cmd_get(&args[2]);
        }
        "-h" | "--help" | "help" => usage(),
        "-V" | "--version" => println!("kppm {VERSION}"),
        other => die(&format!("неизвестная команда: {other}")),
    }
}
