use anyhow::{bail, ensure, Context, Result};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{copy, Read},
    path::{Path, PathBuf},
    process::Command,
};

pub const STORE: &str = "https://plugins.deckbrew.xyz/plugins";
pub const RELEASES: &str = "https://github.com/linskay/steam-deck-cybermod/releases";
pub fn fetch(url: &str, dest: &Path, max: u64) -> Result<()> {
    let out = Command::new("curl")
        .args([
            "-q",
            "--proto",
            "=https",
            "-fsSL",
            "--connect-timeout",
            "8",
            "--max-time",
            "45",
            "--max-filesize",
            &max.to_string(),
            "-o",
        ])
        .arg(dest)
        .arg(url)
        .output()?;
    ensure!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    ensure!(dest.metadata()?.len() <= max, "Слишком большой файл");
    Ok(())
}
pub fn read(p: &Path) -> Result<Value> {
    ensure!(
        p.symlink_metadata()?.is_file() && p.metadata()?.len() < 4_000_000,
        "Неверный файл"
    );
    Ok(serde_json::from_slice(&fs::read(p)?)?)
}
pub fn field<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str()
        .filter(|s| !s.trim().is_empty() && s.len() < 128 && !s.chars().any(char::is_control))
        .context("Некорректный манифест")
}
fn valid(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 160
        && !s.starts_with('.')
        && !s.contains(['/', '\\'])
        && !s.chars().any(char::is_control)
}
pub fn catalog(v: Value) -> Result<Vec<Value>> {
    let mut a = v.as_array().context("Формат Decky")?.clone();
    a.retain(|p| {
        field(p, "name").is_ok()
            && field(&p["versions"][0], "hash")
                .is_ok_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
    });
    ensure!(!a.is_empty(), "Нет доступных версий");
    a.sort_by_key(|p| p["name"].as_str().unwrap().to_lowercase());
    Ok(a)
}
#[derive(Clone, Debug)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub path: PathBuf,
    pub decky: bool,
}
pub fn inspect(path: &Path) -> Result<Package> {
    ensure!(path.symlink_metadata()?.is_dir(), "Ожидался каталог");
    let decky = path.join("plugin.json").exists();
    let v = read(&path.join(if decky {
        "plugin.json"
    } else {
        "cybermod.plugin.json"
    }))?;
    ensure!(
        !decky || !path.join("cybermod.plugin.json").exists(),
        "Два манифеста в пакете"
    );
    let name = field(&v, if decky { "name" } else { "id" })?;
    ensure!(valid(name), "Недопустимое имя");
    let meta = if decky {
        read(&path.join("package.json")).unwrap_or_default()
    } else {
        v.clone()
    };
    Ok(Package {
        name: name.into(),
        version: field(&meta, "version").unwrap_or("—").into(),
        path: path.into(),
        decky,
    })
}
pub fn scan(home: &Path) -> Result<Vec<Package>> {
    let mut list = vec![];
    for (d, decky) in [("homebrew/plugins", true), ("cybermod/plugins", false)] {
        let root = home.join(d);
        if !root.exists() {
            continue;
        }
        for e in root.read_dir()? {
            let p = e?.path();
            if let Ok(pkg) = inspect(&p) {
                if pkg.decky == decky {
                    list.push(pkg)
                }
            }
        }
    }
    list.sort_by_key(|p| p.name.to_lowercase());
    Ok(list)
}
fn unpack(file: File, dir: &Path) -> Result<Package> {
    let mut archive = zip::ZipArchive::new(file)?;
    ensure!(archive.len() <= 4096, "Слишком много файлов");
    let mut left = 256 * 1024 * 1024u64;
    for i in 0..archive.len() {
        let f = archive.by_index(i)?;
        ensure!(
            !f.is_symlink() && !f.name().contains('\\') && !f.name().split('/').any(|s| s == ".."),
            "Опасный путь"
        );
        ensure!(f.name().split('/').count() <= 32, "Слишком глубокий путь");
        let path = dir.join(f.enclosed_name().context("Выход за пределы пакета")?);
        if f.is_dir() {
            fs::create_dir_all(path)?;
            continue;
        }
        ensure!(f.size() <= left, "Превышен лимит распаковки");
        fs::create_dir_all(path.parent().unwrap())?;
        let executable = f.unix_mode().is_some_and(|mode| mode & 0o111 != 0);
        let mut out = File::create_new(path)?;
        if executable {
            use std::os::unix::fs::PermissionsExt;
            out.set_permissions(fs::Permissions::from_mode(0o755))?;
        }
        let n = copy(&mut f.take(left + 1), &mut out)?;
        left = left.checked_sub(n).context("Превышен лимит распаковки")?;
    }
    if let Ok(p) = inspect(dir) {
        return Ok(p);
    }
    let entries = dir.read_dir()?.collect::<std::io::Result<Vec<_>>>()?;
    ensure!(entries.len() == 1, "Нужен один каталог с манифестом");
    inspect(&entries[0].path())
}
pub fn backup(home: &Path, p: &Package) -> Result<PathBuf> {
    let root = home.join(if p.decky { "homebrew" } else { "cybermod" });
    ensure!(
        p.path.parent() == Some(root.join("plugins").as_path()) && inspect(&p.path)?.name == p.name,
        "Состав пакетов изменился"
    );
    let dest = root.join(".cybermod-backups");
    ensure!(
        !root.is_symlink() && !root.join("plugins").is_symlink() && !dest.is_symlink(),
        "Ссылка вместо каталога"
    );
    fs::create_dir_all(&dest)?;
    let slot = tempfile::tempdir_in(dest)?
        .keep()
        .join(p.path.file_name().unwrap());
    fs::rename(&p.path, &slot)?;
    Ok(slot)
}
pub fn install(home: &Path, source: Option<&Value>, local: Option<&Path>) -> Result<bool> {
    let tmp = tempfile::tempdir()?;
    let zip = tmp.path().join("package.zip");
    let limit = 64 * 1024 * 1024;
    if let Some(p) = source {
        let version = &p["versions"][0];
        let hash = field(version, "hash")?;
        ensure!(
            hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
            "Неверный SHA-256"
        );
        let url =
            format!("https://cdn.tzatzikiweeb.moe/file/steam-deck-homebrew/versions/{hash}.zip");
        fetch(&url, &zip, limit)?;
        let mut h = Sha256::new();
        copy(&mut File::open(&zip)?, &mut h)?;
        let actual = format!("{:x}", h.finalize());
        ensure!(actual == hash, "SHA-256 не совпадает");
    } else {
        let path = local.context("Укажите ZIP")?;
        ensure!(
            path.symlink_metadata()?.is_file() && path.metadata()?.len() <= limit,
            "ZIP до 64 МиБ"
        );
        let n = copy(
            &mut File::open(path)?.take(limit + 1),
            &mut File::create_new(&zip)?,
        )?;
        ensure!(n <= limit, "ZIP до 64 МиБ");
    }
    let work = tmp.path().join("unpacked");
    fs::create_dir(&work)?;
    let pkg = unpack(File::open(zip)?, &work).context("Не удалось распаковать ZIP")?;
    if crate::extensions::supported(&pkg) {
        crate::extensions::validate(&pkg)?;
    }
    if let Some(v) = source {
        ensure!(
            pkg.decky && field(v, "name")? == pkg.name,
            "Имя пакета не совпадает"
        )
    }
    let root = home.join(if pkg.decky { "homebrew" } else { "cybermod" });
    let plugins = root.join("plugins");
    if pkg.decky && !plugins.is_dir() {
        bail!("Сначала установите Decky Loader")
    }
    ensure!(!root.is_symlink(), "Недопустимый путь установки");
    fs::create_dir_all(&plugins)?;
    ensure!(
        !plugins.is_symlink() && !root.is_symlink(),
        "Ссылка вместо каталога"
    );
    let stage = tempfile::tempdir_in(&root)?;
    let staged = stage.path().join("new");
    copy_tree(&pkg.path, &staged)?;
    let old = scan(home)?
        .into_iter()
        .find(|p| p.decky == pkg.decky && p.name == pkg.name);
    let dest = old
        .as_ref()
        .map(|p| p.path.clone())
        .unwrap_or_else(|| plugins.join(&pkg.name));
    let saved = if let Some(prev) = old {
        Some(backup(home, &prev)?)
    } else {
        ensure!(
            !dest.try_exists()? && !dest.is_symlink(),
            "Каталог уже занят"
        );
        None
    };
    if let Err(e) = fs::rename(staged, &dest) {
        if let Some(path) = saved {
            fs::rename(&path, &dest).with_context(|| format!("Копия в {}", path.display()))?
        }
        return Err(e.into());
    }
    Ok(pkg.decky)
}
fn copy_tree(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir(to)?;
    for e in from.read_dir()? {
        let e = e?;
        let dest = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_tree(&e.path(), &dest)?;
        } else {
            fs::copy(e.path(), dest)?;
        }
    }
    Ok(())
}

