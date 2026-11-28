//! Optional sysfs telemetry, read only with --hardware-details for enabled modules.
//! No subprocesses or network; missing or unreliable values are omitted, not guessed.
mod battery;
mod cpu;
mod display;
mod gpu;

use crate::{cli::Options, config::Config, system::SystemInfo};
use battery::{BatteryEstimate, battery_estimate, format_estimate};
use cpu::{CpuFrequencies, append_frequency, cpu_frequencies};
use display::{DisplayDetails, detect_displays};
use gpu::{GpuDetails, drm_card_clock, gpu_kind};
use serde_json::{Value, json};
use std::{fmt::Write, fs, path::Path};

#[derive(Debug, Default)]
pub struct HardwareTelemetry {
    cpu: Option<CpuFrequencies>,
    gpu: Option<GpuDetails>,
    battery: Option<BatteryEstimate>,
    displays: Vec<DisplayDetails>,
}

fn read_u64(path: &Path) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse::<u64>().ok()
}

fn read_string(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|value| value.trim().to_owned())
}

/// Enrich only modules selected by CLI/JSONC, and only when explicitly requested.
pub fn enrich(info: &mut SystemInfo, config: &Config, options: &Options) -> HardwareTelemetry {
    let mut telemetry = HardwareTelemetry::default();
    if !options.hardware_details {
        return telemetry;
    }
    if config.modules.enabled("cpu") {
        telemetry.cpu = cpu_frequencies(Path::new("/sys/devices/system/cpu/cpu0/cpufreq"));
        if let Some(frequencies) = telemetry.cpu {
            append_frequency(&mut info.cpu, frequencies);
        }
    }
    if config.modules.enabled("gpu") {
        let kind = gpu_kind(&info.gpu);
        let (current_mhz, max_mhz) = drm_card_clock(Path::new("/sys/class/drm"), &info.gpu);
        if kind.is_some() || current_mhz.is_some() || max_mhz.is_some() {
            if let Some(kind) = kind {
                let _ = write!(info.gpu, " | {kind}");
            }
            if let Some(current) = current_mhz {
                let _ = write!(info.gpu, " | Current {current} MHz");
            }
            if let Some(max) = max_mhz {
                let _ = write!(info.gpu, " | Max {max} MHz");
            }
            telemetry.gpu = Some(GpuDetails {
                kind,
                current_mhz,
                max_mhz,
            });
        }
    }
    if config.modules.enabled("battery") {
        telemetry.battery = battery_estimate(Path::new("/sys/class/power_supply"));
        if let (Some(battery), Some(estimate)) = (info.battery.as_mut(), telemetry.battery) {
            let _ = write!(battery.extra, " | {}", format_estimate(estimate));
        }
    }
    if config.modules.enabled("display") {
        telemetry.displays = detect_displays(Path::new("/sys/class/drm"), &info.displays);
        for detected in &telemetry.displays {
            if let Some(line) = info
                .displays
                .iter_mut()
                .find(|line| line.contains(&format!("({})", detected.connector)))
            {
                let _ = write!(line, " | {:.1}\"", detected.diagonal_inches);
            }
        }
    }
    telemetry
}

/// Stable optional structured additions for JSON clients; existing schema stays v1.
/// These fields are emitted only for requested modules with verified data.
pub fn augment_json(document: &mut Value, telemetry: &HardwareTelemetry) {
    let Some(hardware) = document.get_mut("hardware").and_then(Value::as_object_mut) else {
        return;
    };
    if let Some(cpu) = telemetry.cpu {
        hardware.insert(
            "cpu_details".into(),
            json!({
                "base_frequency_mhz": cpu.base_mhz,
                "max_frequency_mhz": cpu.max_mhz,
            }),
        );
    }
    if let Some(gpu) = &telemetry.gpu {
        hardware.insert(
            "gpu_details".into(),
            json!({
                "type": gpu.kind,
                "current_frequency_mhz": gpu.current_mhz,
                "max_frequency_mhz": gpu.max_mhz,
            }),
        );
    }
    if let Some(battery) = telemetry.battery {
        hardware.insert(
            "battery_details".into(),
            json!({
                "estimated_minutes": battery.minutes,
                "estimate_type": if battery.to_full { "until_full" } else { "remaining" },
            }),
        );
    }
    if !telemetry.displays.is_empty() {
        hardware.insert(
            "display_details".into(),
            json!(
                telemetry
                    .displays
                    .iter()
                    .map(|d| json!({
                        "connector": d.connector,
                        "width_mm": d.width_mm,
                        "height_mm": d.height_mm,
                        "diagonal_inches": (d.diagonal_inches * 10.0).round() / 10.0,
                    }))
                    .collect::<Vec<_>>()
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::{cpu::khz_to_mhz, gpu::valid_gpu_mhz};

    #[test]
    fn frequencies_validate_units() {
        assert_eq!(khz_to_mhz(4_400_000), Some(4_400));
        assert_eq!(khz_to_mhz(0), None);
        assert_eq!(khz_to_mhz(50_000_000), None);
        assert_eq!(valid_gpu_mhz(1_300), Some(1_300));
        assert_eq!(valid_gpu_mhz(0), None);
    }

    #[test]
    fn sprint021_real_world_iris_xe_and_kernel_base_label() {
        // Actual lspci description for Intel Tiger Lake (PCI ID 8086:9a49).
        assert_eq!(
            gpu_kind("Intel Corporation TigerLake-LP GT2 [Iris Xe Graphics]"),
            Some("integrated")
        );
        // Avoid treating an unknown vendor as an Intel iGPU by name alone.
        assert_eq!(gpu_kind("Unknown Iris Xe Graphics"), None);

        let mut formatted = String::from("Intel CPU");
        append_frequency(
            &mut formatted,
            CpuFrequencies {
                base_mhz: Some(1500),
                max_mhz: Some(4400),
            },
        );
        assert!(formatted.contains("Kernel Base 1.50 GHz"));
        assert!(formatted.contains("Max 4.40 GHz"));
    }

    #[test]
    fn json_metadata_opt_in() {
        let mut doc = json!({ "hardware": { "cpu": "model" } });
        let telemetry = HardwareTelemetry {
            cpu: Some(CpuFrequencies {
                base_mhz: Some(2600),
                max_mhz: Some(4400),
            }),
            battery: Some(BatteryEstimate {
                minutes: 95,
                to_full: false,
            }),
            ..HardwareTelemetry::default()
        };
        augment_json(&mut doc, &telemetry);
        assert_eq!(doc["hardware"]["cpu_details"]["max_frequency_mhz"], 4400);
        assert_eq!(doc["hardware"]["battery_details"]["estimated_minutes"], 95);
    }
}
