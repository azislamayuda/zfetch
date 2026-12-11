//! `--format json` document (schema v1).
use crate::{config::Config, system::SystemInfo};
use serde_json::{Map, Value, json};

/// JSON is a machine-readable contract: strings retain the v0.2 detector values;
/// disk usage is exported separately as numeric byte counters.
pub fn json_document(info: &SystemInfo, config: &Config) -> Value {
    let on = |key| config.modules.enabled(key);
    let mut system = Map::new();
    let mut hardware = Map::new();
    for (key, value) in [
        ("os", &info.os),
        ("kernel", &info.kernel),
        ("arch", &info.arch),
        ("virt", &info.virt),
        ("shell", &info.shell),
        ("de", &info.desktop),
        ("session", &info.session),
        ("wm", &info.wm),
        ("terminal", &info.terminal),
        ("packages", &info.packages),
    ] {
        if on(key) {
            system.insert(key.into(), json!(value));
        }
    }
    // JSON v1 contract: memory has no percentage, swap keeps it.
    for (key, value) in [
        ("host", info.host.clone()),
        ("bios", info.bios.clone()),
        ("cpu", info.cpu.clone()),
        ("gpu", info.gpu.clone()),
        ("memory", info.memory_text(false)),
        ("swap", info.swap_text(true)),
        ("local_ip", info.local_ip.clone()),
        ("load", info.load.clone()),
        ("uptime", info.uptime.clone()),
    ] {
        if on(key) {
            hardware.insert(key.into(), json!(value));
        }
    }
    if on("display") {
        hardware.insert("display".into(), json!(&info.displays));
    }
    if on("disk") {
        let disks: Vec<Value> = info
            .disks
            .iter()
            .filter(|d| config.display.show_efi || d.mount_point != "/boot/efi")
            .map(|d| {
                json!({
                    "mount_point": d.mount_point, "filesystem": d.filesystem,
                    "used_bytes": d.usage.used, "total_bytes": d.usage.total
                })
            })
            .collect();
        hardware.insert("disk".into(), json!(disks));
    }
    if on("battery") {
        let battery = info.battery.as_ref().map(|b| b.formatted(true));
        hardware.insert("battery".into(), json!(battery));
    }
    if on("temp") {
        let temp = info.temp_celsius.map(crate::system::temp::format_celsius);
        hardware.insert("temp".into(), json!(temp));
    }
    json!({
        "schema_version": 1,
        "zfetch_version": env!("CARGO_PKG_VERSION"),
        "identity": {"username": info.username, "hostname": info.hostname},
        "system": system,
        "hardware": hardware
    })
}
