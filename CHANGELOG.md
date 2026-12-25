# Changelog

All notable changes to `zfetch` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.8.1] - Unreleased

### Changed
- Updated dependencies: `json5` 1.3.8, `libc` 0.2.192, `memchr` 2.8.4. No changes to features or output.
- `rust-version` stays `1.95`; JSON output schema is unchanged.
- Updated `packaging/arch/PKGBUILD` to `pkgver=0.8.1`.
- Full notes: `docs/RELEASE-NOTES-v0.8.1.md`.

## [0.8.0] - 2026-12-11

### Added
- **CLI shorthands**:
  - `--json` as a shorthand alias for `--format json` (supported in both default runs and `--compare`).
  - `--skip <MODULES>` as a shorthand alias for `--exclude <MODULES>`.
- **New cross-distro native modules** (zero subprocesses):
  - `virt` (System): detects containers (`Docker`, `Podman`, `LXC`, `Kubernetes`, `containerd`, `systemd-nspawn`), `WSL`, virtual machines (`KVM/QEMU`, `VMware`, `VirtualBox`, `Hyper-V`, `Xen`, `Parallels`, `bhyve`, Cloud VMs), and `Bare Metal`. Included in `--snapshot` / `--compare` as `system.virt`.
  - `load` (Hardware): reads 1m / 5m / 15m load averages from `/proc/loadavg` with graceful `"Unknown"` fallback.
  - `temp` (Hardware): reads CPU/system temperature safely from `/sys/class/hwmon` (prioritizing `coretemp`, `k10temp`, `zenpower`, `cpu_thermal`, `thinkpad`, `dell_smm`, `soc_thermal`, `acpitz`) with `/sys/class/thermal/thermal_zone*` fallback; cleanly omitted in containers/VMs without readable thermal sensors.
- **Subprocess timeout protection**: added `system::util::run_command_timeout` with drained stdout/stderr pipes and hard wall-clock deadlines so slow or hung external fallback tools (`rpm`, `lspci`, `ip`, `gdctl`, `ptyxis`, desktop `--version`) never block execution.
- **Unit & integration test coverage**: added parser and behavior tests for `virt`, `load`, `temp`, `os`, `uptime`, `util::run_command_timeout`, `--json`, and `--skip` (121 unit tests + 5 CLI integration tests).

### Changed
- **Cross-distro Linux hardening**:
  - Replaced `.expect()` on parallel system-detection thread joins with panic-safe `unwrap_or_default()`.
  - Improved `/etc/os-release` parsing to skip `#` comments, handle single-quoted values (`'...'`), and fall back to `NAME` + `VERSION_ID` when `PRETTY_NAME` is absent.
  - Hardened identity detection: `username` falls back `USER` -> `LOGNAME` -> `"Unknown"`; `hostname` falls back `/proc/sys/kernel/hostname` -> `/etc/hostname` -> `HOSTNAME` -> `"Unknown"`.
  - Expanded DRM GPU driver recognition (`nvidia`, `virtio_gpu`, `vmwgfx`, `qxl`, `bochs-drm`, `simpledrm`) and virtual network interface filtering (`podman`, `cni`, `flannel`).
  - Marked `load` and `temp` as volatile so they are excluded from `--snapshot` comparisons.
- **Toolchain & Cargo manifest hygiene**:
  - Verified against Rust `1.100.1` (`edition = "2024"`, `rust-version = "1.95"`) on Ubuntu 26.04.1 LTS.
  - Removed redundant `package.homepage` field from `Cargo.toml` (fixing Cargo's `redundant_homepage` warning).
  - Added `[lints.rust]` and `[lints.clippy]` configuration to `Cargo.toml`.
  - Updated `packaging/arch/PKGBUILD` to `pkgver=0.8.0`.

## [0.7.0] - 2026-11-29

### Changed
- Eliminated subprocesses on a normal run on Debian/Ubuntu by reading `bash` version from dpkg and removing the unused `df` fallback.
- Split `advanced.rs` into `themes.rs`, `config_cmd.rs`, and `json.rs`, and split hardware telemetry into `telemetry/{cpu,gpu,battery,display}.rs`.
- Added `rust-version = "1.95"` and `cargo deny check` in CI (`deny.toml`).
- Full notes: `docs/RELEASE-NOTES-v0.7.0.md`.

## [0.6.0]

- Added `--snapshot` and `--compare` machine state tracking, APT `_apt` sandbox fix for `--update`, and Sigstore-signed release checksums.
- Full notes: `docs/RELEASE-NOTES-v0.6.0.md`.

## [0.5.0]

- Added `--doctor`, Privacy Mode 2.0, install-method detection in `--check-update`, APK/Portage/XBPS package counters, WM detection, and `--benchmark`.
- Full notes: `docs/RELEASE-NOTES-v0.5.0.md`.

## [0.4.0] and Earlier

- Cross-distro packaging (`.deb`, `.rpm`, Arch `.pkg.tar.zst`, GNU/musl portable tarballs for x86_64/aarch64), `--privacy`, `--export`, JSON schema v1, themes, layouts, presets, and automatic distro ASCII logos.
