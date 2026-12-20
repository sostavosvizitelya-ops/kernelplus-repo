// kppm — KernelPlus Package Manager
// Формат пакета .kpkg: gzip(tar), внутри PKGINFO, root/<дерево для /> и
// необязательный POSTINST.
// Сборка: cargo build --release --target x86_64-unknown-linux-musl
//
// Сеть и хеши — через системные curl/wget и sha256sum, без тяжёлых крейтов.

use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::io::{self, BufReader, BufWriter, Write};
use std::os::unix::fs as unixfs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Component, Path, PathBuf};
use std::process::{exit, Command};

const VERSION: &str = "1.3";

// Репозиторий по умолчанию: INDEX в ветке main.
const DEFAULT_INDEX_URL: &str =
    "https://raw.githubusercontent.com/sostavosvizitelya-ops/kernelplus-repo/main/INDEX";

fn usage() {
    eprintln!("KernelPlus Package Manager (kppm) {}", VERSION);
    eprintln!("usage:");
    eprintln!("  kppm build <dir> <out.kpkg>        собрать пакет из папки (PKGINFO + root/)");
    eprintln!("  kppm install [--force] <file.kpkg>| <name>");
    eprintln!("                                     установить из файла или из репозитория");
    eprintln!("  kppm remove <name>                 удалить пакет");
    eprintln!("  kppm list                          список установленных пакетов");
    eprintln!("  kppm search [query]                доступные в репозитории пакеты (INDEX)");
    eprintln!("  kppm sync                          скачать INDEX всех репозиториев");
    eprintln!("  kppm repo list                     показать репозитории (URL INDEX)");
    eprintln!("  kppm repo add <url>                добавить репозиторий");
    eprintln!("  kppm repo remove <url|номер>       удалить репозиторий");
    eprintln!("  kppm get [--force] [--allow-unverified] <name>");
    eprintln!("                                     установить пакет со всеми зависимостями");
    eprintln!("  kppm upgrade [--allow-unverified] [name...]");
    eprintln!("                                     обновить устаревшие пакеты (все или listed)");
    eprintln!();
    eprintln!("  INDEX скачивается автоматически при search/get/install/upgrade, если его нет.");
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

// Имя пакета должно быть безопасным сегментом пути: только [A-Za-z0-9._+-],
// без '/', '..', ведущей точки и пустое. Проверяется до обращения к путям БД.
fn validate_pkg_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("пустое имя пакета".to_string());
    }
    if name.starts_with('.') {
        return Err("имя пакета не может начинаться с '.'".to_string());
    }
    if name.contains("..") || name.contains('/') {
        return Err("имя пакета содержит недопустимые символы".to_string());
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-' || c == '+')
    {
        return Err("имя пакета содержит недопустимые символы".to_string());
    }
    Ok(())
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

fn write_index_urls(urls: &[String]) -> Result<(), String> {
    let p = repos_file();
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("создать {}: {e}", parent.display()))?;
    }
    let mut out = String::from("# Репозитории kppm: URL INDEX по одному на строку\n");
    for url in urls {
        out.push_str(url);
        out.push('\n');
    }
    fs::write(&p, out).map_err(|e| format!("записать {}: {e}", p.display()))
}

fn validate_repo_url(url: &str) -> Result<(), String> {
    if url.is_empty() || url.chars().any(|c| c.is_whitespace()) {
        return Err("пустой URL или пробелы в URL".to_string());
    }
    if !(url.starts_with("http://")
        || url.starts_with("https://")
        || url.starts_with("file://"))
    {
        return Err("URL должен начинаться с http://, https:// или file://".to_string());
    }
    Ok(())
}

fn cmd_repo_list() {
    let urls = index_urls();
    for (i, url) in urls.iter().enumerate() {
        println!("{}. {}", i + 1, url);
    }
}

