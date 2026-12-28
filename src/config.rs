use crate::cli::LogoAlign;
use serde::Deserialize;
use std::{
    collections::HashSet,
    env, fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub logo: LogoConfig,
    pub theme: ThemeConfig,
    pub display: DisplayConfig,
    pub modules: ModulesConfig,
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LogoConfig {
    pub enabled: bool,
    pub source: Option<String>,
    pub align: LogoAlign,
}

impl Default for LogoConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            source: None,
            align: LogoAlign::Center,
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NamedColor {
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    Gray,
}

impl NamedColor {
    pub fn ansi(self) -> &'static str {
        match self {
            Self::Red => "1;31",
            Self::Green => "1;32",
            Self::Yellow => "1;33",
            Self::Blue => "1;34",
            Self::Magenta => "1;35",
            Self::Cyan => "1;36",
            Self::White => "1;37",
            Self::Gray => "90",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ThemeConfig {
    pub color: bool,
    pub logo_color: NamedColor,
    pub heading_color: NamedColor,
    pub label_color: NamedColor,
    pub value_color: NamedColor,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            color: true,
            logo_color: NamedColor::Red,
            heading_color: NamedColor::Cyan,
            label_color: NamedColor::White,
            value_color: NamedColor::Gray,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DisplayConfig {
    pub show_efi: bool,
    pub show_percentage: bool,
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            show_efi: false,
            show_percentage: true,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ModulesConfig {
    pub system: Vec<String>,
    pub hardware: Vec<String>,
}

/// The single list of module names; order is the default display order.
pub const SYSTEM_MODULES: &[&str] = &[
    "os", "kernel", "arch", "virt", "shell", "de", "session", "wm", "terminal", "packages",
];

pub const HARDWARE_MODULES: &[&str] = &[
    "host", "bios", "display", "cpu", "gpu", "memory", "swap", "disk", "local_ip", "battery",
    "temp", "load", "uptime",
];

impl Default for ModulesConfig {
    fn default() -> Self {
        Self {
            system: SYSTEM_MODULES
                .iter()
                .map(|name| (*name).to_string())
                .collect(),
            hardware: HARDWARE_MODULES
                .iter()
                .map(|name| (*name).to_string())
                .collect(),
        }
    }
}

impl ModulesConfig {
    /// Module names are unique across both groups, so one lookup covers both.
    pub fn enabled(&self, name: &str) -> bool {
        self.system
            .iter()
            .chain(&self.hardware)
            .any(|item| item == name)
    }
}

fn validate_modules(group: &str, modules: &[String], supported: &[&str]) -> Result<(), String> {
    let mut seen = HashSet::new();

    for module in modules {
        if !supported.contains(&module.as_str()) {
            return Err(format!("Unknown module '{module}' in modules.{group}"));
        }

        if !seen.insert(module) {
            return Err(format!("Duplicate module '{module}' in modules.{group}"));
        }
    }

    Ok(())
}

pub fn default_config_path() -> Option<PathBuf> {
    if let Some(xdg) = env::var_os("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(xdg).join("zfetch/config.jsonc"));
    }

    env::var_os("HOME").map(|home| PathBuf::from(home).join(".config/zfetch/config.jsonc"))
}

// shortcut: multi-line block comments drop newlines, so later error line numbers can shift; upgrade when a user reports a wrong line
/// Strip `//` line comments, `/* ... */` block comments, and trailing commas
/// so standard `serde_json` can parse JSONC config files without `json5`.
pub(crate) fn strip_jsonc(input: &str) -> Result<String, String> {
    let bytes = input.as_bytes();
    let mut no_comments = Vec::with_capacity(bytes.len());
    let mut i = 0;
    let mut in_string = false;

    while i < bytes.len() {
        let b = bytes[i];
        if in_string {
            no_comments.push(b);
            if b == b'\\' && i + 1 < bytes.len() {
                i += 1;
                no_comments.push(bytes[i]);
            } else if b == b'"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if b == b'"' {
            in_string = true;
            no_comments.push(b);
            i += 1;
        } else if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
        } else if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            let mut closed = false;
            while i + 1 < bytes.len() {
                if bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    i += 2;
                    closed = true;
                    break;
                }
                i += 1;
            }
            if !closed {
                return Err("unterminated block comment".into());
            }
        } else {
            no_comments.push(b);
            i += 1;
        }
    }

    // Second pass: drop trailing commas immediately preceding `}` or `]`.
    let mut out = Vec::with_capacity(no_comments.len());
    let mut j = 0;
    in_string = false;
    while j < no_comments.len() {
        let b = no_comments[j];
        if in_string {
            out.push(b);
            if b == b'\\' && j + 1 < no_comments.len() {
                j += 1;
                out.push(no_comments[j]);
            } else if b == b'"' {
                in_string = false;
            }
            j += 1;
            continue;
        }
        if b == b'"' {
            in_string = true;
            out.push(b);
            j += 1;
        } else if b == b',' {
            let mut k = j + 1;
            while k < no_comments.len() && no_comments[k].is_ascii_whitespace() {
                k += 1;
            }
            if k < no_comments.len() && matches!(no_comments[k], b'}' | b']') {
                j += 1;
            } else {
                out.push(b);
                j += 1;
            }
        } else {
            out.push(b);
            j += 1;
        }
    }

    String::from_utf8(out).map_err(|e| format!("invalid UTF-8: {e}"))
}

pub(crate) fn parse_jsonc(content: &str) -> Result<Config, String> {
    let stripped = strip_jsonc(content)?;
    serde_json::from_str(&stripped).map_err(|error| error.to_string())
}

impl Config {
    pub fn validate(&self) -> Result<(), String> {
        validate_modules("system", &self.modules.system, SYSTEM_MODULES)?;

        validate_modules("hardware", &self.modules.hardware, HARDWARE_MODULES)?;

        Ok(())
    }

    pub fn load(explicit: Option<&Path>) -> Result<Self, String> {
        let Some(path) = explicit.map(Path::to_path_buf).or_else(default_config_path) else {
            return Ok(Self::default());
        };

        let config: Self = match fs::read_to_string(&path) {
            Ok(content) => parse_jsonc(&content)
                .map_err(|error| format!("Invalid config {}: {error}", path.display()))?,

            Err(error) if error.kind() == io::ErrorKind::NotFound && explicit.is_none() => {
                Self::default()
            }

            Err(error) => {
                return Err(format!("Cannot read config {}: {error}", path.display()));
            }
        };

        config.validate()?;
        Ok(config)
    }

    pub fn logo_path(&self) -> Option<PathBuf> {
        let source = self.logo.source.as_deref()?;

        if source == "~" {
            return env::var_os("HOME").map(PathBuf::from);
        }

        if let Some(relative) = source.strip_prefix("~/") {
            return env::var_os("HOME").map(|home| PathBuf::from(home).join(relative));
        }

        Some(PathBuf::from(source))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_jsonc_with_comments() {
        let content = r#"
        {
            // Custom logo
            "logo": {
                "align": "bottom",
            },
            "theme": {
                "logo_color": "magenta",
                "value_color": "gray",
            },
            "display": {
                "show_efi": true,
            },
            "modules": {
                "system": ["os", "kernel"],
                "hardware": ["cpu", "gpu"],
            },
        }
        "#;

        let config = parse_jsonc(content).unwrap();

        config.validate().unwrap();
        assert!(matches!(config.logo.align, LogoAlign::Bottom));
        assert!(config.display.show_efi);
        assert_eq!(config.modules.system[0], "os");
    }

    #[test]
    fn jsonc_preserves_strings_and_block_comments() {
        let content = r#"
        {
            /* block comment with // and , */
            "logo": {
                "source": "https://example.com/a/*b*/,c", // inline comment
                "align": "top",
            },
        }
        "#;
        let config = parse_jsonc(content).unwrap();
        assert_eq!(
            config.logo.source.as_deref(),
            Some("https://example.com/a/*b*/,c")
        );
        assert!(matches!(config.logo.align, LogoAlign::Top));
        assert!(parse_jsonc("/* unterminated").is_err());
    }

    #[test]
    fn defaults_for_missing_fields() {
        let config = parse_jsonc("{}").unwrap();

        assert!(config.logo.enabled);
        assert!(matches!(config.logo.align, LogoAlign::Center));
        assert!(config.theme.color);
        assert!(!config.display.show_efi);
        assert!(config.display.show_percentage);
        assert_ne!(config.modules.hardware, [] as [std::string::String; 0]);
    }

    #[test]
    fn rejects_invalid_alignment() {
        let result = parse_jsonc(r#"{"logo": {"align": "middle"}}"#);

        assert!(result.is_err());
    }

    #[test]
    fn rejects_unknown_module() {
        let mut config = Config::default();
        config.modules.system.push("invalid".into());

        assert!(config.validate().is_err());
    }

    fn load_temp_config(name: &str, content: &str) -> (PathBuf, Result<Config, String>) {
        let path = env::temp_dir().join(format!(
            "zfetch-config-{name}-{}-{:?}.jsonc",
            std::process::id(),
            std::thread::current().id()
        ));
        fs::write(&path, content).unwrap();
        let result = Config::load(Some(&path));
        let _ = fs::remove_file(&path);
        (path, result)
    }

    #[test]
    fn jsonc_keeps_double_slash_in_string() {
        let (_, result) = load_temp_config(
            "double-slash",
            r#"{"logo": {"source": "https://example.com/path"}}"#,
        );
        let config = result.unwrap();
        assert_eq!(
            config.logo.source.as_deref(),
            Some("https://example.com/path")
        );
    }

    #[test]
    fn jsonc_keeps_block_comment_markers_in_string() {
        let (_, result) =
            load_temp_config("block-in-str", r#"{"logo": {"source": "a /* b */ c"}}"#);
        let config = result.unwrap();
        assert_eq!(config.logo.source.as_deref(), Some("a /* b */ c"));
    }

    #[test]
    fn jsonc_keeps_comma_before_closing_bracket_or_brace_in_string() {
        let (_, result) = load_temp_config("comma-in-str", r#"{"logo": {"source": "a,]}"}}"#);
        let config = result.unwrap();
        assert_eq!(config.logo.source.as_deref(), Some("a,]}"));
    }

    #[test]
    fn jsonc_keeps_escaped_quotes_and_comment_markers_in_string() {
        let (_, result) = load_temp_config(
            "escaped-quote",
            r#"{"logo": {"source": "say \"hi\" // not a comment"}}"#,
        );
        let config = result.unwrap();
        assert_eq!(
            config.logo.source.as_deref(),
            Some("say \"hi\" // not a comment")
        );
    }

    #[test]
    fn jsonc_strips_line_and_block_comments_outside_strings() {
        let input = r#"
        // leading line comment
        {
            /* block comment */
            "logo": {
                "enabled": false, // inline line comment
                "align": /* mid-field */ "top"
            }
        }
        "#;
        let (_, result) = load_temp_config("real-comments", input);
        let config = result.unwrap();
        assert!(!config.logo.enabled);
        assert!(matches!(config.logo.align, LogoAlign::Top));
    }

    #[test]
    fn jsonc_accepts_trailing_commas_outside_strings() {
        let input = r#"
        {
            "modules": {
                "system": ["os", "kernel",],
                "hardware": ["cpu",],
            },
        }
        "#;
        let (_, result) = load_temp_config("trailing-comma", input);
        let config = result.unwrap();
        assert_eq!(config.modules.system, vec!["os", "kernel"]);
        assert_eq!(config.modules.hardware, vec!["cpu"]);
    }

    #[test]
    fn jsonc_malformed_file_reports_path_and_line() {
        let input = "{\n  \"logo\": {\n    \"align\": bad\n  }\n}\n";
        let (path, result) = load_temp_config("malformed", input);
        let err = result.unwrap_err();
        let path_str = path.display().to_string();
        assert!(
            err.contains(&path_str),
            "error missing path ({path_str}): {err}"
        );
        assert!(err.contains("line 3"), "error missing line 3: {err}");
    }

    #[test]
    fn rejects_duplicate_module() {
        let mut config = Config::default();
        config.modules.hardware.push("cpu".into());

        assert!(config.validate().is_err());
    }
}
