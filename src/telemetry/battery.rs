use super::{read_string, read_u64};
use std::{fs, path::Path};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct BatteryEstimate {
    pub(super) minutes: u32,
    pub(super) to_full: bool,
}

pub(super) fn estimate_minutes(
    status: &str,
    now: u64,
    full: Option<u64>,
    rate: u64,
) -> Option<BatteryEstimate> {
    if rate == 0 {
        return None;
    }
    let (remaining, to_full) = match status {
        "Discharging" => (now, false),
        "Charging" => (full?.checked_sub(now)?, true),
        _ => return None,
    };
    if remaining == 0 {
        return None;
    }
    let rounded = (u128::from(remaining) * 60 + u128::from(rate) / 2) / u128::from(rate);
    if rounded == 0 || rounded > 72 * 60 {
        return None;
    }
    Some(BatteryEstimate {
        minutes: u32::try_from(rounded).ok()?,
        to_full,
    })
}

pub(super) fn battery_estimate(root: &Path) -> Option<BatteryEstimate> {
    let entries = fs::read_dir(root).ok()?;
    let mut batteries: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
    batteries.sort();
    for path in batteries {
        if read_string(&path.join("type")).as_deref() != Some("Battery") {
            continue;
        }
        let Some(status) = read_string(&path.join("status")) else {
            continue;
        };
        // uWh / uW and uAh / uA both yield hours. Never mix units.
        for (now_name, full_name, rate_name) in [
            ("energy_now", "energy_full", "power_now"),
            ("charge_now", "charge_full", "current_now"),
        ] {
            if let (Some(now), Some(rate)) = (
                read_u64(&path.join(now_name)),
                read_u64(&path.join(rate_name)),
            ) {
                let full = read_u64(&path.join(full_name));
                if let Some(estimate) = estimate_minutes(&status, now, full, rate) {
                    return Some(estimate);
                }
            }
        }
    }
    None
}

pub(super) fn format_estimate(estimate: BatteryEstimate) -> String {
    let suffix = if estimate.to_full {
        "to full"
    } else {
        "remaining"
    };
    let hours = estimate.minutes / 60;
    let minutes = estimate.minutes % 60;
    if hours == 0 {
        format!("~{minutes}m {suffix}")
    } else {
        format!("~{hours}h {minutes:02}m {suffix}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn battery_discharge_and_charge_estimates() {
        assert_eq!(
            estimate_minutes("Discharging", 25_000, Some(40_000), 10_000),
            Some(BatteryEstimate {
                minutes: 150,
                to_full: false
            })
        );
        assert_eq!(
            estimate_minutes("Charging", 30_000, Some(40_000), 20_000),
            Some(BatteryEstimate {
                minutes: 30,
                to_full: true
            })
        );
        assert_eq!(estimate_minutes("Full", 40_000, Some(40_000), 10_000), None);
        assert_eq!(estimate_minutes("Discharging", 1_000, None, 0), None);
        assert_eq!(
            estimate_minutes("Charging", 50_000, Some(40_000), 10_000),
            None
        );
    }
}
