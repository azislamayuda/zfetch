# zfetch landing page: content brief

This brief describes what a future landing page should say and where each fact comes from.
It is not the page itself. Every claim below points to a file in this repository. Keep the
page in step with [README.md](../../README.md): when the two disagree, the README wins.

## 1. Purpose and audience

The page is for Linux users who already know neofetch or fastfetch and want a fast,
lightweight alternative that runs offline. They read terminal output every day, they install
software from a package or a tarball, and they care about what a tool reads and sends. The
page has one job: show what zfetch prints, show that it is small and private by default, and
get it installed in under a minute.

## 2. Primary call to action

**Download zfetch from GitHub Releases.** Every button and link in the hero and the packages
section leads to <https://github.com/azislamayuda/zfetch/releases/latest> or to the install
command for the visitor's format. There is no secondary call to action above the fold.

## 3. Hero

- **Headline:** Fast. Lightweight. Rust-powered. Built for Linux.
  (Source: README.md, line 3.)
- **Subheading:** A system information CLI that reads native Linux interfaces, prints a clean
  terminal view or JSON, and makes no network connection on a normal run.
  (Source: README.md intro and "Privacy" section.)
- **Install commands,** one tab per format. Copy these exactly from README.md "Installation":

  | Tab | Command |
  | --- | --- |
  | Debian / Ubuntu | `sudo apt install ./zfetch_0.9.0-1_amd64.deb` |
  | Fedora / Rocky (RPM) | `sudo dnf install ./zfetch-0.9.0-1.el9.x86_64.rpm` |
  | Arch Linux | `sudo pacman -U ./zfetch-0.9.0-1-x86_64.pkg.tar.zst` |
  | Portable (static musl) | `tar -xzf zfetch-0.9.0-linux-x86_64-musl.tar.gz` then `./zfetch-0.9.0-linux-x86_64-musl/zfetch` |

  Each tab notes that the file is downloaded from the Releases page first, and links to the
  ARM64 file name where one exists (README.md "Release assets: v0.9.0").

## 4. Sections, in order

| # | Section | Goal | Content | Source |
| --- | --- | --- | --- | --- |
| 1 | Features | Show what it detects in one glance | The eight rows of the README "Features" table: system, hardware, network, package counts, terminal, customization, automation, maintenance. Note that hardware and desktop fields are best effort. | README.md "Features" |
| 2 | Output example | Let the visitor see the result before installing | The text block in section 5 of this brief, in a monospace frame. | Section 5 below |
| 3 | Why zfetch | Explain what zfetch offers, using only zfetch's own facts | A native Rust binary, no subprocess and no `connect()` on a normal run on the development laptop, `--snapshot`/`--compare`, `--privacy`, JSON schema 1, signed release files. Make no comparison with neofetch or fastfetch: no speed, size or feature claims against them. The logos are adapted from fastfetch artwork, and the page must say so where logos appear. | docs/RELEASE-NOTES-v0.7.0.md "Performance"; docs/RELEASE-NOTES-v0.6.0.md; docs/THIRD_PARTY_LOGOS.md |
| 4 | Packages and supported distros | Help the visitor pick a download | **Tested in CI:** `.deb` installed on Ubuntu 22.04 (amd64, arm64); `.rpm` installed on Rocky Linux 9 (x86_64, aarch64); musl and GNU binaries smoke-tested on the native CI runner. **Arch (x86_64): built and inspected in CI, not installed.** It does not count as tested. **Should work, not tested:** Debian, Linux Mint, Pop!_OS (same `.deb` format and GLIBC 2.35 target); AlmaLinux 9 and Fedora (same `.rpm` format and GLIBC 2.34 target); Manjaro and EndeavourOS (Arch package format); Alpine, Void, Gentoo, openSUSE, NixOS (static musl build has no GLIBC requirement). | .github/workflows/release.yml (jobs `build-deb`, `build-rpm`, `build-musl`, `build-arch`); README.md "Linux support and downloads" |
| 5 | Privacy | Build trust | A normal run is offline; only `--check-update` and `--update` contact GitHub. `--privacy` hides username, hostname, IP and MAC addresses, serials and personal mount paths. Say plainly that Privacy Mode is **not** a guarantee of anonymity. | README.md "Privacy"; docs/RELEASE-NOTES-v0.6.0.md "Privacy" |
| 6 | Configuration | Show it adapts to the user | JSONC config at `~/.config/zfetch/config.jsonc`, `--init-config`, `--validate-config`, six themes, three layouts, `--only` / `--exclude`, custom ASCII logo. Use the README JSONC example as is. | README.md "Automatic distro logos and customization" |
| 7 | Verify your download | Serve careful users | `sha256sum -c --ignore-missing SHA256SUMS` and the `cosign verify-blob` command. | README.md "Release assets: v0.9.0" |

