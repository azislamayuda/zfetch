# zfetch v0.9.0: Release Notes

zfetch v0.9.0 focuses on a smaller binary, lower memory overhead, targeted bug fixes, and up-to-date CI workflows while keeping JSON schema v1 and CLI flags unchanged.

## Smaller binary and fewer dependencies

- Replaced the `json5` crate (and transitive `ucd-trie`) with an internal JSONC parser helper (`//` line comments, `/* ... */` block comments, and trailing commas) feeding `serde_json`.
- Config files that use JSON5-only syntax (unquoted keys, single-quoted strings, hex numbers) are no longer read. Use JSONC: quote keys and use double quotes. Comments and trailing commas still work.
- Direct dependencies are now three crates: `serde`, `serde_json`, and `libc` (12 crates total in `Cargo.lock`).
- Compact x86_64 binary size dropped from `851,320` bytes (v0.8.1) to `834,440` bytes (`-16,880` bytes / `-1.98%`).
- Speed (200 runs, 5 alternating rounds): median `2,441` ms (v0.8.1) vs `2,477` ms (v0.9.0), `+1.5%`, within run-to-run noise.

## Lower memory usage and fewer system reads

- Streamed Alpine (`apk`) and Void (`xbps`) package database counting line-by-line via `BufReader` instead of reading full files into memory.
- Shared one `/proc/cpuinfo` read across `virt` and `cpu`.
- Cached the `ZFETCH_PROFILE` environment check via `OnceLock`.
- Measured peak RSS on a normal run (median of 10 runs): `3,328` KiB.

## Bug fixes

- `temp`: check `temp1_input` through `temp4_input` in `/sys/class/hwmon` when `temp1_input` is missing or unreadable.
- `--doctor --privacy`: match the main collector's `LOGNAME`, `/etc/hostname`, and `HOSTNAME` fallbacks during redaction.
- `--config`: reject empty values and flag-like arguments (such as `--config --json`).
- `--benchmark`: clear previous timing entries when starting a benchmark pass.

## Toolchain, CI, and compatibility

- Verified on Rust `1.101.0` (`edition = "2024"`, `rust-version = "1.95"`).
- Updated `Cargo.lock` (`proc-macro2` 1.0.113, `syn` 3.0.12).
- Upgraded all remaining GitHub Actions workflows to `actions/checkout@v7` and `actions/upload-artifact@v7`.
- JSON output schema remains version `1`.
