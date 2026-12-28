//! Safe cross-distro CPU/system temperature reader.
//! Prefers `/sys/class/hwmon` (known CPU/ACPI drivers) and falls back to
//! `/sys/class/thermal/thermal_zone*`. Returns `None` cleanly in containers or
//! VMs without readable thermal sensors.
use std::{fs, path::Path};

fn millicelsius_to_celsius(raw: &str) -> Option<f64> {
    let milli = raw.trim().parse::<i64>().ok()?;
    let celsius = milli as f64 / 1000.0;
    if (-20.0..=150.0).contains(&celsius) {
        Some(celsius)
    } else {
        None
    }
}

fn hwmon_priority(driver: &str) -> Option<u8> {
    match driver.trim().to_ascii_lowercase().as_str() {
        "coretemp" | "k10temp" | "zenpower" | "cpu_thermal" => Some(0),
        "thinkpad" | "dell_smm" | "soc_thermal" | "asus-ec-sensors" => Some(1),
        "acpitz" | "x86_pkg_temp" => Some(2),
        _ => None,
    }
}

fn thermal_zone_priority(zone_type: &str) -> Option<u8> {
    let lower = zone_type.trim().to_ascii_lowercase();
    if lower == "x86_pkg_temp" || lower.contains("cpu") {
        Some(0)
    } else if lower.contains("soc") || lower == "acpitz" {
        Some(1)
    } else {
        None
    }
}

fn read_hwmon_in(root: &Path) -> Option<f64> {
    let mut entries: Vec<_> = fs::read_dir(root)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();

    let mut best: Option<(u8, f64)> = None;
    for dir in entries {
        let Ok(name) = fs::read_to_string(dir.join("name")) else {
            continue;
        };
        let Some(priority) = hwmon_priority(&name) else {
            continue;
        };
        let Some(celsius) = ["temp1_input", "temp2_input", "temp3_input", "temp4_input"]
            .into_iter()
            .find_map(|file| {
                fs::read_to_string(dir.join(file))
                    .ok()
                    .and_then(|raw| millicelsius_to_celsius(&raw))
            })
        else {
            continue;
        };
        if best.is_none_or(|(best_prio, _)| priority < best_prio) {
            best = Some((priority, celsius));
            if priority == 0 {
                break;
            }
        }
    }
    best.map(|(_, temp)| temp)
}

fn read_thermal_zones_in(root: &Path) -> Option<f64> {
    let mut entries: Vec<_> = fs::read_dir(root)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("thermal_zone"))
        })
        .collect();
    entries.sort();

    let mut best: Option<(u8, f64)> = None;
    for dir in entries {
        let Ok(zone_type) = fs::read_to_string(dir.join("type")) else {
            continue;
        };
        let Some(priority) = thermal_zone_priority(&zone_type) else {
            continue;
        };
        let Ok(raw) = fs::read_to_string(dir.join("temp")) else {
            continue;
        };
        let Some(celsius) = millicelsius_to_celsius(&raw) else {
            continue;
        };
        if best.is_none_or(|(best_prio, _)| priority < best_prio) {
            best = Some((priority, celsius));
            if priority == 0 {
                break;
            }
        }
    }
    best.map(|(_, temp)| temp)
}

pub fn format_celsius(celsius: f64) -> String {
    format!("{celsius:.1}°C")
}

pub fn cpu_celsius() -> Option<f64> {
    read_hwmon_in(Path::new("/sys/class/hwmon"))
        .or_else(|| read_thermal_zones_in(Path::new("/sys/class/thermal")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn scratch(label: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("zfetch-temp-{label}-{nanos}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn converts_and_validates_millicelsius() {
        assert_eq!(millicelsius_to_celsius("48500\n"), Some(48.5));
        assert_eq!(millicelsius_to_celsius("0"), Some(0.0));
        assert_eq!(millicelsius_to_celsius("-50000"), None);
        assert_eq!(millicelsius_to_celsius("250000"), None);
        assert_eq!(millicelsius_to_celsius("invalid"), None);
        assert_eq!(format_celsius(48.5), "48.5°C");
    }

    #[test]
    fn prefers_coretemp_over_acpitz_in_hwmon() {
        let root = scratch("hwmon");
        fs::create_dir_all(root.join("hwmon0")).unwrap();
        fs::write(root.join("hwmon0/name"), "acpitz\n").unwrap();
        fs::write(root.join("hwmon0/temp1_input"), "55000\n").unwrap();

        fs::create_dir_all(root.join("hwmon1")).unwrap();
        fs::write(root.join("hwmon1/name"), "coretemp\n").unwrap();
        fs::write(root.join("hwmon1/temp2_input"), "46200\n").unwrap();

        assert_eq!(read_hwmon_in(&root), Some(46.2));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn reads_thermal_zone_fallback_and_ignores_missing_dir() {
        let root = scratch("thermal");
        fs::create_dir_all(root.join("thermal_zone0")).unwrap();
        fs::write(root.join("thermal_zone0/type"), "x86_pkg_temp\n").unwrap();
        fs::write(root.join("thermal_zone0/temp"), "51300\n").unwrap();

        assert_eq!(read_thermal_zones_in(&root), Some(51.3));
        assert_eq!(read_thermal_zones_in(&root.join("nonexistent")), None);
        fs::remove_dir_all(&root).unwrap();
    }
}
