use super::read_string;
use std::{fs, path::Path};

#[derive(Debug, Clone, PartialEq)]
pub(super) struct DisplayDetails {
    pub(super) connector: String,
    pub(super) width_mm: u16,
    pub(super) height_mm: u16,
    pub(super) diagonal_inches: f64,
}

fn plausible_dimensions(width_mm: u16, height_mm: u16) -> bool {
    (50..=2_000).contains(&width_mm) && (50..=2_000).contains(&height_mm)
}

fn edid_dimensions_mm(edid: &[u8]) -> Option<(u16, u16)> {
    const HEADER: &[u8; 8] = &[0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00];
    if edid.len() < 128 || &edid[..8] != HEADER {
        return None;
    }
    // Prefer detailed timing descriptors (millimeters) to integer centimeters.
    for offset in [54, 72, 90, 108] {
        let descriptor = &edid[offset..offset + 18];
        if descriptor[0] == 0 && descriptor[1] == 0 {
            continue;
        }
        let width = u16::from(descriptor[12]) | (u16::from(descriptor[14] >> 4) << 8);
        let height = u16::from(descriptor[13]) | (u16::from(descriptor[14] & 0x0f) << 8);
        if plausible_dimensions(width, height) {
            return Some((width, height));
        }
    }
    let width = u16::from(edid[21]) * 10;
    let height = u16::from(edid[22]) * 10;
    plausible_dimensions(width, height).then_some((width, height))
}

pub(super) fn detect_displays(root: &Path, known_displays: &[String]) -> Vec<DisplayDetails> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut devices: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
    devices.sort();
    let mut found = Vec::new();
    for device in devices {
        let Some(dirname) = device.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some((card, connector)) = dirname.split_once('-') else {
            continue;
        };
        if !card.starts_with("card")
            || card.len() <= 4
            || !card[4..].chars().all(|ch| ch.is_ascii_digit())
        {
            continue;
        }
        if !known_displays
            .iter()
            .any(|line| line.contains(&format!("({connector})")))
        {
            continue;
        }
        if let Some(status) = read_string(&device.join("status"))
            && status != "connected"
        {
            continue;
        }
        let Ok(bytes) = fs::read(device.join("edid")) else {
            continue;
        };
        let Some((width_mm, height_mm)) = edid_dimensions_mm(&bytes) else {
            continue;
        };
        let diagonal_inches = f64::from(width_mm).hypot(f64::from(height_mm)) / 25.4;
        found.push(DisplayDetails {
            connector: connector.into(),
            width_mm,
            height_mm,
            diagonal_inches,
        });
    }
    // Multiple GPUs may expose identically named connectors. Avoid ambiguous matches.
    let mut duplicates = std::collections::HashSet::new();
    for item in &found {
        if found
            .iter()
            .filter(|other| other.connector == item.connector)
            .count()
            > 1
        {
            duplicates.insert(item.connector.clone());
        }
    }
    found.retain(|item| !duplicates.contains(&item.connector));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample_edid(width_mm: u16, height_mm: u16) -> [u8; 128] {
        let mut bytes = [0u8; 128];
        bytes[..8].copy_from_slice(&[0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00]);
        bytes[54] = 1; // nonzero pixel clock means detailed timing descriptor
        bytes[66] = width_mm as u8;
        bytes[67] = height_mm as u8;
        bytes[68] = (((width_mm >> 8) as u8) << 4) | ((height_mm >> 8) as u8 & 0x0f);
        bytes
    }

    #[test]
    fn edid_detailed_timing_size() {
        let edid = sample_edid(293, 165);
        assert_eq!(edid_dimensions_mm(&edid), Some((293, 165)));
        let inches = f64::from(293_u16).hypot(165.0) / 25.4;
        assert!((inches - 13.25).abs() < 0.1);
    }

    #[test]
    fn edid_cm_fallback_and_invalid_header() {
        let mut bytes = sample_edid(0, 0);
        bytes[21] = 30;
        bytes[22] = 17;
        assert_eq!(edid_dimensions_mm(&bytes), Some((300, 170)));
        bytes[0] = 42;
        assert_eq!(edid_dimensions_mm(&bytes), None);
    }
}
