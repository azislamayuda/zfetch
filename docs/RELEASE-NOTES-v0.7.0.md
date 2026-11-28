# zfetch v0.7.0: Release Notes

Status: **Draft for owner review.**

zfetch v0.7.0 "Lean & Fast" is a maintenance release with no new features. A normal run no
longer starts any subprocess, the code is split into smaller modules, and CI checks the
dependencies. Normal runs stay offline.

## Highlights

- **No subprocess on a normal run.** The Shell line no longer runs `bash --version`. The
  version now comes from the dpkg database, and only when `$SHELL` is `/bin/bash` or
  `/usr/bin/bash`. The `df` fallback for disks is removed: `/proc/self/mountinfo` is always
  present, and the fallback never found a disk that the native reader missed.
- **Smaller modules.** `advanced.rs` is split into `themes.rs`, `config_cmd.rs` and `json.rs`.
  The optional hardware telemetry is split into `telemetry/{cpu,gpu,battery,display}.rs`.
  Output is unchanged.
- **Dependency checks in CI.** `cargo deny check` (advisories, bans, licenses, sources) now
  runs on every push. `deny.toml` allows MIT, Apache-2.0 and Unicode-3.0.
- **Minimum Rust version.** `Cargo.toml` now sets `rust-version = "1.95"`.

## Output changes

- **Shell line:** with bash from dpkg, it reads `bash 5.3` instead of `bash 5.3.9`. dpkg stores
  only the upstream version, not bash's patch level. Without a dpkg entry (Arch, Fedora,
  openSUSE, or a bash outside `/bin` and `/usr/bin`) it reads `bash`. Other shells are unchanged.
- **Everything else:** JSON (`schema_version` 1), `--snapshot` and `--compare` output are
  unchanged, except `zfetch_version` and the bash version above. This was checked against the
  v0.6.0 binary with the shell held fixed, across 12 output modes.
- **Comparing with a v0.6.0 snapshot:** `--compare` shows one change, `system.shell`
  `bash 5.3.9 -> bash 5.3`, because the shell value itself changed.

## Performance

Measured on the development laptop (Ubuntu 26.04, Intel i5-1145G7) with the compact build.
The command was `zfetch --no-logo --no-color`, with 30 paired runs per round and the two
binaries alternating. RSS is peak resident memory from `wait4` (`ru_maxrss`).

| | v0.6.0 | v0.7.0 |
|---|---|---|
| Median startup, rounds 1–3 | 4.28–4.34 ms | 4.37–4.42 ms |
| Median startup, rounds 4–6 | 4.13–4.16 ms | 4.24–4.28 ms |
| Average RSS, rounds 1–3 | 3,404.0 KiB | 3,404.2 KiB (+0.2 KiB) |
| Average RSS, rounds 4–6 | 3,422.1 KiB | 3,402.1 KiB (−20.0 KiB, −0.58%) |
| Binary size (compact) | 839,584 B | 833,360 B (−6,224 B) |

- **RSS:** the result is a tie within measurement noise; one round can move by about
  25 KiB. Over all six rounds v0.7.0 averages 9.9 KiB lower.
- **Startup:** v0.7.0 measured 2–3% slower in median on this machine. It was not faster.
- **Subprocesses:** a normal run on this laptop now makes no subprocess call (v0.6.0 made
  one) and no `connect()` call. The two `sendto` calls are netlink requests to the local
  kernel for the Local IP line, the same as v0.6.0.

## Compatibility

- **Rust 1.95 or newer is needed to build from source.** The `json5` dependency uses
  let-chains, which need Rust 1.88. zfetch itself uses an `if let` guard in `src/cli.rs`,
  which needs Rust 1.95. Older compilers now stop with a clear "requires rustc 1.95" message.
- **Binary release packages are not affected.** The `.deb`, `.rpm`, Arch and portable
  packages are built by the release workflow and need no Rust on the user's machine.
- Every CLI flag keeps its behavior. The config file format is unchanged.
- Dependencies are unchanged: `serde_json` is kept. `Cargo.lock` has patch updates for
  `itoa`, `syn` and `ucd-trie`; `json5` stays at 1.3.7.

## Known limitations

- **RPM distros:** on Fedora, openSUSE and Rocky the package counter still runs `rpm -qa`
  on every run. Reading `rpmdb.sqlite` directly would need a SQLite reader.
- **Desktop version:** on Debian and Ubuntu the GNOME version comes from dpkg. Elsewhere,
  and for KDE Plasma, Xfce, Cinnamon and MATE, the desktop's `--version` command still runs.
- **Rare fallbacks:** `lspci`, `ip`, `gdctl` and `ptyxis --version` still run if the native
  reader finds nothing. None of them runs on a normal run on the development laptop.
