use serde::Deserialize;
use std::{env, path::PathBuf};

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogoAlign {
    Top,
    #[default]
    Center,
    Bottom,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OutputFormat {
    #[default]
    Terminal,
    Json,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LayoutMode {
    Compact,
    #[default]
    Classic,
    Detailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Minimal,
    Default,
    Full,
}

#[derive(Default)]
pub struct Options {
    pub no_color: bool,
    pub no_logo: bool,
    pub logo: Option<PathBuf>,
    pub logo_align: Option<LogoAlign>,
    pub config: Option<PathBuf>,
    pub format: OutputFormat,
    pub only: Option<Vec<String>>,
    pub exclude: Option<Vec<String>>,
    pub preset: Option<Preset>,
    pub layout: LayoutMode,
    pub theme: Option<String>,
    pub hardware_details: bool,
    pub privacy: bool,
    pub export: Option<PathBuf>,
}

pub enum Action {
    Run(Options),
    Help,
    Version,
    CheckUpdate,
    Update,
    ListModules,
    ListThemes,
    InitConfig,
    ValidateConfig(Option<PathBuf>),
    Doctor {
        privacy: bool,
        config: Option<PathBuf>,
    },
    Benchmark(Option<PathBuf>),
    Snapshot {
        path: PathBuf,
        privacy: bool,
    },
    Compare {
        path: PathBuf,
        json: bool,
        no_color: bool,
        privacy: bool,
    },
}

/// Flags that run one standalone action instead of the normal report.
const ACTION_FLAGS: [&str; 8] = [
    "check-update",
    "update",
    "list-modules",
    "list-themes",
    "init-config",
    "validate-config",
    "doctor",
    "benchmark",
];

fn action_name(name: &str) -> Option<&'static str> {
    ACTION_FLAGS.iter().copied().find(|flag| *flag == name)
}

/// File arguments must be present and must not look like another flag.
fn file_value(value: Option<String>, flag: &str) -> Result<PathBuf, String> {
    match value {
        Some(value) if !value.is_empty() && !value.starts_with("--") => Ok(PathBuf::from(value)),
        _ => Err(format!("{flag} requires a non-empty file path")),
    }
}

fn csv_modules(raw: &str, option: &str) -> Result<Vec<String>, String> {
    let values: Vec<String> = raw.split(',').map(|v| v.trim().to_lowercase()).collect();
    if values.is_empty() || values.iter().any(String::is_empty) {
        return Err(format!(
            "{option} needs a comma-separated list of module names"
        ));
    }
    let mut seen = std::collections::HashSet::new();
    for value in &values {
        if !seen.insert(value) {
            return Err(format!("Duplicate module '{value}' in {option}"));
        }
    }
    Ok(values)
}

fn parse_args<I: Iterator<Item = String>>(mut args: I) -> Result<Action, String> {
    let mut options = Options::default();
    let mut special: Option<&'static str> = None;
    let mut special_count = 0usize;
    let mut ordinary_options = false;
    // --format and --no-color are display options, but --compare accepts them.
    let mut output_options = false;
    let mut action_file: Option<PathBuf> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Action::Help),
            "-V" | "--version" => return Ok(Action::Version),
            flag if let Some(name) = flag.strip_prefix("--").and_then(action_name) => {
                special = Some(name);
                special_count += 1;
            }
            "--snapshot" | "--compare" => {
                action_file = Some(file_value(args.next(), &arg)?);
                special = Some(if arg == "--snapshot" {
                    "snapshot"
                } else {
                    "compare"
                });
                special_count += 1;
            }
            "--no-color" => {
                options.no_color = true;
                output_options = true;
            }
            "--no-logo" => {
                options.no_logo = true;
                ordinary_options = true;
            }
            "--hardware-details" => {
                options.hardware_details = true;
                ordinary_options = true;
            }
            "--privacy" => options.privacy = true,
            "--export" => {
                let value = args.next().ok_or("--export requires a file path")?;
                if value.is_empty() || value.starts_with("--") {
                    return Err("--export requires a non-empty file path".into());
                }
                options.export = Some(PathBuf::from(value));
                ordinary_options = true;
            }
            "--logo" => {
                let value = args.next().ok_or("--logo requires a file path")?;
                let path = PathBuf::from(value);
                if !path.is_file() {
                    return Err(format!("Logo file not found: {}", path.display()));
                }
                options.logo = Some(path);
                ordinary_options = true;
            }
            "--logo-align" => {
                let value = args
                    .next()
                    .ok_or("--logo-align requires top, center or bottom")?;
                options.logo_align = Some(match value.as_str() {
                    "top" => LogoAlign::Top,
                    "center" => LogoAlign::Center,
                    "bottom" => LogoAlign::Bottom,
                    _ => return Err(format!("Invalid logo alignment: {value}")),
                });
                ordinary_options = true;
            }
            "--config" => {
                options.config = Some(PathBuf::from(
                    args.next().ok_or("--config requires a file path")?,
                ));
            }
            "--json" => {
                options.format = OutputFormat::Json;
                output_options = true;
            }
            "--format" => {
                let value = args.next().ok_or("--format requires terminal or json")?;
                options.format = match value.as_str() {
                    "terminal" => OutputFormat::Terminal,
                    "json" => OutputFormat::Json,
                    _ => return Err(format!("Unsupported format: {value}")),
                };
                output_options = true;
            }
            "--only" => {
                options.only = Some(csv_modules(
                    &args.next().ok_or("--only requires a list")?,
                    "--only",
                )?);
                ordinary_options = true;
            }
            "--exclude" | "--skip" => {
                options.exclude = Some(csv_modules(
                    &args
                        .next()
                        .ok_or_else(|| format!("{arg} requires a list"))?,
                    &arg,
                )?);
                ordinary_options = true;
            }
            "--layout" => {
                let value = args
                    .next()
                    .ok_or("--layout requires compact, classic or detailed")?;
                options.layout = match value.as_str() {
                    "compact" => LayoutMode::Compact,
                    "classic" => LayoutMode::Classic,
                    "detailed" => LayoutMode::Detailed,
                    _ => return Err(format!("Unknown layout: {value}")),
                };
                ordinary_options = true;
            }
            "--preset" => {
                let value = args
                    .next()
                    .ok_or("--preset requires minimal, default or full")?;
                options.preset = Some(match value.as_str() {
                    "minimal" => Preset::Minimal,
                    "default" => Preset::Default,
                    "full" => Preset::Full,
                    _ => return Err(format!("Unknown preset: {value}")),
                });
                ordinary_options = true;
            }
            "--theme" => {
                options.theme = Some(args.next().ok_or("--theme requires a theme name")?);
                ordinary_options = true;
            }
            _ => return Err(format!("Unknown argument: {arg}")),
        }
    }

    if options.format == OutputFormat::Json && options.layout != LayoutMode::Classic {
        return Err(
            "--layout compact/detailed is terminal-only; use --hardware-details with JSON".into(),
        );
    }
    if options.no_logo && options.logo.is_some() {
        return Err("--logo and --no-logo cannot be used together".into());
    }
    if options.only.is_some() && options.exclude.is_some() {
        return Err("--only and --exclude cannot be used together".into());
    }
    if special_count > 1 {
        return Err("Only one action flag can be used at a time".into());
    }
    if let Some(name) = special {
        // --config is allowed for config-reading actions; --privacy for --doctor and
        // snapshots; --format/--no-color only for --compare.
        let config_ok = matches!(name, "validate-config" | "doctor" | "benchmark");
        let privacy_ok = matches!(name, "doctor" | "snapshot" | "compare");
        if ordinary_options
            || (output_options && name != "compare")
            || (options.config.is_some() && !config_ok)
            || (options.privacy && !privacy_ok)
        {
            return Err(format!("--{name} cannot be combined with display options"));
        }
        return Ok(match name {
            "check-update" => Action::CheckUpdate,
            "update" => Action::Update,
            "list-modules" => Action::ListModules,
            "list-themes" => Action::ListThemes,
            "init-config" => Action::InitConfig,
            "validate-config" => Action::ValidateConfig(options.config),
            "doctor" => Action::Doctor {
                privacy: options.privacy,
                config: options.config,
            },
            "benchmark" => Action::Benchmark(options.config),
            "snapshot" => Action::Snapshot {
                path: action_file.unwrap_or_default(),
                privacy: options.privacy,
            },
            "compare" => Action::Compare {
                path: action_file.unwrap_or_default(),
                json: options.format == OutputFormat::Json,
                no_color: options.no_color,
                privacy: options.privacy,
            },
            _ => unreachable!(),
        });
    }
    Ok(Action::Run(options))
}

