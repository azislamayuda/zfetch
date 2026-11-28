use super::package_db;
use std::{env, path::Path};

pub fn name() -> String {
    let shell = env::var("SHELL").unwrap_or_default();
    format_shell(&shell, package_db::installed_version)
}

// dpkg has only the upstream version ("5.3"), not bash's patch level ("5.3.9").
fn format_shell(shell: &str, version: impl Fn(&str) -> Option<String>) -> String {
    if shell.is_empty() {
        return "Unknown".to_string();
    }
    let executable = Path::new(shell)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Unknown");
    // dpkg only knows the system bash; a bash elsewhere may be another version.
    let packaged = matches!(shell, "/bin/bash" | "/usr/bin/bash");
    match (executable, packaged.then(|| version("bash")).flatten()) {
        ("bash", Some(v)) => format!("bash {v}"),
        (other, _) => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_name_and_package_version() {
        let dpkg = |_: &str| Some("5.3".to_string());
        let none = |_: &str| None;
        assert_eq!(format_shell("/bin/bash", dpkg), "bash 5.3");
        assert_eq!(format_shell("/bin/bash", none), "bash");
        assert_eq!(format_shell("/usr/local/bin/bash", dpkg), "bash");
        assert_eq!(format_shell("/usr/bin/zsh", dpkg), "zsh");
        assert_eq!(format_shell("", dpkg), "Unknown");
    }
}