fn cmd_repo_add(url: &str) {
    if let Err(e) = validate_repo_url(url) {
        die(&e);
    }
    let mut urls = index_urls();
    if urls.iter().any(|u| u == url) {
        println!("repo already configured: {url}");
        return;
    }
    urls.push(url.to_string());
    if let Err(e) = write_index_urls(&urls) {
        die(&e);
    }
    println!("repo added: {url}");
}

fn cmd_repo_remove(target: &str) {
    let mut urls = index_urls();
    let pos = if let Ok(n) = target.parse::<usize>() {
        if n >= 1 && n <= urls.len() {
            Some(n - 1)
        } else {
            None
        }
    } else {
        urls.iter().position(|u| u == target)
    };
    let Some(pos) = pos else {
        die(&format!("репозиторий не найден: {target}"));
    };
    let removed = urls.remove(pos);
    if let Err(e) = write_index_urls(&urls) {
        die(&e);
    }
    println!("repo removed: {removed}");
    if urls.is_empty() {
        println!("репозитории не заданы; используется URL по умолчанию");
    }
}

fn safe_rel(p: &Path) -> bool {
    !p.as_os_str().is_empty() && p.components().all(|c| matches!(c, Component::Normal(_)))
}

// Эксклюзивный временный каталог: create_dir атомарен, поэтому имя
// "pid+наносекунды" больше не гонится (/tmp может быть общий).
fn make_temp() -> PathBuf {
    for _ in 0..1000 {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = env::temp_dir().join(format!("kppm-{}-{}", std::process::id(), nanos));
        match fs::create_dir(&dir) {
            Ok(()) => return dir,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(_) => return dir,
        }
    }
    env::temp_dir().join(format!("kppm-{}", std::process::id()))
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
    if let Err(e) = validate_pkg_name(&info.name) {
        die(&format!("PKGINFO: {e}"));
    }
    if info.version.is_empty() {
        die("PKGINFO: не указан version");
    }

    let file = fs::File::create(out).unwrap_or_else(|e| die(&format!("создать {}: {e}", out.display())));
    let enc = flate2::write::GzEncoder::new(BufWriter::new(file), flate2::Compression::default());
    let mut builder = tar::Builder::new(enc);
    // В пакет попадают только PKGINFO, POSTINST и дерево root/ — прочие файлы
    // рецепта (исходники, объектники) остаются за бортом.
    pack_tree(&mut builder, dir, Path::new("PKGINFO"))
        .unwrap_or_else(|e| die(&format!("tar PKGINFO: {e}")));
    let postinst = dir.join("POSTINST");
    if postinst.is_file() {
        pack_tree(&mut builder, dir, Path::new("POSTINST"))
            .unwrap_or_else(|e| die(&format!("tar POSTINST: {e}")));
    }
    pack_tree(&mut builder, dir, Path::new("root"))
        .unwrap_or_else(|e| die(&format!("tar root: {e}")));
    let enc = builder.into_inner().unwrap_or_else(|e| die(&format!("tar finish: {e}")));
    let mut w = enc.finish().unwrap_or_else(|e| die(&format!("gzip finish: {e}")));
    w.flush().unwrap_or_else(|e| die(&format!("flush: {e}")));

    println!("built: {} ({} {})", out.display(), info.name, info.version);
}

