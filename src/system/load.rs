//! System load average from `/proc/loadavg` (1m, 5m, 15m).
use std::fs;

fn parse_loadavg(content: &str) -> Option<String> {
    let mut parts = content.split_whitespace();
    let one = parts.next()?.parse::<f64>().ok()?;
    let five = parts.next()?.parse::<f64>().ok()?;
    let fifteen = parts.next()?.parse::<f64>().ok()?;
    if !one.is_finite() || !five.is_finite() || !fifteen.is_finite() {
        return None;
    }
    Some(format!("{one:.2}, {five:.2}, {fifteen:.2}"))
}

pub fn average() -> String {
    fs::read_to_string("/proc/loadavg")
        .ok()
        .as_deref()
        .and_then(parse_loadavg)
        .unwrap_or_else(|| "Unknown".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_loadavg_and_rejects_garbage() {
        assert_eq!(
            parse_loadavg("0.42 0.38 0.31 1/412 9876\n"),
            Some("0.42, 0.38, 0.31".into())
        );
        assert_eq!(
            parse_loadavg("1.5 2.0 3.25"),
            Some("1.50, 2.00, 3.25".into())
        );
        assert_eq!(parse_loadavg("0.10 0.20"), None);
        assert_eq!(parse_loadavg("not numbers here"), None);
        assert_eq!(parse_loadavg(""), None);
    }
}
