// CyberMod v1 ABI: run(available_ram_mib: i32) -> i32. No WASI or host imports.
use crate::packages::{read, Package};
use anyhow::{ensure, Context, Result};
use wasmi::{Config, Engine, Linker, Module, Store, StoreLimitsBuilder};

pub fn supported(p: &Package) -> bool {
    !p.decky && read(&p.path.join("cybermod.plugin.json")).is_ok_and(|v| v["runtime"] == "wasm-v1")
}
fn bytes(p: &Package) -> Result<Vec<u8>> {
    ensure!(supported(p), "Нужен wasm-v1");
    let path = p.path.join("main.wasm");
    let m = path.symlink_metadata().context("Нет main.wasm")?;
    ensure!(
        m.is_file() && m.len() <= 1024 * 1024,
        "Ожидался main.wasm до 1 МиБ"
    );
    Ok(std::fs::read(path)?)
}
pub fn validate(p: &Package) -> Result<()> {
    prepare(&bytes(p)?)?;
    Ok(())
}
pub fn run(p: &Package) -> Result<String> {
    let ram = std::fs::read_to_string("/proc/meminfo")?
        .lines()
        .find(|l| l.starts_with("MemAvailable:"))
        .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())
        .context("MemAvailable")?
        / 1024;
    let value = execute(&bytes(p)?, ram.try_into()?)?;
    Ok(format!("{} • результат {value}", p.name))
}
type Runtime = (Store<wasmi::StoreLimits>, wasmi::TypedFunc<i32, i32>);
fn prepare(bytes: &[u8]) -> Result<Runtime> {
    let mut cfg = Config::default();
    cfg.consume_fuel(true);
    let engine = Engine::new(&cfg);
    let module = Module::new(&engine, bytes)?;
    let limits = StoreLimitsBuilder::new()
        .memory_size(8 * 1024 * 1024)
        .memories(1)
        .tables(1)
        .table_elements(1024)
        .instances(1)
        .build();
    let mut store = Store::new(&engine, limits);
    store.limiter(|s| s);
    store.set_fuel(1_000_000)?;
    let instance = Linker::new(&engine)
        .instantiate(&mut store, &module)?
        .ensure_no_start(&mut store)?;
    let f = instance.get_typed_func::<i32, i32>(&store, "run")?;
    Ok((store, f))
}
fn execute(bytes: &[u8], ram: i32) -> Result<i32> {
    let (mut store, f) = prepare(bytes)?;
    Ok(f.call(&mut store, ram)?)
}
#[test]
fn isolated_module() -> Result<()> {
    // (module (func (export "run") (param i32) (result i32) local.get 0))
    let mut module =
        b"\0asm\x01\0\0\0\x01\x06\x01\x60\x01\x7f\x01\x7f\x03\x02\x01\0\x07\x07\x01\x03run\0\0"
            .to_vec();
    let mut ok = module.clone();
    ok.extend_from_slice(b"\x0a\x06\x01\x04\x00\x20\x00\x0b");
    assert_eq!(execute(&ok, 123)?, 123);
    module.extend_from_slice(b"\x0a\x09\x01\x07\x00\x03\x7f\x0c\x00\x0b\x0b");

    assert!(execute(&module, 0)
        .unwrap_err()
        .to_string()
        .contains("fuel"));
    Ok(())
}
