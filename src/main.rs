mod packages;
mod pad;
mod ui;
use anyhow::{Context, Result};
use packages::*;
use serde_json::{json, Value};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
    process::Command,
    rc::Rc,
    sync::mpsc,
    time::Duration,
};
use ui::App;

#[derive(Clone)]
enum Job {
    Online,
    Install(Value),
    Zip(PathBuf),
    Remove(Package),
    Restore(Package),
    Theme(bool),
    Update,
    Open(&'static str),
    Folder,
}
impl Job {
    fn execute(self, home: &Path) -> Result<String> {
        match self {
            Self::Install(v) => install(home, Some(&v), None),
            Self::Zip(p) => install(home, None, Some(&p)),
            Self::Restore(p) => restore(home, &p),
            Self::Remove(p) => {
                let path = backup(home, &p)?;
                Ok(format!("Перемещено в {}", path.display()))
            }
            Self::Theme(zone) => {
                save(
                    home,
                    "config.json",
                    &json!({"activeTheme":if zone{"stalker"}else{"cyberpunk"}}),
                )?;
                Ok("Тема сохранена".into())
            }
            Self::Online | Self::Update => {
                let tmp = tempfile::NamedTempFile::new()?;
                let online = matches!(self, Self::Online);
                fetch(
                    if online {
                        STORE
                    } else {
                        "https://api.github.com/repos/linskay/steam-deck-cybermod/releases/latest"
                    },
                    tmp.path(),
                    4000000,
                )?;
                let data = read(tmp.path())?;
                if online {
                    let items = catalog(data)?;
                    save(home, "store.json", &Value::Array(items))?;
                    Ok("Магазин обновлён".into())
                } else {
                    let tag = field(&data, "tag_name")?;
                    let latest = semver::Version::parse(tag.trim_start_matches('v'))?;
                    Ok(
                        if latest > semver::Version::parse(env!("CARGO_PKG_VERSION"))? {
                            format!("Доступна версия {latest}. Откройте релизы.")
                        } else {
                            format!("Обновлений нет. Последний релиз {tag}")
                        },
                    )
                }
            }
            Self::Open(url) => open(url.as_ref()),
            Self::Folder => {
                let folder = home.join("Downloads");
                fs::create_dir_all(&folder)?;
                open(&folder)
            }
        }
    }
}
fn open(p: &Path) -> Result<String> {
    anyhow::ensure!(
        Command::new("xdg-open").arg(p).status()?.success(),
        "Не удалось открыть ссылку"
    );
    Ok("Открыто во внешнем приложении".into())
}
fn config(home: &Path) -> PathBuf {
    home.join(".config/cybermod")
}
fn save(home: &Path, key: &str, v: &Value) -> Result<()> {
    let path = config(home);
    fs::create_dir_all(&path)?;
    let f = tempfile::NamedTempFile::new_in(&path)?;
    serde_json::to_writer(&f, v)?;
    f.persist(path.join(key))?;
    Ok(())
}
struct Row(String, String, String, String, Job);
struct State {
    home: PathBuf,
    tab: usize,
    index: [usize; 5],
    rows: Vec<Row>,
    zone: bool,
    busy: bool,
    confirm: bool,
    status: String,
    tx: mpsc::Sender<Result<String>>,
}
impl State {
    fn reload(&mut self) -> Result<()> {
        self.rows.clear();
        self.zone = read(&config(&self.home).join("config.json")).unwrap_or_default()
            ["activeTheme"]
            == "stalker";
        let installed = scan(&self.home)?;
        match self.tab {
            0 | 1 => {
                let data = if self.tab == 0 {
                    serde_json::from_str(include_str!("../catalog/manifest.json"))?
                } else {
                    self.rows.push(Row("Обновить каталог".into(),"Decky".into(),"Получить список плагинов из магазина Decky. После загрузки он доступен офлайн.".into(),"Загрузить каталог".into(),Job::Online));
                    let path = config(&self.home).join("store.json");
                    if !path.exists() {
                        return Ok(());
                    }
                    read(&path)?
                };
                for v in catalog(data)? {
                    let name = field(&v, "name")?.to_owned();
                    let ver = field(&v["versions"][0], "name").unwrap_or("—");
                    let old = installed.iter().find(|p| p.decky && p.name == name);
                    let label = if old.is_some() {
                        "Заменить пакет"
                    } else {
                        "Установить"
                    };
                    let info = format!(
                        "{}   /   {}\n\n{}",
                        field(&v, "author").unwrap_or("Decky"),
                        ver,
                        v["description"].as_str().unwrap_or("")
                    );
                    self.rows.push(Row(
                        name,
                        old.map(|p| format!("✓ {}", p.version))
                            .unwrap_or(ver.into()),
                        info,
                        label.into(),
                        Job::Install(v),
                    ));
                }
            }
            2 => {
                for p in installed {
                    self.rows.push(Row(
                        p.name.clone(),
                        p.version.clone(),
                        format!(
                            "{}\n\n{}\n\nПосле удаления останется резервная копия.",
                            if p.decky {
                                "Decky Loader"
                            } else {
                                "CyberMod • сохранён без запуска"
                            },
                            p.path.display()
                        ),
                        "Удалить".into(),
                        Job::Remove(p),
                    ))
                }
                for p in backups(&self.home)? {
                    self.rows.push(Row(
                        format!("Копия • {}", p.name),
                        p.version.clone(),
                        format!(
                            "{}\n\nДля отката сначала удалите активную версию.",
                            p.path.display()
                        ),
                        "Восстановить".into(),
                        Job::Restore(p),
                    ));
                }
            }
            3 => {
                self.rows.push(Row("Открыть Downloads".into(),"ZIP".into(),"Поместите ZIP в ~/Downloads и нажмите R. Внутри нужен plugin.json или cybermod.plugin.json. Устанавливайте только доверенные пакеты.".into(),"Открыть папку".into(),Job::Folder));
                let path = self.home.join("Downloads");
                if path.exists() {
                    for e in path.read_dir()? {
                        let p = e?.path();
                        if p.extension().is_some_and(|s| s.eq_ignore_ascii_case("zip"))
                            && p.is_file()
                        {
                            self.rows.push(Row(
                                p.file_name().unwrap().to_string_lossy().into(),
                                "ZIP".into(),
                                format!(
                                    "{}\n\nЛокальный файл без подписи. Проверьте источник.",
                                    p.display()
                                ),
                                "Установить ZIP".into(),
                                Job::Zip(p),
                            ))
                        }
                    }
                }
            }
            _ => {
                for (name, z, desc) in [
                    ("Cyberpunk", false, "Night City • неоновый жёлтый и голубой"),
                    ("S.T.A.L.K.E.R.", true, "ПДА • зелёный и янтарный"),
                ] {
                    self.rows.push(Row(
                        name.into(),
                        if self.zone == z { "Активна" } else { "" }.into(),
                        desc.into(),
                        "Применить тему".into(),
                        Job::Theme(z),
                    ))
                }
                self.rows.push(Row(
                    "Проверить обновления".into(),
                    env!("CARGO_PKG_VERSION").into(),
                    "Сравнить установленную версию с последним релизом GitHub.".into(),
                    "Проверить".into(),
                    Job::Update,
                ));
                self.rows.push(Row(
                    "Релизы CyberMod".into(),
                    "GitHub".into(),
                    "Скачайте новую версию из репозитория linskay/steam-deck-cybermod.".into(),
                    "Открыть GitHub".into(),
                    Job::Open(RELEASES),
                ));
                self.rows.push(Row("Decky Loader".into(),if self.home.join("homebrew/plugins").is_dir(){"Есть папка"}else{"Нет папки"}.into(),"Установка и инструкции доступны на сайте Decky Loader. После смены плагинов перезапустите Loader.".into(),"Открыть сайт".into(),Job::Open("https://decky.xyz/")));
            }
        }
        Ok(())
    }
    fn refresh(&mut self) {
        if let Err(e) = self.reload() {
            self.status = format!("{e:#}")
        }
        self.index[self.tab] = self.index[self.tab].min(self.rows.len().saturating_sub(1));
    }
    fn draw(&self, app: &App) {
        let i = self.index[self.tab];
        let start = i / 6 * 6;
        let model = |f: fn(&Row) -> &String| -> ModelRc<SharedString> {
            Rc::new(VecModel::from(
                self.rows
                    .iter()
                    .skip(start)
                    .take(6)
                    .map(|r| SharedString::from(f(r).as_str()))
                    .collect::<Vec<_>>(),
            ))
            .into()
        };
        app.set_tab(self.tab as i32);
        app.set_selected((i % 6) as i32);
        app.set_zone(self.zone);
        app.set_names(model(|r| &r.0));
        app.set_versions(model(|r| &r.1));
        app.set_page(
            format!(
                "{} / {}     •     Всего {}",
                start / 6 + 1,
                self.rows.len().div_ceil(6).max(1),
                self.rows.len()
            )
            .into(),
        );
        app.set_status(self.status.clone().into());
        app.set_busy(self.busy);
        app.set_confirm(self.confirm);
        if let Some(r) = self.rows.get(i) {
            app.set_heading(r.0.as_str().into());
            app.set_info(if self.confirm{match r.4{Job::Restore(_)=>"Восстановить эту версию из копии?",Job::Remove(_)=>"Переместить пакет в резервную папку?\n\nB — отмена",_=>"Плагины Decky могут выполнять код с повышенными правами. Доверяете источнику?\n\nB — отмена"}.into()}else{r.2.as_str().into()});
            app.set_action(if self.confirm {
                "Подтвердить".into()
            } else {
                r.3.as_str().into()
            });
        } else {
            app.set_heading("Пока пусто".into());
            app.set_info("Установленные пакеты появятся здесь.".into());
            app.set_action("Открыть подборку".into())
        }
    }
    fn input(&mut self, key: i32) {
        if self.busy {
            return;
        }
        let prev = std::mem::take(&mut self.confirm);
        self.status.clear();
        let i = &mut self.index[self.tab];
        let max = self.rows.len().saturating_sub(1);
        match key {
            1 => *i = i.saturating_sub(1),
            2 => *i = (*i + 1).min(max),
            8 => *i = i.saturating_sub(6),
            9 => *i = (*i + 6).min(max),
            20..=25 => *i = (*i / 6 * 6 + key as usize - 20).min(max),
            6 if prev => (),
            5 if !self.rows.is_empty() => {
                let job = self.rows[*i].4.clone();
                if !prev
                    && matches!(
                        job,
                        Job::Install(_) | Job::Zip(_) | Job::Remove(_) | Job::Restore(_)
                    )
                {
                    self.confirm = true;
                    self.status = "Подтвердите действие или нажмите B".into();
                    return;
                }
                self.busy = true;
                let tx = self.tx.clone();
                let home = self.home.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(job.execute(&home));
                });
            }
            _ => {
                self.tab = match key {
                    3 => (self.tab + 4) % 5,
                    4 => (self.tab + 1) % 5,
                    10..=14 => key as usize - 10,
                    7 => self.tab,
                    _ => 0,
                };
                self.refresh()
            }
        }
    }
}
fn stats(prev: &mut Option<(u64, u64)>) -> Option<String> {
    let data = fs::read_to_string("/proc/meminfo").ok()?;
    let get = |key: &str| {
        data.lines()
            .find(|l| l.starts_with(key))?
            .split_whitespace()
            .nth(1)?
            .parse::<u64>()
            .ok()
    };
    let total = get("MemTotal:")?;
    let used = total.checked_sub(get("MemAvailable:")?)?;
    let cpu = fs::read_to_string("/proc/stat").ok()?;
    let v = cpu
        .lines()
        .next()?
        .split_whitespace()
        .skip(1)
        .take(8)
        .map(str::parse)
        .collect::<Result<Vec<u64>, _>>()
        .ok()?;
    let sum: u64 = v.iter().sum();
    let idle = v.get(3)? + v.get(4)?;
    let pct = prev
        .replace((sum, idle))
        .and_then(|(s, i)| {
            Some(
                100u64
                    .saturating_sub((idle.checked_sub(i)? * 100).checked_div(sum.checked_sub(s)?)?),
            )
        })
        .map(|p| format!("{p}%"))
        .unwrap_or("…".into());
    Some(format!(
        "CPU  {pct}      RAM  {:.1} / {:.1} GiB",
        used as f64 / 1048576.,
        total as f64 / 1048576.
    ))
}
fn main() -> Result<()> {
    let home = PathBuf::from(std::env::var_os("HOME").context("HOME")?);
    if std::env::var_os("FONTCONFIG_FILE").is_none()
        && Path::new("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf").exists()
    {
        let path = config(&home).join("fonts.conf");
        fs::create_dir_all(config(&home))?;
        let file = tempfile::NamedTempFile::new_in(config(&home))?;
        fs::write(file.path(), include_str!("fonts.conf"))?;
        file.persist(&path)?;
        std::env::set_var("FONTCONFIG_FILE", path);
    }
    let app = App::new()?;
    let (tx, rx) = mpsc::channel();
    let mut state = State {
        home,
        tab: 0,
        index: [0; 5],
        rows: vec![],
        zone: false,
        busy: false,
        confirm: false,
        status: String::new(),
        tx,
    };
    state.refresh();
    state.draw(&app);
    let shared = Rc::new(RefCell::new(state));
    let s = shared.clone();
    let weak = app.as_weak();
    app.on_input(move |key| {
        let mut state = s.borrow_mut();
        state.input(key);
        state.draw(&weak.unwrap());
    });
    let weak = app.as_weak();
    let timer = slint::Timer::default();
    let mut prev = None;
    app.set_stats(stats(&mut prev).unwrap_or_default().into());
    let mut tick = 0;
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(250),
        move || {
            let app = weak.unwrap();
            tick += 1;
            if tick == 12 {
                tick = 0;
                app.set_stats(stats(&mut prev).unwrap_or_default().into());
            }
            if let Ok(result) = rx.try_recv() {
                let mut state = shared.borrow_mut();
                state.busy = false;
                state.status = result.unwrap_or_else(|e| format!("{e:#}"));
                state.refresh();
                state.draw(&app);
            }
        },
    );
    pad::listen(app.as_weak());
    app.run()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_round_trip_and_removed_theme() -> Result<()> {
        let h = tempfile::tempdir()?;
        let home = h.path();
        save(home, "config.json", &json!({"activeTheme":"legacy"}))?;
        let mut s = State {
            home: home.into(),
            tab: 4,
            index: [0; 5],
            rows: vec![],
            zone: false,
            busy: false,
            confirm: false,
            status: String::new(),
            tx: mpsc::channel().0,
        };
        s.reload()?;
        assert!(!s.zone);
        Job::Theme(true).execute(home)?;
        s.reload()?;
        assert!(s.zone);
        Job::Theme(false).execute(home)?;
        s.reload()?;
        assert!(!s.zone);
        s.input(10);
        s.input(2);
        s.input(5);
        assert!(s.confirm);
        s.input(6);
        assert!(!s.confirm && !s.busy);
        s.input(4);
        s.input(3);
        assert_eq!(s.index[0], 1);
        Ok(())
    }
}
