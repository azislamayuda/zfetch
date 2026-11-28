//! Built-in ANSI themes for `--theme` and `--list-themes`.
use crate::config::{Config, NamedColor};
use std::{env, io::IsTerminal};

pub const THEMES: &[&str] = &[
    "default",
    "monochrome",
    "nord",
    "gruvbox",
    "rust",
    "high-contrast",
];

pub fn list_themes() {
    let use_color = std::io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none();
    println!("Available ANSI themes (logo / heading / label / value):");
    for name in THEMES {
        let mut config = Config::default();
        // Every listed name is a supported theme by construction.
        if apply_theme(&mut config, name).is_err() {
            continue;
        }
        let colors = [
            config.theme.logo_color,
            config.theme.heading_color,
            config.theme.label_color,
            config.theme.value_color,
        ];
        print!("  {name:<14} ");
        for color in colors {
            if use_color {
                print!("\x1b[{}m██\x1b[0m ", color.ansi());
            } else {
                print!("[{}] ", color.ansi());
            }
        }
        println!();
    }
    println!("Try: zfetch --theme nord --layout classic");
    println!("Themes use the existing eight ANSI named colors, not truecolor palettes.");
}

pub fn apply_theme(config: &mut Config, name: &str) -> Result<(), String> {
    use NamedColor::{Blue, Cyan, Gray, Green, Red, White, Yellow};
    let (logo, heading, label, value) = match name {
        "default" => (Red, Cyan, White, Gray),
        "monochrome" => (White, White, White, Gray),
        "nord" => (Cyan, Blue, White, Gray),
        "gruvbox" => (Yellow, Green, White, Gray),
        "rust" => (Red, Yellow, White, Gray),
        "high-contrast" => (Yellow, Cyan, White, White),
        _ => {
            return Err(format!(
                "Unknown theme: '{name}'. Run zfetch --list-themes."
            ));
        }
    };
    config.theme.logo_color = logo;
    config.theme.heading_color = heading;
    config.theme.label_color = label;
    config.theme.value_color = value;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn themes_reject_unknown() {
        let mut cfg = Config::default();
        assert!(apply_theme(&mut cfg, "no-such-theme").is_err());
    }
}
