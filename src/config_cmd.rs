//! `--list-modules`, `--init-config`, `--validate-config`, and CLI options applied to the config.
use crate::{
    cli::{Options, Preset},
    config::{Config, HARDWARE_MODULES, SYSTEM_MODULES, default_config_path},
    themes::apply_theme,
};
use std::{collections::HashSet, fs, io::Write, path::PathBuf};

pub fn list_modules() {
    println!("SYSTEM:  {}", SYSTEM_MODULES.join(", "));
    println!("HARDWARE: {}", HARDWARE_MODULES.join(", "));
}

fn validate_names(names: &[String]) -> Result<(), String> {
    for name in names {
        if !SYSTEM_MODULES.contains(&name.as_str()) && !HARDWARE_MODULES.contains(&name.as_str()) {
            return Err(format!(
                "Unknown module: '{name}'. Run zfetch --list-modules."
            ));
        }
    }
    Ok(())
}

/// CLI settings apply to an in-memory config and never overwrite the user's JSONC.
/// Selection precedes `system::collect()`, so unselected modules are never detected.
pub fn configure(config: &mut Config, options: &Options) -> Result<(), String> {
    if let Some(preset) = options.preset {
        match preset {
            Preset::Minimal => {
                config.modules.system = ["os", "kernel"].iter().map(|x| (*x).into()).collect();
                config.modules.hardware = ["cpu", "memory"].iter().map(|x| (*x).into()).collect();
                config.logo.enabled = false;
            }
            Preset::Default => {
                config.modules = Config::default().modules;
            }
            Preset::Full => {
                config.modules = Config::default().modules;
                config.display.show_efi = true;
            }
        }
    }
    if let Some(names) = &options.only {
        validate_names(names)?;
        config.modules.system = names
            .iter()
            .filter(|n| SYSTEM_MODULES.contains(&n.as_str()))
            .cloned()
            .collect();
        config.modules.hardware = names
            .iter()
            .filter(|n| HARDWARE_MODULES.contains(&n.as_str()))
            .cloned()
            .collect();
    }
    if let Some(names) = &options.exclude {
        validate_names(names)?;
        let rejected: HashSet<&str> = names.iter().map(String::as_str).collect();
        config
            .modules
            .system
            .retain(|name| !rejected.contains(name.as_str()));
        config
            .modules
            .hardware
            .retain(|name| !rejected.contains(name.as_str()));
    }
    if let Some(theme) = &options.theme {
        apply_theme(config, theme)?;
    }
    config.validate()
}

const DEFAULT_JSONC: &str = r#"{
  // zfetch configuration; edit this file to customize your terminal.
  "logo": {"enabled": true, "align": "center"},
  "theme": {"color": true, "logo_color": "red", "heading_color": "cyan", "label_color": "white", "value_color": "gray"},
  "display": {"show_efi": false, "show_percentage": true},
  "modules": {
    "system": ["os", "kernel", "arch", "virt", "shell", "de", "session", "wm", "terminal", "packages"],
    "hardware": ["host", "bios", "display", "cpu", "gpu", "memory", "swap", "disk", "local_ip", "battery", "temp", "load", "uptime"]
  }
}
"#;

fn config_path() -> Result<PathBuf, String> {
    default_config_path().ok_or_else(|| "HOME and XDG_CONFIG_HOME are unset".into())
}

pub fn init_config() -> Result<(), String> {
    let path = config_path()?;
    let parent = path.parent().ok_or("Invalid config path")?;
    fs::create_dir_all(parent)
        .map_err(|e| format!("Could not create {}: {e}", parent.display()))?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| {
            format!(
                "Cannot create {} (existing files are never overwritten): {e}",
                path.display()
            )
        })?;
    file.write_all(DEFAULT_JSONC.as_bytes())
        .map_err(|e| format!("Cannot write config: {e}"))?;
    println!("Config created: {}", path.display());
    Ok(())
}

pub fn validate_config(path: Option<&std::path::Path>) -> Result<(), String> {
    let path = match path {
        Some(p) => p.to_path_buf(),
        None => config_path()?,
    };
    if !path.is_file() {
        return Err(format!("Config does not exist: {}", path.display()));
    }
    Config::load(Some(&path))?;
    println!("Configuration valid: {}", path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selective_modules_keep_order_and_lazy_collection() {
        let mut config = Config::default();
        let options = Options {
            only: Some(vec!["memory".into(), "os".into(), "cpu".into()]),
            ..Options::default()
        };
        configure(&mut config, &options).unwrap();
        assert_eq!(config.modules.system, vec!["os"]);
        assert_eq!(config.modules.hardware, vec!["memory", "cpu"]);
    }
    #[test]
    fn unknown_module_rejected() {
        let mut config = Config::default();
        let options = Options {
            exclude: Some(vec!["not_a_module".into()]),
            ..Options::default()
        };
        assert!(configure(&mut config, &options).is_err());
    }
    #[test]
    fn default_config_is_valid_jsonc() {
        let cfg = crate::config::parse_jsonc(DEFAULT_JSONC).unwrap();
        cfg.validate().unwrap();
    }
}
