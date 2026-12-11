use std::fs;

fn parse_uptime(content: &str) -> Option<String> {
    let seconds = content
        .split_whitespace()
        .next()
        .and_then(|value| value.split('.').next())
        .and_then(|value| value.parse::<u64>().ok())?;

    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let minutes = (seconds % 3600) / 60;

    if days > 0 {
        Some(format!("{days}d {hours}h {minutes}m"))
    } else {
        Some(format!("{hours}h {minutes}m"))
    }
}

pub fn formatted() -> String {
    fs::read_to_string("/proc/uptime")
        .ok()
        .as_deref()
        .and_then(parse_uptime)
        .unwrap_or_else(|| "Unknown".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_days_hours_and_minutes() {
        assert_eq!(parse_uptime("3661.42 7000.00\n"), Some("1h 1m".into()));
        assert_eq!(parse_uptime("90061.00 0.00"), Some("1d 1h 1m".into()));
        assert_eq!(parse_uptime("45.99 0.00"), Some("0h 0m".into()));
        assert_eq!(parse_uptime(""), None);
        assert_eq!(parse_uptime("invalid"), None);
    }
}
