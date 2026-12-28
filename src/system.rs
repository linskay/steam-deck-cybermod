use crate::packages::{fetch, field, read, RELEASES};
use anyhow::{ensure, Context, Result};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs, io, os::unix::fs::PermissionsExt, path::Path, process::Command};

fn verify(path: &Path, expected: &str) -> Result<()> {
    let mut hash = Sha256::new();
    io::copy(&mut fs::File::open(path)?, &mut hash)?;
    ensure!(
        format!("{:x}", hash.finalize()) == expected,
        "Ошибка проверки SHA-256"
    );
    Ok(())
}
const SERVICE: &str = "plugin_loader.service";
pub fn active() -> bool {
    Command::new("systemctl")
        .args(["is-active", "--quiet", SERVICE])
        .output()
        .is_ok_and(|o| o.status.success())
}
pub fn restart() -> Result<String> {
    let output = Command::new("systemctl")
        .args(["--no-ask-password", "restart", SERVICE])
        .output()?;
    ensure!(
        output.status.success() && active(),
        "Decky не перезапущен. Проверьте права в Desktop Mode."
    );
    Ok("Decky Loader перезапущен".into())
}
pub fn changed(message: String) -> String {
    if active() {
        match restart() {
            Ok(msg) => msg,
            Err(_) => "Пакет изменён. Перезапустите Decky вручную.".into(),
        }
    } else {
        message
    }
}

