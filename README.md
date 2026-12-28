# zfetch

**Fast. Lightweight. Rust-powered. Built for Linux.**

zfetch is an open-source system information CLI written in Rust. It shows your Linux distribution, kernel, desktop environment, hardware, memory, disks, network, battery, and installed package counts in a fast, customizable terminal view. It can also produce machine-readable JSON and export system reports.

Designed as a lightweight alternative to Neofetch and Fastfetch, zfetch uses native Linux interfaces, selective detection, and an embedded database of distribution ASCII logos.

[Releases](https://github.com/azislamayuda/zfetch/releases) · [Issues](https://github.com/azislamayuda/zfetch/issues) · [Documentation](docs/) · [License](LICENSE)

| Project | Details |
| --- | --- |
| Latest release | **v0.9.0** (2026-12-28) |
| Platform | **Linux** — native packages and portable builds |
| CPU architectures | **x86_64 / amd64** and **aarch64 / arm64**, depending on format |
| Language | **Rust (edition 2024)** |
| License | **MIT** |
| Author | [Azis Lamayuda](https://github.com/azislamayuda) |

## What's new in v0.9.0

- **Smaller binary & fewer dependencies:** replaced `json5` (and `ucd-trie`) with a built-in zero-dependency JSONC stripper feeding `serde_json`, leaving only three direct crates (`serde`, `serde_json`, `libc`). Compact binary size dropped from `851,320` bytes (v0.8.1) to `834,440` bytes (`-16,880` B / `-1.98%`).
- **Lower RAM & fewer reads:** streamed Alpine (`apk`) and Void (`xbps`) package counting with `BufReader`, shared a single `/proc/cpuinfo` read between `virt` and `cpu`, and cached the `ZFETCH_PROFILE` env lookup.
- **Bug fixes:** `temp` hwmon fallback across `temp1_input`..`temp4_input`, `LOGNAME`/`/etc/hostname` redaction fallbacks in `--doctor --privacy`, strict `--config` path validation, and timing buffer reset in `--benchmark`.
- **Toolchain & CI:** verified on Rust `1.101.0` (`edition = "2024"`, `rust-version = "1.95"`), updated `Cargo.lock`, and upgraded all GitHub Actions workflows to `actions/checkout@v7` and `actions/upload-artifact@v7`.

Full history: [CHANGELOG.md](CHANGELOG.md) · [docs/RELEASE-NOTES-v0.9.0.md](docs/RELEASE-NOTES-v0.9.0.md).

### Earlier releases

- **v0.8.1:** Maintenance dependency update (`json5`, `libc`, `memchr`). See [docs/RELEASE-NOTES-v0.8.1.md](docs/RELEASE-NOTES-v0.8.1.md).
- **v0.8.0:** `--json` and `--skip` shorthands, native `virt`/`load`/`temp` modules, bounded subprocess timeouts, and cross-distro hardening. See [docs/RELEASE-NOTES-v0.8.0.md](docs/RELEASE-NOTES-v0.8.0.md).

- **v0.7.0:** No subprocess on a normal run (dpkg shell version, removed `df` fallback), modular split, `rust-version = "1.95"`, and `cargo deny` in CI. See [docs/RELEASE-NOTES-v0.7.0.md](docs/RELEASE-NOTES-v0.7.0.md).

- **v0.6.0:** `--snapshot` and `--compare`, the APT `_apt` sandbox notice fix for `--update`, and signed release files. See [docs/RELEASE-NOTES-v0.6.0.md](docs/RELEASE-NOTES-v0.6.0.md).
- **v0.5.0:** `--doctor`, Privacy Mode 2.0, `--check-update` install-method detection, APK/Portage/XBPS package counts, window manager detection, `--benchmark`, and no D-Bus dependency. See [docs/RELEASE-NOTES-v0.5.0.md](docs/RELEASE-NOTES-v0.5.0.md).
- **v0.4.0:** `.deb`, `.rpm`, Arch, and portable GNU/musl packages for x86_64 and aarch64, `--privacy`, and `--export`.

All releases: [GitHub Releases](https://github.com/azislamayuda/zfetch/releases).

## Features

| Area | Capabilities |
| --- | --- |
| System | Distribution, kernel, architecture, virtualization/container (`virt`), shell, DE, session, WM, terminal, packages |
| Hardware | Host, BIOS, display, CPU, GPU, RAM, swap, disks, battery, temperature (`temp`), load average (`load`), uptime |
| Network | Local IPv4 address and interface |
| Package counts | DPKG, RPM, Pacman, APK, Portage, XBPS, Flatpak, Snap, and AppImage where detectable |
| Terminal | Automatic distro ASCII logo, custom logo, ANSI colors, six themes, three layouts |
| Customization | JSONC configuration, module filtering, module presets, hardware details |
| Automation | Machine-readable JSON, private text/JSON report export |
| Maintenance | On-demand GitHub release checking; interactive `.deb` updates; `--doctor` diagnostics; `--benchmark` timings |

Hardware and desktop fields are detected on a best-effort basis. Some values require support from the kernel, drivers, desktop services, or package database.

## Linux support and downloads

**zfetch is designed for a broad range of Linux distributions, not just Debian.** Choose the native package when one is provided for your distribution, or use a portable build with a compatible Linux kernel and CPU architecture.

| Linux environment | Release format | Architectures | Notes |
| --- | --- | --- | --- |
| Debian, Ubuntu, Linux Mint, Pop!_OS, and derivatives | `.deb` | amd64, arm64 | Built and install-tested on Ubuntu 22.04 in CI; GLIBC 2.35 target |
| Rocky Linux 9, AlmaLinux 9, Fedora, and compatible RPM systems | `.rpm` | x86_64, aarch64 | Built and install-tested on Rocky Linux 9 in CI; GLIBC 2.34 target |
| Arch Linux, Manjaro, EndeavourOS, and derivatives | `.pkg.tar.zst` | x86_64 | Built and inspected with `pacman` in an Arch container; not install-tested in CI |
| Other compatible GNU/Linux distributions | GNU `.tar.gz` | x86_64, aarch64 | Requires compatible GLIBC (target 2.34) and shared libraries |
| Other Linux distributions, including musl-based systems | Static musl `.tar.gz` | x86_64, aarch64 | No host GLIBC requirement; depends on compatible kernel/architecture |

**Important:** A portable binary is not a guarantee of compatibility with every distribution, kernel, hardware platform, or security policy. The CI matrix validates builds and selected smoke tests; not every Linux distribution has been tested individually. Users of openSUSE, Gentoo, Void, Alpine, NixOS, and other distributions can try the appropriate portable build or compile from source.

### Release assets — v0.9.0

Download from [GitHub Releases](https://github.com/azislamayuda/zfetch/releases).

| Asset | Target |
| --- | --- |
| `zfetch_0.9.0-1_amd64.deb` | Debian/Ubuntu x86_64 |
| `zfetch_0.9.0-1_arm64.deb` | Debian/Ubuntu ARM64 |
| `zfetch-0.9.0-1.el9.x86_64.rpm` | RPM-based Linux x86_64 |
| `zfetch-0.9.0-1.el9.aarch64.rpm` | RPM-based Linux ARM64 |
| `zfetch-0.9.0-1-x86_64.pkg.tar.zst` | Arch Linux x86_64 |
| `zfetch-0.9.0-linux-x86_64-gnu.tar.gz` | GNU/Linux portable x86_64 |
| `zfetch-0.9.0-linux-aarch64-gnu.tar.gz` | GNU/Linux portable ARM64 |
| `zfetch-0.9.0-linux-x86_64-musl.tar.gz` | Static portable x86_64 |
| `zfetch-0.9.0-linux-aarch64-musl.tar.gz` | Static portable ARM64 |

The release also includes `SHA256SUMS` and its Sigstore signature, `SHA256SUMS.sigstore.json`. Run this in the folder that holds `SHA256SUMS` and the files you downloaded:

```bash
sha256sum -c --ignore-missing SHA256SUMS
```

Check that each file you downloaded reports `OK`. To check that `SHA256SUMS` itself came from the release workflow, use `cosign` (not tested locally):

```bash
cosign verify-blob SHA256SUMS --bundle SHA256SUMS.sigstore.json \
  --certificate-identity https://github.com/azislamayuda/zfetch/.github/workflows/release.yml@refs/heads/main \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com
```

This identity is the one in the v0.7.0 signing certificate. Each package also has GitHub build provenance, which `gh attestation verify <FILE> --repo azislamayuda/zfetch` checks (not tested locally; it needs a `gh` that has the `attestation` command).

## Installation

### Debian, Ubuntu, and derivatives

```bash
sudo apt install ./zfetch_0.9.0-1_amd64.deb
zfetch --version
```

For an ARM64 system, use `zfetch_0.9.0-1_arm64.deb` instead. APT checks the available runtime dependencies before installation.

### Fedora, Rocky Linux, and RPM-based systems

```bash
sudo dnf install ./zfetch-0.9.0-1.el9.x86_64.rpm
zfetch --version
```

Use the `aarch64` RPM on ARM64 and your distribution's supported RPM package manager. These RPMs are built against Rocky Linux 9, so compatibility with other RPM distributions should be checked rather than assumed.

### Arch Linux and derivatives

```bash
sudo pacman -U ./zfetch-0.9.0-1-x86_64.pkg.tar.zst
zfetch --version
```

A native Arch package is currently provided for x86_64 only.

### Portable static musl (recommended for other distributions)

The portable build can be executed without installing a system package:

```bash
tar -xzf zfetch-0.9.0-linux-x86_64-musl.tar.gz
./zfetch-0.9.0-linux-x86_64-musl/zfetch --version
./zfetch-0.9.0-linux-x86_64-musl/zfetch
```

Choose `aarch64-musl` for ARM64. The GNU portable archives work the same way but need a compatible GLIBC and shared libraries; they extract to `zfetch-0.9.0-linux-<arch>/` (no `-gnu` suffix). Portable archives include `zfetch`, `README.md`, and `LICENSE`.

### Build from source

Building from source needs **Rust 1.95 or newer** (`rust-version` in `Cargo.toml`) and Git. The release packages above are prebuilt and need no Rust.

```bash
git clone https://github.com/azislamayuda/zfetch.git
cd zfetch
cargo build --locked --profile compact
./target/compact/zfetch --version
./target/compact/zfetch
```

For a conventional release build, use `cargo build --release` and run `./target/release/zfetch`.

## Usage

```bash
zfetch                                       # Default terminal view
zfetch --no-logo --no-color                  # Plain output
zfetch --layout compact --preset minimal     # Minimal layout
zfetch --layout classic                      # Classic layout
zfetch --layout detailed --hardware-details  # Extended hardware details
zfetch --only os,kernel,virt,cpu,memory      # Select modules
zfetch --skip disk,battery                   # Skip modules (alias for --exclude)
zfetch --theme nord                          # Choose an ANSI theme
zfetch --list-themes                         # List available themes
zfetch --list-modules                        # List modules
zfetch --json                                # Machine-readable JSON (alias for --format json)
zfetch --privacy                             # Redact selected personal information
zfetch --privacy --export report.txt         # Private text report
zfetch --privacy --format json --export report.json
zfetch --check-update                        # Check GitHub for a newer release
zfetch --update                              # Verified .deb update, or manual steps for other installs
zfetch --doctor                              # Read-only diagnostics
zfetch --doctor --privacy                    # Diagnostics safe to paste into an issue
zfetch --benchmark                           # Per-module detection time
zfetch --snapshot before.json                # Save a machine snapshot (no overwrite)
zfetch --compare before.json                 # Show what changed since the snapshot
zfetch --compare before.json --format json   # Same, as JSON
```

### Common CLI options

| Option | Description |
| --- | --- |
| `-h`, `--help` | Display help |
| `-V`, `--version` | Display version |
| `--format terminal\|json` / `--json` | Choose terminal or JSON output (`--json` is shorthand) |
| `--only <MODULES>` / `--exclude` (`--skip`) | Select or skip comma-separated modules |
| `--list-modules` | List supported module names |
| `--layout compact\|classic\|detailed` | Select terminal layout |
| `--preset minimal\|default\|full` | Select module preset |
| `--theme <NAME>` / `--list-themes` | Apply/list ANSI themes |
| `--hardware-details` | Append CPU core/thread details |
| `--logo <FILE>` / `--no-logo` | Custom ASCII logo or no logo |
| `--logo-align top\|center\|bottom` | ASCII artwork alignment |
| `--no-color` | Disable terminal colors |
| `--config <FILE>` | Read a custom JSONC config |
| `--init-config` / `--validate-config` | Create/validate configuration |
| `--privacy` | Redact identity, IP/MAC addresses, serials, and personal mount paths |
| `--export <FILE>` | Export to a new private file (no overwrite) |
| `--check-update` / `--update` | On-demand release check / verified `.deb` update (manual steps elsewhere) |
| `--doctor` | Read-only diagnostics; combine with `--privacy` and `--config` |
| `--benchmark` | Per-module detection time table |
| `--snapshot <FILE>` | Save a new machine snapshot (JSON, `0600`, no overwrite); accepts `--privacy` |
| `--compare <FILE>` | Compare with a snapshot; accepts `--format json`, `--no-color`, `--privacy` |

Use `zfetch --help` for authoritative syntax. Some combinations are intentionally invalid, including `--only` with `--exclude`, `--logo` with `--no-logo`, and JSON output with presentation-only compact or detailed layouts.

## JSON output and report export

```bash
zfetch --format json --only os,kernel,cpu,memory | python3 -m json.tool
zfetch --format json --hardware-details
zfetch --privacy --format json --export my-system-report.json
```

Example JSON excerpt:

```json
{
  "schema_version": 1,
  "zfetch_version": "0.9.0",
  "identity": {
    "username": "hidden",
    "hostname": "hidden"
  },
  "system": {
    "os": "Linux distribution",
    "kernel": "Linux kernel version"
  }
}
```

The example is illustrative. JSON schema version 1 includes more fields, and optional hardware telemetry depends on hardware availability. For private reports, prefer `--privacy --export` rather than redirecting standard output: the built-in exporter creates a new file with `0600` permissions and refuses to overwrite an existing file or symlink.

## Privacy

- A normal `zfetch` run makes no network connection. Only `--check-update` and `--update` contact GitHub, and only when you run them.
- `--privacy` hides the username and hostname, IP and MAC addresses, DMI serial numbers, and personal mount paths in terminal output, JSON, `--export`, `--snapshot`, `--compare`, and `--doctor`.
- **Privacy Mode is not a guarantee of anonymity.** Disk sizes, package counts, and the hardware list together can still identify a machine. Review any report before you share it.

## Automatic distro logos and customization

zfetch reads `/etc/os-release` and selects an embedded ASCII logo using the distribution ID, distribution-family fallback, or a generic Linux fallback. The logo database is compiled into the Rust binary, so normal startup does not depend on external logo files.

Selection priority: explicit `--logo` option, custom logo from JSONC, automatically detected distribution logo, then the generic fallback. `--no-logo` disables artwork entirely.

Your existing custom ASCII artwork can be kept under `~/.config/zfetch/`:

```bash
mkdir -p ~/.config/zfetch
cp /path/to/my-logo.txt ~/.config/zfetch/my-logo.txt
zfetch --logo ~/.config/zfetch/my-logo.txt
```

zfetch reads `$XDG_CONFIG_HOME/zfetch/config.jsonc`, or `~/.config/zfetch/config.jsonc` when `XDG_CONFIG_HOME` is unset. Generate or validate the configuration:

```bash
zfetch --init-config
zfetch --validate-config
```

Example JSONC settings:

```jsonc
{
  "logo": {
    "enabled": true,
    "align": "center"
  },
  "theme": {
    "color": true,
    "logo_color": "red",
    "heading_color": "cyan",
    "label_color": "white",
    "value_color": "gray"
  },
  "display": {
    "show_efi": false,
    "show_percentage": true
  }
}
```

Without `logo.source`, distro auto-detection remains active. To use your own logo by default, add `"source": "~/.config/zfetch/my-logo.txt"` inside the `logo` object. Config modules also support choosing and ordering detected fields.

Six built-in ANSI themes: `default`, `monochrome`, `nord`, `gruvbox`, `rust`, and `high-contrast`. Layouts: `compact`, `classic`, and `detailed`.

## Updates

```bash
zfetch --check-update
zfetch --update
```

Release checks contact the official GitHub Releases API **only on request**. Normal `zfetch` runs do not perform update-network requests. `--check-update` shows the detected installation method (`.deb`, Arch package, RPM, or portable/source), read from package-manager files without running any command. The interactive `--update` installer handles only **Debian `.deb` installations**, with explicit confirmation plus SHA-256, package name, version, and architecture verification. For Arch, RPM, and portable installs it prints the safe manual command (`pacman -U`, `dnf install`, or checksum-verified download) and changes nothing. zfetch never overwrites files owned by a package manager.

## Build, tests, and performance

Run development checks from the repository root:

```bash
cargo fmt --all -- --check
cargo check --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --profile compact
./target/compact/zfetch --version
```

CI also runs `cargo deny check` and the offline smoke script `scripts/smoke-v0.3.0.py`. Performance depends on system load, enabled modules, kernel interfaces, and configuration. The v0.7.0 vs v0.6.0 measurements and their method are in [docs/RELEASE-NOTES-v0.7.0.md](docs/RELEASE-NOTES-v0.7.0.md#performance).

## Compatibility notes

- **Debian `.deb`:** built against Ubuntu 22.04 with GLIBC 2.35 target. The package additionally declares runtime dependencies through Debian packaging metadata.
- **RPM and GNU portable:** built against Rocky Linux 9 with GLIBC 2.34 target. GNU portable builds dynamically link to system libraries.
- **Static musl:** no dynamic interpreter or required shared libraries in CI checks; a compatible CPU architecture and Linux kernel are still required.
- **Arch package:** built for x86_64 using Arch Linux packaging tools. Package availability does not automatically imply support for every Arch derivative or older system snapshot.
- **Runtime detection:** filesystem, `/proc`, `/sys`, drivers, and package databases differ by distro; unavailable fields may be omitted. Displays come from DRM/EDID (preferred mode); `gdctl` is used only when no EDID is readable.
- **Nix:** package counting is not supported. Profile generations do not map reliably to installed package counts.
- **No AppImage release:** zfetch is a CLI tool. It can count existing AppImage files on supported layouts, but AppImage is not a distribution format provided by this release.

## Troubleshooting and removal

Check the installed executable and configuration:

```bash
command -v zfetch
zfetch --version
zfetch --validate-config
```

If a package does not install, inspect architecture and runtime dependencies rather than forcing installation. If hardware information is missing, verify kernel and driver interfaces. If the update manager cannot find a compatible package, download the matching release asset manually.

Remove installations using the package manager that installed them:

```bash
sudo apt remove zfetch     # Debian and Ubuntu
sudo dnf remove zfetch     # RPM distributions using DNF
sudo pacman -R zfetch      # Arch Linux
```

For a portable installation, remove only the directory or binary you extracted. User-maintained configuration under `~/.config/zfetch/` is preserved unless you delete it yourself.

## Contributing

Bug reports, Linux distribution compatibility results, hardware detection improvements, documentation updates, and pull requests are welcome. Please run Rustfmt, Clippy, and the unit tests before submitting changes.

[Open an issue](https://github.com/azislamayuda/zfetch/issues) · [Pull requests](https://github.com/azislamayuda/zfetch/pulls)

## License and acknowledgments

zfetch is distributed under the [MIT License](LICENSE). Some embedded distribution ASCII logos are adapted from Fastfetch artwork; notices and attribution are included in [Third-Party Logo Notices](docs/THIRD_PARTY_LOGOS.md) and the [Fastfetch MIT License](docs/licenses/fastfetch-MIT.txt). Distribution identities remain associated with their respective projects.

**Created by [Azis Lamayuda](https://github.com/azislamayuda)** · [GitHub repository](https://github.com/azislamayuda/zfetch)