// Упаковка с фиксированными метаданными (mtime=0, uid/gid=0): одинаковый
// набор файлов всегда даёт одинаковый .kpkg, поэтому CI может не переливать
// неизменившиеся пакеты.
fn pack_tree<W: Write>(builder: &mut tar::Builder<W>, base: &Path, rel: &Path) -> io::Result<()> {
    let full = base.join(rel);
    let md = fs::symlink_metadata(&full)?;
    let mut header = tar::Header::new_gnu();
    header.set_uid(0);
    header.set_gid(0);
    header.set_mtime(0);

    if md.file_type().is_symlink() {
        let target = fs::read_link(&full)?;
        header.set_entry_type(tar::EntryType::Symlink);
        header.set_size(0);
        header.set_mode(0o777);
        header.set_link_name(&target)?;
        header.set_cksum();
        builder.append_data(&mut header, rel, io::empty())?;
    } else if md.is_dir() {
        header.set_entry_type(tar::EntryType::Directory);
        header.set_size(0);
        header.set_mode(0o755);
        header.set_cksum();
        builder.append_data(&mut header, rel, io::empty())?;
        let mut names: Vec<_> = fs::read_dir(&full)?
            .filter_map(|e| e.ok())
            .map(|e| e.file_name())
            .collect();
        names.sort();
        for name in names {
            pack_tree(builder, base, &rel.join(name))?;
        }
    } else if md.is_file() {
        header.set_entry_type(tar::EntryType::Regular);
        header.set_size(md.len());
        header.set_mode(md.permissions().mode() & 0o7777);
        header.set_cksum();
        let mut f = fs::File::open(&full)?;
        builder.append_data(&mut header, rel, &mut f)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Сбор записей(root/): каталоги записываются сами (для пустых каталогов),
// порядок — предок перед потомками.
fn collect_entries(base: &Path, rel: &Path, out: &mut Vec<(PathBuf, PathBuf)>) -> io::Result<()> {
    let full = base.join(rel);
    let md = fs::symlink_metadata(&full)?;
    if md.file_type().is_symlink() {
        out.push((rel.to_path_buf(), full));
    } else if md.is_dir() {
        // record the directory itself, keep `full` for read_dir
        out.push((rel.to_path_buf(), full.clone()));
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

// Кто владеет путём: все установленные пакеты, перечислившие его в .files.
fn file_owners() -> HashMap<PathBuf, Vec<String>> {
    let mut map: HashMap<PathBuf, Vec<String>> = HashMap::new();
    let db = db_dir();
    if let Ok(rd) = fs::read_dir(&db) {
        for ent in rd.filter_map(|e| e.ok()) {
            let p = ent.path();
            if p.extension().and_then(|s| s.to_str()) != Some("files") {
                continue;
            }
            let name = p
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            if let Ok(text) = fs::read_to_string(&p) {
                for line in text.lines() {
                    let line = line.trim();
                    if line.is_empty() {
                        continue;
                    }
                    let rel = line.trim_start_matches('/');
                    map.entry(root().join(rel)).or_default().push(name.clone());
                }
            }
        }
    }
    map
}

// Установка дерева root/ -> dest_root.
// Файлы пишутся во временный путь в том же каталоге и атомарно заменяются
// через rename(); права применяются явно (set_permissions обходит umask,
// SUID/SGID сохраняются). Конфликты с чужими пакетами проверяются заранее.
fn install_tree(
    src_root: &Path,
    dest_root: &Path,
    files_out: &mut Vec<String>,
    owner: &HashMap<PathBuf, Vec<String>>,
    pkg_name: &str,
    force: bool,
) -> Result<(), String> {
    let mut entries = Vec::new();
    collect_entries(src_root, Path::new(""), &mut entries)
        .map_err(|e| format!("обход root/: {e}"))?;

    // Предпроверка конфликтов — до записи любого файла.
    if !force {
        for (rel, src) in &entries {
            let md = fs::symlink_metadata(src).map_err(|e| format!("stat {}: {e}", src.display()))?;
            if md.is_dir() {
                continue;
            }
            let dest = dest_root.join(rel);
            if !dest.symlink_metadata().is_ok() {
                continue;
            }
            if let Some(owners) = owner.get(&dest) {
                if owners.iter().any(|o| o != pkg_name) {
                    return Err(format!(
                        "конфликт файлов: {} принадлежит пакету {} (перезапись запрещена; --force)",
                        rel.display(),
                        owners.join(", ")
                    ));
                }
            }
        }
    }

    for (rel, src) in entries {
        if !safe_rel(&rel) {
            continue;
        }
        let dest = dest_root.join(&rel);
        let md = fs::symlink_metadata(&src)
            .map_err(|e| format!("stat {}: {e}", src.display()))?;

        if md.is_dir() {
            if !dest.exists() {
                fs::create_dir_all(&dest)
                    .map_err(|e| format!("mkdir {}: {e}", dest.display()))?;
            }
            fs::set_permissions(&dest, md.permissions())
                .map_err(|e| format!("chmod {}: {e}", dest.display()))?;
            files_out.push(format!("/{}", rel.display()));
            continue;
        }

        // Временный файл в том же каталоге (тот же fs => атомарный rename).
        let mut tmp_os = dest.as_os_str().to_os_string();
        tmp_os.push(".kpptmp");
        let temp_path = PathBuf::from(tmp_os);
        let is_symlink = md.file_type().is_symlink();
        if is_symlink {
            let target =
                fs::read_link(&src).map_err(|e| format!("readlink {}: {e}", src.display()))?;
            let _ = fs::remove_file(&temp_path);
            unixfs::symlink(&target, &temp_path)
                .map_err(|e| format!("symlink {}: {e}", temp_path.display()))?;
        } else {
            fs::copy(&src, &temp_path)
                .map_err(|e| format!("copy {}: {e}", src.display()))?;
            fs::set_permissions(&temp_path, md.permissions())
                .map_err(|e| format!("chmod {}: {e}", temp_path.display()))?;
        }
        let _ = fs::remove_file(&dest);
        fs::rename(&temp_path, &dest)
            .map_err(|e| format!("rename {}: {e}", dest.display()))?;
        files_out.push(format!("/{}", rel.display()));
    }
    Ok(())
}

// Удаление файла/каталога, если он не принадлежит другому пакету.
fn remove_if_unowned(target: &Path, pkg_name: &str, owner: &HashMap<PathBuf, Vec<String>>) {
    if let Some(owners) = owner.get(target) {
        if owners.iter().any(|o| o != pkg_name) {
            return;
        }
    }
    let md = match fs::symlink_metadata(target) {
        Ok(md) => md,
        Err(_) => return,
    };
    if md.is_dir() {
        // remove_dir удалит только пустой каталог — это безопасно.
        let _ = fs::remove_dir(target);
    } else {
        let _ = fs::remove_file(target);
    }
}

fn remove_pkg_files(name: &str) -> bool {
    let db = db_dir();
    let meta = db.join(format!("{name}.meta"));
    let files = db.join(format!("{name}.files"));
    let installed = meta.exists() || files.exists();
    let owner = file_owners();

    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(text) = fs::read_to_string(&files) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let rel = line.trim_start_matches('/');
            let target = root().join(rel);
            if let Some(owners) = owner.get(&target) {
                if owners.iter().any(|o| o != name) {
                    continue; // файл нужен другому пакету — не трогаем
                }
            }
            let is_dir = fs::symlink_metadata(&target)
                .map(|md| md.is_dir())
                .unwrap_or(false);
            if is_dir {
                dirs.push(target);
            } else {
                let _ = fs::remove_file(target);
            }
        }
    }
    // Пустые каталоги удаляем от глубоких к корню.
    dirs.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for d in dirs {
        let _ = fs::remove_dir(d);
    }

    let _ = fs::remove_file(meta);
    let _ = fs::remove_file(files);
    let _ = fs::remove_file(db.join(format!("{name}.postinst")));
    installed
}

fn is_installed(name: &str) -> bool {
    db_dir().join(format!("{name}.meta")).is_file()
}

fn get_installed_version(name: &str) -> Option<String> {
    let meta_path = db_dir().join(format!("{}.meta", name));
    let content = fs::read_to_string(&meta_path).ok()?;
    let info = parse_pkginfo(&content);
    if info.version.is_empty() {
        None
    } else {
        Some(info.version)
    }
}

// Пакет считается актуальным, если установлена версия >= доступной.
fn is_package_current(name: &str, available_version: &str) -> bool {
    match get_installed_version(name) {
        Some(v) => compare_versions(&v, available_version) >= 0,
        None => false,
    }
}

// Пакеты, зависящие от name (кроме него самого).
fn reverse_dependents(name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let db = db_dir();
    if let Ok(rd) = fs::read_dir(&db) {
        for ent in rd.filter_map(|e| e.ok()) {
            let p = ent.path();
            if p.extension().and_then(|s| s.to_str()) != Some("meta") {
                continue;
            }
            if let Ok(text) = fs::read_to_string(&p) {
                let info = parse_pkginfo(&text);
                if info.name != name && info.deps.iter().any(|d| d == name) {
                    out.push(info.name);
                }
            }
        }
    }
    out
}

fn list_installed_names() -> Vec<String> {
    let mut out = Vec::new();
    let db = db_dir();
    if let Ok(rd) = fs::read_dir(&db) {
        for ent in rd.filter_map(|e| e.ok()) {
            let p = ent.path();
            if p.extension().and_then(|s| s.to_str()) == Some("meta") {
                if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                    out.push(stem.to_string());
                }
            }
        }
    }
    out.sort();
    out
}

// Сравнение версий: числовые части сравниваются численно, остальное — строкой.
fn compare_versions(a: &str, b: &str) -> i32 {
    let a_parts: Vec<&str> = a.split('.').collect();
    let b_parts: Vec<&str> = b.split('.').collect();
    let max_len = std::cmp::max(a_parts.len(), b_parts.len());
    for i in 0..max_len {
        let a_part = a_parts.get(i).unwrap_or(&"0");
        let b_part = b_parts.get(i).unwrap_or(&"0");
        if let (Ok(ai), Ok(bi)) = (a_part.parse::<i64>(), b_part.parse::<i64>()) {
            match ai.cmp(&bi) {
                std::cmp::Ordering::Less => return -1,
                std::cmp::Ordering::Greater => return 1,
                std::cmp::Ordering::Equal => continue,
            }
        } else {
            match a_part.cmp(b_part) {
                std::cmp::Ordering::Less => return -1,
                std::cmp::Ordering::Greater => return 1,
                std::cmp::Ordering::Equal => continue,
            }
        }
    }
    0
}

// Установка пакета из файла. Ошибки возвращаются строкой.
fn install_package(file: &Path, force: bool) -> Result<(), String> {
    if !file.is_file() {
        return Err("файл пакета не найден".to_string());
    }
    let tmp = make_temp();
    let res = install_from_dir(file, &tmp, force);
    let _ = fs::remove_dir_all(&tmp);
    res
}

fn install_from_dir(file: &Path, tmp: &Path, force: bool) -> Result<(), String> {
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
    // Валидация имени — до любых операций с путями БД и удалением файлов.
    validate_pkg_name(&info.name).map_err(|e| format!("PKGINFO: {e}"))?;
    let src_root = base.join("root");
    if !src_root.is_dir() {
        return Err("в пакете нет root/".to_string());
    }

    let db = db_dir();
    fs::create_dir_all(&db).map_err(|e| format!("создать базу {}: {e}", db.display()))?;

    let owner = file_owners();
    let old_files: Vec<String> = fs::read_to_string(db.join(format!("{}.files", info.name)))
        .map(|t| {
            t.lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default();

    // 1. Устанавливаем все новые файлы атомарно. Старую версию НЕ снимаем.
    let dest_root = root();
    let mut files_out = Vec::new();
    install_tree(&src_root, &dest_root, &mut files_out, &owner, &info.name, force)
        .map_err(|e| format!("установка файлов: {e}"))?;

    // 2. Все новые файлы на месте — удаляем остаток старой версии.
    let new_set: HashSet<String> = files_out.iter().cloned().collect();
    for old in &old_files {
        if new_set.contains(old) {
            continue;
        }
        let rel = old.trim_start_matches('/');
        let target = dest_root.join(rel);
        remove_if_unowned(&target, &info.name, &owner);
    }

    // 3. Фиксируем метаданные.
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
            return Err(format!(
                "POSTINST {} завершился с кодом {:?}",
                info.name,
                status.code()
            ));
        }
    }

    Ok(())
}

fn cmd_install(file: &Path, force: bool) {
    if let Err(e) = install_package(file, force) {
        die(&e);
    }
}

fn cmd_remove(name: &str) {
    if let Err(e) = validate_pkg_name(name) {
        die(&e);
    }
    let dependents = reverse_dependents(name);
    if !dependents.is_empty() {
        die(&format!(
            "нельзя удалить '{name}': от него зависят {} (сначала удалите их)",
            dependents.join(", ")
        ));
    }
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
fn load_index() -> Result<Vec<PkgInfo>, String> {
    let index_path = db_dir().join("INDEX");
    if !index_path.is_file() {
        eprintln!("kppm: локальный INDEX не найден, выполняю sync...");
        sync_indexes()?;
    }
    let text = fs::read_to_string(&index_path)
        .map_err(|e| format!("не удалось прочитать {}: {e}", index_path.display()))?;
    Ok(parse_index(&text))
}

fn cmd_search(query: Option<&str>) {
    let mut items = match load_index() {
        Ok(items) => items,
        Err(e) => die(&e),
    };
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
fn sync_indexes() -> Result<(), String> {
    let db = db_dir();
    fs::create_dir_all(&db).map_err(|e| format!("создать базу {}: {e}", db.display()))?;

    let mut merged: Vec<PkgInfo> = Vec::new();
    let mut order: Vec<String> = Vec::new();
    let mut ok_repos = 0usize;

    for url in index_urls() {
        let tmp = make_temp();
        let tmp_file = tmp.join("INDEX");
        match fetch(&url, &tmp_file) {
            Ok(()) => match fs::read_to_string(&tmp_file) {
                Ok(text) => {
                    let entries = parse_index(&text);
                    if entries.is_empty() {
                        eprintln!("kppm: {url}: INDEX пуст или не распознан");
                    } else {
                        ok_repos += 1;
                        let entries_len = entries.len();
                        for entry in entries {
                            // поздние репозитории перекрывают ранние
                            if let Some(pos) = merged.iter().position(|p| p.name == entry.name) {
                                merged[pos] = entry;
                            } else {
                                order.push(entry.name.clone());
                                merged.push(entry);
                            }
                        }
                        println!("sync: {} — {} package(s)", url, entries_len);
                    }
                }
                Err(e) => eprintln!("kppm: {url}: {e}"),
            },
            Err(e) => eprintln!("kppm: не удалось скачать {url}: {e}"),
        }
        let _ = fs::remove_dir_all(&tmp);
    }

    if ok_repos == 0 {
        return Err("sync: не удалось получить ни один INDEX".to_string());
    }

    let mut out = String::new();
    for name in &order {
        if let Some(p) = merged.iter().find(|p| &p.name == name) {
            out.push_str(&format_index_entry(p));
        }
    }
    let path = db.join("INDEX");
    fs::write(&path, out).map_err(|e| format!("записать {}: {e}", path.display()))?;
    println!(
        "synced: {} package(s) from {} repo(s) -> {}",
        merged.len(),
        ok_repos,
        path.display()
    );
    Ok(())
}

fn cmd_sync() {
    if let Err(e) = sync_indexes() {
        die(&e);
    }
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
        validate_pkg_name(name)
            .map_err(|e| format!("недопустимое имя пакета в INDEX: {e}"))?;
        let entry = self
            .index
            .iter()
            .find(|p| p.name == name)
            .cloned()
            .ok_or_else(|| format!("пакет '{name}' не найден в INDEX (нужен kppm sync?)"))?;

        let current = is_package_current(name, &entry.version);
        let deps_missing = entry.deps.iter().any(|d| !is_installed(d));
        // Уже установлен, версия актуальна и все зависимости на месте —
        // пропускаем. Если какой-то зависимости нет, всё равно разрешаем её.
        if current && !deps_missing {
            println!("already installed: {name}");
            self.done.push(name.to_string());
            return Ok(());
        }
        if current && entry.url.is_empty() {
            return Err(format!("у пакета '{name}' нет url в INDEX"));
        }

        self.stack.push(name.to_string());
        for dep in &entry.deps {
            self.resolve(dep)?;
        }
        self.stack.pop();

        self.done.push(name.to_string());
        if current {
            println!("already installed: {name}");
        } else {
            self.order.push(entry);
        }
        Ok(())
    }
}

// Двухфазная установка: сначала скачать и проверить ВСЕ пакеты,
// затем установить; sha256 обязателен, если не используется --allow-unverified.
fn fetch_verify_install(
    entries: &[PkgInfo],
    force: bool,
    allow_unverified: bool,
) -> Result<(), String> {
    let tmp = make_temp();
    let mut downloaded: Vec<(PkgInfo, PathBuf)> = Vec::new();

    // Фаза 1: скачивание + проверка контрольных сумм.
    for entry in entries {
        if entry.url.is_empty() {
            let _ = fs::remove_dir_all(&tmp);
            return Err(format!("у пакета '{}' нет url в INDEX", entry.name));
        }
        if let Err(e) = validate_pkg_name(&entry.name) {
            let _ = fs::remove_dir_all(&tmp);
            return Err(format!("недопустимое имя пакета в INDEX '{}': {e}", entry.name));
        }
        if entry.sha256.is_empty() && !allow_unverified {
            let _ = fs::remove_dir_all(&tmp);
            return Err(format!(
                "у пакета '{}' нет sha256 в INDEX (или используйте --allow-unverified)",
                entry.name
            ));
        }
        println!("fetch: {} {} ({})", entry.name, entry.version, entry.url);
        let dest = tmp.join(format!("{}.kpkg", entry.name));
        if let Err(e) = fetch(&entry.url, &dest) {
            let _ = fs::remove_dir_all(&tmp);
            return Err(format!("{}: {}", entry.name, e));
        }
        if !entry.sha256.is_empty() {
            let got = sha256_file(&dest)?;
            if got != entry.sha256.to_lowercase() {
                let _ = fs::remove_dir_all(&tmp);
                return Err(format!(
                    "sha256 не совпал для {}: ожидался {}, получен {}",
                    entry.name, entry.sha256, got
                ));
            }
        }
        downloaded.push((entry.clone(), dest));
    }

    // Фаза 2: установка (только если всё скачано и проверено).
    let mut failed = Vec::new();
    for (entry, path) in &downloaded {
        if let Err(e) = install_package(path, force) {
            eprintln!("kppm: {}: {e}", entry.name);
            failed.push(entry.name.clone());
        }
    }
    let _ = fs::remove_dir_all(&tmp);
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("не установлены: {}", failed.join(", ")))
    }
}

