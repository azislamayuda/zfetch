use super::read_u64;
use std::{fmt::Write, path::Path};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct CpuFrequencies {
    pub(super) base_mhz: Option<u32>,
    pub(super) max_mhz: Option<u32>,
}

pub(super) fn khz_to_mhz(khz: u64) -> Option<u32> {
    // Refuse bogus zero or implausible frequencies.
    if !(100_000..=12_000_000).contains(&khz) {
        return None;
    }
    u32::try_from(khz / 1_000).ok()
}

pub(super) fn cpu_frequencies(root: &Path) -> Option<CpuFrequencies> {
    let base_mhz = read_u64(&root.join("base_frequency")).and_then(khz_to_mhz);
    let max_mhz = read_u64(&root.join("cpuinfo_max_freq")).and_then(khz_to_mhz);
    if base_mhz.is_none() && max_mhz.is_none() {
        return None;
    }
    // Firmware may expose inconsistent base/max metadata; avoid showing nonsense.
    let base_mhz = match (base_mhz, max_mhz) {
        (Some(base), Some(max)) if base > max => None,
        (value, _) => value,
    };
    Some(CpuFrequencies { base_mhz, max_mhz })
}

pub(super) fn append_frequency(info: &mut String, frequencies: CpuFrequencies) {
    if let Some(base) = frequencies.base_mhz {
        let _ = write!(info, " | Kernel Base {:.2} GHz", f64::from(base) / 1_000.0);
    }
    if let Some(max) = frequencies.max_mhz {
        let _ = write!(info, " | Max {:.2} GHz", f64::from(max) / 1_000.0);
    }
}