## 5. Output example

This is the shape of real `zfetch --privacy --no-color --no-logo` output from v0.9.0. Values
in `<angle brackets>` are placeholders: the page must show example values, never a real
machine's. The labels, section headings, order and value formats are real. With
`--privacy`, the identity line and Local IP read `hidden`, as shown. The page may add the
distro ASCII logo on the left, as a plain `zfetch --no-color` run does.

```text
hidden@hidden
zfetch v0.9.0

SYSTEM INFO ────────────────────────────
OS          <distro name and version>
Kernel      <6.8.0-generic>
Arch        x86_64
Virt        Bare Metal
Shell       bash <5.2>
DE          GNOME <46>
Session     Wayland
WM          Mutter (Wayland)
Terminal    <terminal name and version>
Packages    <1800> (dpkg), <20> (flatpak)

HARDWARE INFO ────────────────────────────
Host        <vendor and model>
BIOS        <vendor> <version> (<date>)
Display     1920x1080 @ 60 Hz [Built-in] (eDP-1)
CPU         <CPU model>
GPU         <GPU model>
Memory      <4.20> GiB / <16.00> GiB (<26>%)
Swap        <0.00> GiB / <4.00> GiB (<0>%)
Disk        <120.00> GiB / <250.00> GiB (<48>%) - ext4 [/]
Local IP    hidden
Battery     <85>% (<Discharging>)
Temp        <46.5>°C
Load        <0.42>, <0.38>, <0.31>
Uptime      <3h 12m>
```

Labels come from `zfetch --list-modules` (23 modules: 10 system, 13 hardware).

## 6. Numbers

Use only these. Each was measured by the project and has a source. Always state the machine
and method next to performance figures.