const INSTALLER:&str="https://raw.githubusercontent.com/SteamDeckHomebrew/decky-installer/3eeb7595ebd5e04a89361ec221cd206c741bc8c5/cli/install_release.sh";
const HASH: &str = "14b06cdcf23b4bc95a3004da474e0b82dbb043524e9a9bf80b7b251c84696500";
fn download_installer(path: &Path) -> Result<()> {
    fetch(INSTALLER, path, 256 * 1024)?;
    verify(path, HASH)
}
pub fn setup() -> Result<String> {
    ensure!(
        Command::new("jq")
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success()),
        "Для установки Decky нужен jq"
    );
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("install_release.sh");
    download_installer(&path)?;
    let result = Command::new("konsole")
        .args(["--nofork", "-e", "sudo", "/bin/bash"])
        .arg(&path)
        .status()
        .context("Откройте Desktop Mode с Konsole")?;
    ensure!(
        result.success() && active(),
        "Не удалось подтвердить запуск Decky Loader"
    );
    Ok("Decky Loader активен".into())
}
fn replace(target: &Path, source: &Path, expected: &str) -> Result<()> {
    verify(source, expected)?;
    let dir = target.parent().context("Нет каталога приложения")?;
    let previous = target.with_file_name(format!(
        "{}.previous",
        target.file_name().unwrap().to_string_lossy()
    ));
    let old = tempfile::NamedTempFile::new_in(dir)?;
    fs::copy(target, old.path())?;
    old.as_file().sync_all()?;
    old.persist(previous)?;
    fs::set_permissions(source, fs::Permissions::from_mode(0o755))?;
    fs::File::open(source)?.sync_all()?;
    fs::rename(source, target)?;
    Ok(())
}
fn newer(data: &Value) -> Result<Option<&str>> {
    let tag = field(data, "tag_name")?;
    let latest = semver::Version::parse(tag.trim_start_matches('v'))?;
    Ok((latest > semver::Version::parse(env!("CARGO_PKG_VERSION"))?
        && latest.pre.is_empty()
        && data["draft"] == false
        && data["prerelease"] == false)
        .then_some(tag))
}
pub fn update(apply: bool) -> Result<String> {
    let tmp = tempfile::NamedTempFile::new()?;
    fetch(
        "https://api.github.com/repos/linskay/steam-deck-cybermod/releases/latest",
        tmp.path(),
        4000000,
    )
    .context("Стабильный релиз недоступен")?;
    let data = read(tmp.path())?;
    let Some(tag) = newer(&data)? else {
        return Ok("Новых стабильных версий нет".into());
    };
    if !apply {
        return Ok(format!("Доступна {tag}. Выберите «Установить обновление»."));
    }
    let asset = data["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|p| p["name"] == "cybermod"))
        .context("В релизе нет cybermod")?;
    let digest = field(asset, "digest")?
        .strip_prefix("sha256:")
        .context("В релизе нет SHA-256")?;
    let exe = std::env::current_exe()?;
    let tmp = tempfile::NamedTempFile::new_in(exe.parent().context("Нет пути")?)?;
    fetch(
        &format!("{RELEASES}/download/{tag}/cybermod"),
        tmp.path(),
        64 * 1024 * 1024,
    )?;
    let path = tmp.into_temp_path();
    replace(&exe, &path, digest)?;
    Ok(format!("{tag} установлена. Перезапустите приложение."))
}

fn number(p: &Path) -> Option<i64> {
    fs::read_to_string(p).ok()?.trim().parse().ok()
}
fn dirs(p: &Path) -> impl Iterator<Item = std::path::PathBuf> {
    p.read_dir()
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
}
pub fn sensors(root: &Path) -> String {
    let mut out = vec![];
    for d in dirs(&root.join("power_supply")) {
        if fs::read_to_string(d.join("type"))
            .unwrap_or_default()
            .trim()
            != "Battery"
        {
            continue;
        }
        if let Some(v) = number(&d.join("capacity")).filter(|v| (0..=100).contains(v)) {
            out.push(format!("АКБ {v}%"));
        }
        let watts = number(&d.join("power_now"))
            .map(|x| x as f64 / 1e6)
            .or_else(|| {
                Some(
                    number(&d.join("current_now"))? as f64 * number(&d.join("voltage_now"))? as f64
                        / 1e12,
                )
            });
        if let Some(w) = watts {
            out.push(format!("{:.1} Вт", w.abs()))
        }
        break;
    }
    for d in dirs(&root.join("hwmon")) {
        let name = fs::read_to_string(d.join("name")).unwrap_or_default();
        let label = match name.trim() {
            "amdgpu" => "GPU",
            "k10temp" => "CPU",
            _ => continue,
        };
        if label == "GPU" {
            if let Some(load) =
                number(&d.join("device/gpu_busy_percent")).filter(|v| (0..=100).contains(v))
            {
                out.push(format!("GPU {load}%"))
            }
        }
        if let Some(temp) = number(&d.join("temp1_input")).filter(|v| (-40000..=150000).contains(v))
        {
            out.push(format!("{} {}°C", label, temp / 1000))
        }
    }
    out.join("   ")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sensors_fixture() -> Result<()> {
        let t = tempfile::tempdir()?;
        let root = t.path();
        assert_eq!(sensors(root), "");
        let gpu = root.join("hwmon/hwmon1");
        let bat = root.join("power_supply/BAT1");
        fs::create_dir_all(gpu.join("device"))?;
        fs::create_dir_all(&bat)?;
        fs::write(gpu.join("name"), "amdgpu\n")?;
        fs::write(gpu.join("temp1_input"), "57000")?;
        fs::write(gpu.join("device/gpu_busy_percent"), "72")?;
        for (k, v) in [
            ("type", "Battery"),
            ("capacity", "65"),
            ("current_now", "1000000"),
            ("voltage_now", "7500000"),
        ] {
            fs::write(bat.join(k), v)?;
        }
        assert_eq!(sensors(root), "АКБ 65%   7.5 Вт   GPU 72%   GPU 57°C");
        Ok(())
    }
    #[test]
    fn verified_replace() -> Result<()> {
        let t = tempfile::tempdir()?;
        let app = t.path().join("app");
        let source = t.path().join("new");
        fs::write(&app, "old")?;
        fs::write(&source, "new")?;
        assert!(replace(&app, &source, "bad").is_err());
        assert_eq!(fs::read(&app)?, b"old");
        replace(&app, &source, &format!("{:x}", Sha256::digest(b"new")))?;
        assert_eq!(fs::read(&app)?, b"new");
        assert_eq!(fs::read(t.path().join("app.previous"))?, b"old");
        Ok(())
    }
    #[test]
    #[ignore = "download only"]
    fn live_installer() -> Result<()> {
        download_installer(tempfile::NamedTempFile::new()?.path())
    }
}

// Opt-in log for a single five-minute Deck session.
pub struct Metrics {
    file: fs::File,
    ticks: f64,
    previous: (std::time::Instant, u64),
    remaining: usize,
}
fn process_ticks() -> Result<u64> {
    let stat = fs::read_to_string("/proc/self/stat")?;
    let mut parts = stat
        .rsplit_once(')')
        .context("stat")?
        .1
        .split_whitespace()
        .skip(11);
    Ok(parts.next().context("utime")?.parse::<u64>()?
        + parts.next().context("stime")?.parse::<u64>()?)
}
impl Metrics {
    pub fn new(home: &Path) -> Result<Self> {
        use io::Write;
        let out = Command::new("getconf").arg("CLK_TCK").output()?;
        let ticks = std::str::from_utf8(&out.stdout)?.trim().parse::<f64>()?;
        ensure!(ticks > 0.0, "CLK_TCK");
        let dir = crate::config(home);
        let mut tmp = tempfile::NamedTempFile::new_in(&dir)?;
        writeln!(tmp, "unix_seconds,process_cpu_pct,rss_kib,sensors")?;
        let file = tmp.persist(dir.join("metrics.csv"))?;
        Ok(Self {
            file,
            ticks,
            previous: (std::time::Instant::now(), process_ticks()?),
            remaining: 100,
        })
    }
    pub fn record(&mut self, sensors: &str) -> Result<()> {
        use io::Write;
        if self.remaining == 0 {
            return Ok(());
        }
        let now = std::time::Instant::now();
        let ticks = process_ticks()?;
        let cpu = (ticks - self.previous.1) as f64 * 100.0
            / self.ticks
            / now.duration_since(self.previous.0).as_secs_f64();
        self.previous = (now, ticks);
        let status = fs::read_to_string("/proc/self/status")?;
        let rss = status
            .lines()
            .find(|l| l.starts_with("VmRSS:"))
            .and_then(|l| l.split_whitespace().nth(1))
            .context("RSS")?;
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs();
        writeln!(self.file, "{ts},{cpu:.2},{rss},{sensors}")?;
        self.remaining -= 1;
        Ok(())
    }
}
#[test]
fn log_sample() -> Result<()> {
    let h = tempfile::tempdir()?;
    fs::create_dir_all(crate::config(h.path()))?;
    let mut log = Metrics::new(h.path())?;
    log.record("GPU 20%")?;
    let data = fs::read_to_string(crate::config(h.path()).join("metrics.csv"))?;
    assert_eq!(data.lines().count(), 2);
    assert!(data.contains("GPU 20%"));
    Ok(())
}
#[test]
fn version_filter() -> Result<()> {
    let mut v = serde_json::json!({"tag_name":"v9.0.0","draft":false,"prerelease":false});
    assert_eq!(newer(&v)?, Some("v9.0.0"));
    v["draft"] = true.into();
    assert!(newer(&v)?.is_none());
    v["draft"] = false.into();
    v["tag_name"] = "v1.2.0".into();
    assert!(newer(&v)?.is_none());
    Ok(())
}
