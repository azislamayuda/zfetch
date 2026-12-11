# zfetch v0.8.0: Release Notes

zfetch v0.8.0 adds CLI shorthands (`--json`, `--skip`), three zero-subprocess native Linux modules (`virt`, `load`, `temp`), and cross-distro resilience improvements verified on Ubuntu 26.04.1 LTS (Rust 1.100.1). Normal runs stay offline and keep the same four direct dependencies (`serde`, `serde_json`, `json5`, `libc`).

## Highlights

- **CLI ergonomics:**
  - `--json` shorthand alias for `--format json` (works for both normal runs and `--compare`).
  - `--skip <MODULES>` shorthand alias for `--exclude <MODULES>`.
- **New native Linux modules (zero subprocesses):**
  - `virt` (System): detects Docker, Podman, LXC, Kubernetes, containerd, systemd-nspawn, WSL, KVM/QEMU, VMware, VirtualBox, Hyper-V, Xen, Parallels, bhyve, Cloud VMs, and Bare Metal. Tracked in `--snapshot` / `--compare` as `system.virt`.
  - `load` (Hardware): 1m / 5m / 15m load averages from `/proc/loadavg` with graceful `"Unknown"` fallback.
  - `temp` (Hardware): safe cross-distro CPU/system temperature from `/sys/class/hwmon` (prioritizing `coretemp`, `k10temp`, `zenpower`, `cpu_thermal`, `thinkpad`, `dell_smm`, `soc_thermal`, `acpitz`) with `/sys/class/thermal/thermal_zone*` fallback. Cleanly omitted in terminal output (and `null` in JSON) when no readable sensor is available.
- **Cross-distro & container hardening:**
  - Bounded wall-clock timeouts with drained stdout/stderr pipes (`run_command_timeout`) on all external fallback commands (`rpm`, `lspci`, `ip`, `gdctl`, `ptyxis`, desktop `--version`) so hung tools never block execution.
  - Panic-safe parallel thread joins (`unwrap_or_default()`) in `system::collect`.
  - Improved `/etc/os-release` parsing (ignores `#` comments, supports single-quoted values, falls back to `NAME` + `VERSION_ID` when `PRETTY_NAME` is absent).
  - Hardened identity fallbacks (`LOGNAME`, `/etc/hostname`, `HOSTNAME`), expanded DRM GPU driver recognition (`nvidia`, `virtio_gpu`, `vmwgfx`, `qxl`, `bochs-drm`, `simpledrm`), and virtual network interface filtering (`podman`, `cni`, `flannel`).
- **Toolchain, security & manifest hygiene:**
  - Updated `serde` (`1.0.230`) and `serde_json` (`1.0.157`) in `Cargo.lock` to resolve the `serde_json` advisory and yanked `serde` version flagged by `cargo deny`.
  - Removed redundant `package.homepage` warning and added `[lints]` rules in `Cargo.toml`.
  - Added root `CHANGELOG.md` and updated `README.md`, `index.html`, and `packaging/arch/PKGBUILD`.

## Compatibility

- **JSON schema:** stays at `schema_version: 1`. Existing fields are unchanged; `virt`, `load`, and `temp` appear when enabled.
- **Snapshots:** `system.virt` is included as a stable machine property; `load` and `temp` are marked volatile alongside `uptime` and `local_ip`.
- **MSRV:** remains Rust `1.95` (`edition = "2024"`). Prebuilt release packages need no Rust on the user's machine.