| Number | What it means | Source |
| --- | --- | --- |
| 834,440 bytes | Size of the v0.9.0 compact binary (down 16,880 B / 1.98% from v0.8.1's 851,320 bytes after removing `json5`) | docs/RELEASE-NOTES-v0.9.0.md |
| 3,328 KiB | Peak RSS of a v0.9.0 run (median of 10 runs) | docs/RELEASE-NOTES-v0.9.0.md |
| 833,360 bytes | Size of the v0.7.0 compact binary (down 6,224 B from v0.6.0) | docs/RELEASE-NOTES-v0.7.0.md "Performance" |
| 4.24–4.42 ms | Median startup of v0.7.0 on the development laptop, `--no-logo --no-color`. v0.7.0 was 2–3% slower than v0.6.0; do not present it as a speed gain | docs/RELEASE-NOTES-v0.7.0.md "Performance" |
| 0 | Subprocess and `connect()` calls on a normal run on the development laptop | docs/RELEASE-NOTES-v0.7.0.md "Performance" |
| about 53% / 18% | Smaller binary and lower peak RSS in v0.5.0 than v0.4.0, after removing `zbus` | docs/RELEASE-NOTES-v0.5.0.md "Smaller and faster" |
| 9 packages, 2 architectures | Release files per version, x86_64 and aarch64 | .github/workflows/release.yml (`Verify per-job checksums and exact asset list`) |
| 6 themes, 3 layouts | Built-in ANSI themes and terminal layouts | README.md "Automatic distro logos and customization" |
| 9 package sources | DPKG, RPM, Pacman, APK, Portage, XBPS, Flatpak, Snap, AppImage | README.md "Features" |

## 7. FAQ

1. **Does zfetch need the network?**
   No. A normal run makes no network connection. Only `zfetch --check-update` and
   `zfetch --update` contact the GitHub Releases API, and only when you run them.
2. **Is there an AppImage?**
   No. zfetch is a CLI tool, and AppImage is not a release format. zfetch can count AppImage
   files you already have. Use the static musl tarball on distros without a native package.
3. **What does Privacy Mode do?**
   `--privacy` hides the username, hostname, IP and MAC addresses, DMI serial numbers and
   personal mount paths in every output. It is not a guarantee of anonymity: disk sizes,
   package counts and the hardware list can still identify a machine.
4. **How do I update?**
   Run `zfetch --check-update`. On a `.deb` install, `zfetch --update` installs a verified
   update after you confirm. For RPM, Arch and portable installs it prints the manual command
   and changes nothing.
5. **Do I need Rust to install it?**
   No. The release packages are prebuilt. Only building from source needs Rust 1.95 or newer.

Sources: README.md "Privacy", "Updates", "Compatibility notes", "Build from source".

## 8. Footer and links

All links were checked on 2026-11-29 (HTTP 200 for the URLs; the repository paths exist).

| Link | URL on the page | Repository path |
| --- | --- | --- |
| GitHub repository | <https://github.com/azislamayuda/zfetch> | — |
| Releases | <https://github.com/azislamayuda/zfetch/releases> | — |
| README | <https://github.com/azislamayuda/zfetch/blob/main/README.md> | [README.md](../../README.md) |
| License (MIT) | <https://github.com/azislamayuda/zfetch/blob/main/LICENSE> | [LICENSE](../../LICENSE) |
| Issues | <https://github.com/azislamayuda/zfetch/issues> | — |
| Logo notices | link to the file in the repository | [docs/THIRD_PARTY_LOGOS.md](../THIRD_PARTY_LOGOS.md) |

Footer text: "Created by Azis Lamayuda · MIT License", matching the README credit line.

## 9. Accessibility and SEO basics

- **Page title:** `zfetch: fast Linux system information CLI in Rust`
- **Meta description** (125 characters):
  `zfetch is a fast, lightweight Linux system information CLI in Rust. Offline by default, with JSON output and native packages.`
- **Images:** every image needs alt text that says what it shows, such as
  "zfetch output in a terminal: OS, kernel, CPU, memory and disk lines". Decorative images
  get `alt=""`. Never put the output example only in an image; keep the text block in
  section 5 as real, selectable text.
- **Colors:** this brief proposes no brand palette, because the project has none. zfetch
  itself uses the eight named ANSI colors (`zfetch --list-themes`). If the page shows colored
  output, take the colors from a real terminal theme, and check every text and background
  pair: at least 4.5:1 for normal text and 3:1 for large text and UI borders (WCAG 2.2 AA).
  The `high-contrast` theme is the safest one to show.
- **Structure:** one `h1` (the headline), one `h2` per section, install commands in `<code>`
  blocks with a copy button that has a text label, and tabs that work with the keyboard.

## 10. Open questions for the owner

1. **Release body:** the published v0.7.0 release body on GitHub still starts with
   "Status: **Draft for owner review.**" (the line is removed from
   docs/RELEASE-NOTES-v0.7.0.md). Editing the release body is the owner's decision.
2. **Tested distros:** only the CI containers and the development laptop are tested. The
   laptop's Ubuntu version is **to confirm**. Do you have results from other distros to add?
3. **`gh attestation verify`:** not tested locally. Which `gh` version to document is the
   owner's decision.
4. **Hosting location and URL:** open, owner to decide.
