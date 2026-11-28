use super::{read_string, read_u64};
use std::{fs, path::Path};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct GpuDetails {
    pub(super) kind: Option<&'static str>,
    pub(super) current_mhz: Option<u32>,
    pub(super) max_mhz: Option<u32>,
}

pub(super) fn gpu_kind(label: &str) -> Option<&'static str> {
    let normalized = label.to_ascii_lowercase();
    if normalized.contains("intel iris xe")
        || (normalized.contains("intel") && normalized.contains("iris xe graphics"))
        || normalized.contains("intel iris pro")
        || normalized.contains("intel uhd graphics")
        || normalized.contains("intel hd graphics")
        || normalized.contains("radeon 780m")
        || normalized.contains("radeon 890m")
    {
        Some("integrated")
    } else if normalized.contains("geforce")
        || normalized.contains("radeon rx ")
        || normalized.contains("nvidia quadro")
    {
        Some("discrete")
    } else {
        None
    }
}

pub(super) fn drm_card_clock(root: &Path, gpu_label: &str) -> (Option<u32>, Option<u32>) {
    // Do not attach one card's clock to another card in multi-GPU computers.
    // Currently only Intel DRM frequency interfaces are supported.
    if !gpu_label.to_ascii_lowercase().contains("intel") {
        return (None, None);
    }
    let Ok(entries) = fs::read_dir(root) else {
        return (None, None);
    };
    let mut cards = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with("card")
            || !name[4..].chars().all(|ch| ch.is_ascii_digit())
            || name.len() == 4
        {
            continue;
        }
        let path = entry.path();
        if read_string(&path.join("device/vendor")).as_deref() == Some("0x8086") {
            cards.push(path);
        }
    }
    if cards.len() != 1 {
        return (None, None);
    }
    let card = &cards[0];
    let current = [
        "gt/gt0/rps_cur_freq_mhz",
        "device/gt/gt0/rps_cur_freq_mhz",
        "gt_cur_freq_mhz",
        "device/gt_cur_freq_mhz",
    ]
    .iter()
    .find_map(|relative| read_u64(&card.join(relative)).and_then(valid_gpu_mhz));
    let max = [
        "gt/gt0/rps_max_freq_mhz",
        "device/gt/gt0/rps_max_freq_mhz",
        "gt_max_freq_mhz",
        "device/gt_max_freq_mhz",
    ]
    .iter()
    .find_map(|relative| read_u64(&card.join(relative)).and_then(valid_gpu_mhz));
    (current, max)
}

pub(super) fn valid_gpu_mhz(value: u64) -> Option<u32> {
    if !(1..=8_000).contains(&value) {
        return None;
    }
    u32::try_from(value).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gpu_type_is_conservative() {
        assert_eq!(gpu_kind("Intel Iris Xe Graphics"), Some("integrated"));
        assert_eq!(gpu_kind("NVIDIA GeForce RTX 4060"), Some("discrete"));
        assert_eq!(gpu_kind("Unrecognized vendor 999"), None);
    }
}