fn cmd_get(name: &str, force: bool, allow_unverified: bool) {
    if let Err(e) = validate_pkg_name(name) {
        die(&e);
    }
    let index = match load_index() {
        Ok(index) => index,
        Err(e) => die(&e),
    };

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

    if let Err(e) = fetch_verify_install(&resolver.order, force, allow_unverified) {
        die(&e);
    }
    println!("done: {} package(s)", resolver.order.len());
}

// Апгрейд устаревших пакетов: без имён — все установленные, с именами — только их.
// Новые зависимости обновляемых пакетов доустанавливаются через Resolver.
fn cmd_upgrade(names: &[String], allow_unverified: bool) {
    let index = match load_index() {
        Ok(index) => index,
        Err(e) => die(&e),
    };

    let installed = if names.is_empty() {
        list_installed_names()
    } else {
        names.to_vec()
    };

    let mut resolver = Resolver {
        index: &index,
        done: Vec::new(),
        stack: Vec::new(),
        order: Vec::new(),
    };
    let mut upgrade_count = 0usize;
    for iname in &installed {
        if let Err(e) = validate_pkg_name(iname) {
            die(&e);
        }
        if !is_installed(iname) {
            continue;
        }
        if let Some(entry) = index.iter().find(|p| p.name == *iname) {
            if !is_package_current(iname, &entry.version) {
                println!(
                    "upgrade: {} {} -> {}",
                    iname,
                    get_installed_version(iname).unwrap_or_default(),
                    entry.version
                );
                upgrade_count += 1;
                if let Err(e) = resolver.resolve(iname) {
                    die(&e);
                }
            }
        }
    }

    if upgrade_count == 0 {
        println!("nothing to upgrade");
        return;
    }
    if resolver.order.is_empty() {
        println!("nothing to do");
        return;
    }
    if let Err(e) = fetch_verify_install(&resolver.order, false, allow_unverified) {
        die(&e);
    }
    println!("upgraded: {} package(s)", upgrade_count);
}