pub fn parse() -> Result<Action, String> {
    parse_args(env::args().skip(1))
}

pub const HELP: &str = concat!(
    "zfetch v",
    env!("CARGO_PKG_VERSION"),
    "
A fast Linux system information tool written in Rust.

Usage: zfetch [OPTIONS]

Options:
  -h, --help              Show help
  -V, --version           Show version
      --no-color          Disable ANSI colors
      --logo <FILE>       Use custom ASCII logo
      --no-logo           Hide ASCII logo
      --logo-align <POS>  top, center or bottom
      --config <FILE>     Use custom JSONC config
      --format <FMT>      terminal (default) or json
      --json              Shorthand for --format json
      --only <MODULES>    Detect only listed modules
      --exclude <MODULES> Skip listed modules (alias: --skip)
      --list-modules      Show supported module names
      --preset <NAME>     minimal, default or full (module selection)
      --layout <NAME>     compact, classic (default), detailed
      --theme <NAME>      Select a built-in ANSI theme
      --list-themes       Show available themes
      --hardware-details  Append CPU core/thread details
      --privacy           Hide identity, IP/MAC addresses, serials and personal mount paths
      --export <FILE>     Create a new report (.txt or use --format json)
      --snapshot <FILE>   Save a new machine snapshot (JSON, 0600, no overwrite)
      --compare <FILE>    Show what changed since a snapshot (--format json too)
      --init-config       Create an example config without overwrite
      --validate-config   Validate JSONC configuration
      --doctor            Read-only diagnostics (combine with --privacy to redact)
      --benchmark         Show per-module detection time
      --check-update      Check latest stable GitHub Release
      --update            Install a verified .deb update after confirmation;
                          other install methods get safe manual steps"
);

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(input: &[&str]) -> Result<Action, String> {
        parse_args(input.iter().map(std::string::ToString::to_string))
    }
    #[test]
    fn sprint04_privacy_and_export_parsing() {
        match parse(&["--privacy", "--export", "report.txt"]).unwrap() {
            Action::Run(options) => {
                assert!(options.privacy);
                assert_eq!(
                    options.export.as_deref(),
                    Some(std::path::Path::new("report.txt"))
                );
            }
            _ => panic!("expected Run"),
        }
        assert!(parse(&["--export"]).is_err());
        assert!(parse(&["--export", "--privacy"]).is_err());
        assert!(parse(&["--update", "--privacy"]).is_err());
        assert!(parse(&["--export", "report.json", "--format", "json"]).is_ok());
        assert!(parse(&["--privacy", "--only", "os,cpu"]).is_ok());
    }

    #[test]
    fn sprint03_layout_parsing() {
        for (name, expected) in [
            ("compact", LayoutMode::Compact),
            ("classic", LayoutMode::Classic),
            ("detailed", LayoutMode::Detailed),
        ] {
            match parse(&["--layout", name]).unwrap() {
                Action::Run(options) => assert_eq!(options.layout, expected),
                _ => panic!("expected Run"),
            }
        }
        assert!(parse(&["--layout", "unknown"]).is_err());
        assert!(parse(&["--layout"]).is_err());
    }

    #[test]
    fn sprint03_json_layout_rejects_display_modes() {
        assert!(parse(&["--format", "json", "--layout", "compact"]).is_err());
        assert!(parse(&["--format", "json", "--layout", "detailed"]).is_err());
        assert!(parse(&["--format", "json", "--layout", "classic"]).is_ok());
        assert!(parse(&["--format", "json", "--hardware-details"]).is_ok());
    }

    #[test]
    fn rejects_empty_modules() {
        assert!(parse(&["--only", "os,,cpu"]).is_err());
    }
    #[test]
    fn rejects_conflicting_filters() {
        assert!(parse(&["--only", "os", "--exclude", "gpu"]).is_err());
    }
    #[test]
    fn parses_json_and_only() {
        match parse(&["--format", "json", "--only", "os,cpu"]).unwrap() {
            Action::Run(o) => {
                assert_eq!(o.format, OutputFormat::Json);
                assert_eq!(o.only.unwrap(), vec!["os", "cpu"]);
            }
            _ => panic!("expected Run"),
        }
    }
    #[test]
    fn rejects_multiple_action_flags() {
        assert!(parse(&["--check-update", "--list-modules"]).is_err());
    }
    #[test]
    fn doctor_and_benchmark_actions() {
        assert!(matches!(
            parse(&["--doctor", "--privacy"]),
            Ok(Action::Doctor { privacy: true, .. })
        ));
        assert!(matches!(
            parse(&["--benchmark"]),
            Ok(Action::Benchmark(None))
        ));
        assert!(parse(&["--doctor", "--no-logo"]).is_err());
        assert!(parse(&["--benchmark", "--privacy"]).is_err());
        assert!(parse(&["--doctor", "--benchmark"]).is_err());
    }

    #[test]
    fn snapshot_and_compare_parsing() {
        assert!(matches!(
            parse(&["--snapshot", "s.json", "--privacy"]),
            Ok(Action::Snapshot { privacy: true, .. })
        ));
        assert!(matches!(
            parse(&[
                "--compare",
                "s.json",
                "--format",
                "json",
                "--no-color",
                "--privacy"
            ]),
            Ok(Action::Compare {
                json: true,
                no_color: true,
                privacy: true,
                ..
            })
        ));
        for rejected in [
            &["--snapshot"][..],
            &["--snapshot", ""],
            &["--snapshot", "--privacy"],
            &["--snapshot", "s.json", "--format", "json"],
            &["--snapshot", "s.json", "--no-color"],
            &["--snapshot", "s.json", "--config", "c.jsonc"],
            &["--snapshot", "s.json", "--only", "os"],
            &["--compare", "s.json", "--export", "out.txt"],
            &["--compare", "s.json", "--only", "os"],
            &["--compare", "s.json", "--config", "c.jsonc"],
            &["--snapshot", "a.json", "--compare", "b.json"],
            &["--compare", "s.json", "--doctor"],
            &["--doctor", "--format", "json"],
            &["--doctor", "--no-color"],
        ] {
            assert!(parse(rejected).is_err(), "{rejected:?}");
        }
    }

    #[test]
    fn help_columns_are_aligned() {
        for line in HELP.lines().filter(|l| l.starts_with("  ")) {
            assert_eq!(line.chars().nth(25), Some(' '), "{line}");
            assert_ne!(line.chars().nth(26), Some(' '), "{line}");
        }
    }

    #[test]
    fn validates_config_action_accepts_path() {
        assert!(matches!(
            parse(&["--validate-config", "--config", "/tmp/example"]),
            Ok(Action::ValidateConfig(Some(_)))
        ));
    }

    #[test]
    fn json_and_skip_aliases_work() {
        match parse(&["--json", "--skip", "disk,battery"]).unwrap() {
            Action::Run(options) => {
                assert_eq!(options.format, OutputFormat::Json);
                assert_eq!(options.exclude.unwrap(), vec!["disk", "battery"]);
            }
            _ => panic!("expected Run"),
        }
        assert!(matches!(
            parse(&["--compare", "snap.json", "--json"]),
            Ok(Action::Compare { json: true, .. })
        ));
        assert!(parse(&["--only", "os", "--skip", "disk"]).is_err());
    }
}
