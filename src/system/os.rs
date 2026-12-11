use super::util::{os_release, os_release_value};
use std::fs;

fn parse_os_name(content: &str) -> Option<String> {
    if let Some(pretty) = os_release_value(content, "PRETTY_NAME").filter(|v| !v.is_empty()) {
        return Some(pretty.to_string());
    }
    let name = os_release_value(content, "NAME").filter(|v| !v.is_empty())?;
    match os_release_value(content, "VERSION_ID").filter(|v| !v.is_empty()) {
        Some(ver) => Some(format!("{name} {ver}")),
        None => Some(name.to_string()),
    }
}

pub fn name() -> String {
    os_release()
        .as_deref()
        .and_then(parse_os_name)
        .unwrap_or_else(|| "Linux".to_string())
}

pub fn kernel() -> String {
    fs::read_to_string("/proc/sys/kernel/osrelease")
        .map_or_else(|_| "Unknown".to_string(), |s| s.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pretty_name_or_falls_back_to_name_version() {
        assert_eq!(
            parse_os_name("PRETTY_NAME=\"Ubuntu 26.04.1 LTS\"\nNAME=\"Ubuntu\"\n"),
            Some("Ubuntu 26.04.1 LTS".into())
        );
        assert_eq!(
            parse_os_name("NAME=\"Alpine Linux\"\nVERSION_ID=3.21\n"),
            Some("Alpine Linux 3.21".into())
        );
        assert_eq!(
            parse_os_name("NAME=\"CustomLinux\"\n"),
            Some("CustomLinux".into())
        );
        assert_eq!(parse_os_name("ID=linux\n"), None);
    }
}