// ---------------------------------------------------------------------------
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        usage();
        exit(2);
    }
    let cmd = args[1].as_str();
    let rest = &args[2..];
    let force = rest.iter().any(|a| a == "--force");
    let allow_unverified = rest.iter().any(|a| a == "--allow-unverified");
    let positional: Vec<&str> = rest
        .iter()
        .filter(|a| !a.starts_with('-'))
        .map(|s| s.as_str())
        .collect();

    match cmd {
        "build" => {
            if positional.len() != 2 {
                usage();
                exit(2);
            }
            cmd_build(Path::new(positional[0]), Path::new(positional[1]));
        }
        "install" => {
            if positional.len() != 1 {
                usage();
                exit(2);
            }
            let arg = positional[0];
            let path = Path::new(arg);
            if path.is_file() || arg.ends_with(".kpkg") {
                cmd_install(path, force);
            } else {
                // motd/README обещают `kppm install <имя>`: ставим из репозитория.
                if let Err(e) = validate_pkg_name(arg) {
                    die(&format!("нет файла пакета '{arg}': {e}"));
                }
                cmd_get(arg, force, allow_unverified);
            }
        }
        "remove" => {
            if positional.len() != 1 {
                usage();
                exit(2);
            }
            cmd_remove(positional[0]);
        }
        "list" => cmd_list(),
        "search" => {
            if positional.len() > 1 {
                usage();
                exit(2);
            }
            cmd_search(positional.first().copied());
        }
        "sync" => cmd_sync(),
        "repo" => {
            let sub = positional.first().copied().unwrap_or("list");
            match sub {
                "list" | "ls" => {
                    if positional.len() > 1 {
                        usage();
                        exit(2);
                    }
                    cmd_repo_list();
                }
                "add" => {
                    if positional.len() != 2 {
                        usage();
                        exit(2);
                    }
                    cmd_repo_add(positional[1]);
                }
                "remove" | "rm" | "del" => {
                    if positional.len() != 2 {
                        usage();
                        exit(2);
                    }
                    cmd_repo_remove(positional[1]);
                }
                _ => {
                    usage();
                    exit(2);
                }
            }
        }
        "get" => {
            if positional.len() != 1 {
                usage();
                exit(2);
            }
            cmd_get(positional[0], force, allow_unverified);
        }
        "upgrade" => {
            let owned: Vec<String> = positional.iter().map(|s| s.to_string()).collect();
            cmd_upgrade(&owned, allow_unverified);
        }
        "-h" | "--help" | "help" => usage(),
        "-V" | "--version" => println!("kppm {VERSION}"),
        other => die(&format!("неизвестная команда: {other}")),
    }
}