pub fn backups(home: &Path) -> Result<Vec<Package>> {
    let mut out = vec![];
    for (d, decky) in [("homebrew", true), ("cybermod", false)] {
        let root = home.join(d);
        let dir = root.join(".cybermod-backups");
        if !dir.exists() {
            continue;
        }
        ensure!(
            !dir.is_symlink() && !root.is_symlink(),
            "Ссылка вместо каталога копий"
        );
        for slot in dir.read_dir()? {
            let e = slot?;
            if !e.file_type()?.is_dir() {
                continue;
            }
            for file in e.path().read_dir()? {
                if let Ok(pkg) = inspect(&file?.path()) {
                    if pkg.decky == decky {
                        out.push(pkg)
                    }
                }
            }
        }
    }
    out.sort_by_key(|p| p.name.to_lowercase());
    Ok(out)
}
pub fn restore(home: &Path, p: &Package) -> Result<String> {
    ensure!(
        backups(home)?
            .iter()
            .any(|q| q.path == p.path && q.name == p.name && q.decky == p.decky),
        "Копия изменилась"
    );
    let plugins = home.join(if p.decky {
        "homebrew/plugins"
    } else {
        "cybermod/plugins"
    });
    ensure!(!plugins.is_symlink(), "Ссылка вместо каталога");
    let dest = plugins.join(p.path.file_name().unwrap());
    ensure!(
        !dest.try_exists()?
            && !dest.is_symlink()
            && !scan(home)?
                .iter()
                .any(|q| p.name == q.name && p.decky == q.decky),
        "Сначала удалите текущую версию"
    );
    fs::rename(&p.path, dest)?;
    Ok("Копия восстановлена".into())
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    fn archive(home: &Path, path: &str, data: &str) -> PathBuf {
        let p = home.join("test.zip");
        let mut z = zip::ZipWriter::new(File::create(&p).unwrap());
        z.start_file(path, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(data.as_bytes()).unwrap();
        z.finish().unwrap();
        p
    }
    #[test]
    fn catalog_snapshot() {
        let a = catalog(serde_json::from_str(include_str!("../catalog/manifest.json")).unwrap())
            .unwrap();
        assert_eq!(a.len(), 7);
        assert!(catalog(serde_json::json!([{"name":"bad"}])).is_err());
    }
    #[test]
    fn install_replace_remove_restore() -> Result<()> {
        let h = tempfile::tempdir()?;
        let home = h.path();
        for version in [1, 2] {
            let p = archive(
                home,
                "pack/cybermod.plugin.json",
                &format!(r#"{{"id":"demo","version":"{version}"}}"#),
            );
            install(home, None, Some(&p))?;
        }
        assert_eq!(scan(home)?[0].version, "2");
        let saved = backups(home)?.remove(0);
        assert_eq!(saved.version, "1");
        assert!(restore(home, &saved).is_err());
        backup(home, &scan(home)?[0])?;
        assert!(scan(home)?.is_empty());
        restore(home, &saved)?;
        assert_eq!(scan(home)?[0].version, "1");
        Ok(())
    }
    #[test]
    fn decky_root_and_invalid_replacement() -> Result<()> {
        let h = tempfile::tempdir()?;
        let home = h.path();
        let p = archive(home, "plugin.json", r#"{"name":"Demo"}"#);
        assert!(install(home, None, Some(&p)).is_err());
        fs::create_dir_all(home.join("homebrew/plugins"))?;
        install(home, None, Some(&p))?;
        fs::write(&p, b"bad")?;
        assert!(install(home, None, Some(&p)).is_err());
        assert_eq!(scan(home)?[0].name, "Demo");
        assert!(backups(home)?.is_empty());
        Ok(())
    }
    #[test]
    fn invalid_packages() -> Result<()> {
        let h = tempfile::tempdir()?;
        for (name, data) in [
            ("cybermod.plugin.json", r#"{"id":".."}"#),
            ("bad.txt", ""),
            ("sub/../plugin.json", r#"{"name":"Demo"}"#),
        ] {
            let p = archive(h.path(), name, data);
            assert!(install(h.path(), None, Some(&p)).is_err());
        }
        Ok(())
    }
    #[test]
    #[ignore = "live Decky store and CDN"]
    fn live_store() -> Result<()> {
        let h = tempfile::tempdir()?;
        let home = h.path();
        fs::create_dir_all(home.join("homebrew/plugins"))?;
        let data = home.join("store");
        fetch(STORE, &data, 4000000)?;
        let css = catalog(read(&data)?)?
            .into_iter()
            .find(|p| p["name"] == "CSS Loader")
            .context("CSS Loader")?;
        install(home, Some(&css), None)?;
        assert_eq!(scan(home)?[0].name, "CSS Loader");
        Ok(())
    }
}
