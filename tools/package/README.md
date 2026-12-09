# Packaging

Windows first: an MSI. Linux second: a `.deb` and an AppImage. Both scripts
build the same `figtree-app` binary in release mode; neither installs anything
from the network.

## Prerequisites

| Target | Needs | Install |
| --- | --- | --- |
| Windows MSI | Rust MSVC toolchain, [WiX Toolset 3](https://wixtoolset.org/), `cargo-wix` | `cargo install cargo-wix` (WiX itself is a separate install) |
| Linux `.deb` | `cargo-deb` | `cargo install cargo-deb` |
| Linux AppImage | `appimagetool` | distro package, or the AppImage from AppImageKit releases |

The release version comes from `[workspace.package] version` in the root
`Cargo.toml`. It is `0.0.0` today, which no installer accepts; the Windows
script stops until a real version is set (`-Version 1.0.0` overrides, and the
workspace version should be bumped with it).

## Commands

Windows (PowerShell, from the repo root):

```powershell
tools\package\release.ps1
```

- With `cargo-wix`: builds `target\release\figtree-app.exe`, then the MSI at
  `out\package\figtree-<version>.msi`. `wix\main.wxs` is generated once by
  `cargo wix init` and then belongs to the repo.
- Without it: writes `out\package\wix.json` (product name, manufacturer,
  version, binary, upgrade GUID, MSI path) and prints the four commands to run.
  Exit code 3.

Linux:

```bash
tools/package/release.sh
```

- `.deb` → `out/package/figtree-app_<version>_<arch>.deb` when `cargo-deb` is
  present.
- AppImage → builds the `out/package/Figtree.AppDir` layout (binary, `AppRun`,
  desktop entry) and runs `appimagetool` when present, otherwise prints the
  command. The desktop entry's `Icon=figtree` has no file yet: icons are redrawn
  in Phase 8 and no art exists.

## Verified on this machine (Linux, 2026-12-06)

- `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` — pass.
- `bash -n tools/package/release.sh` — parses.
- `tools/package/release.sh` runs to completion (exit 0): it builds
  `release/figtree-app` and writes the complete AppDir layout (`AppRun`,
  desktop entry, binary).
- That run used `CARGO_TARGET_DIR`, `TMPDIR` and `OUT` pointed at a disk-backed
  path, because `/tmp` on this box hit its per-user tmpfs quota. The script
  honours all three; with default paths it writes to `target/` and `out/package`.
- Both scripts take the version from the workspace: `0.0.0` today, so nothing is
  signable or installable yet.
- No `.deb` was produced: `cargo-deb` is not installed and nothing was
  downloaded.
- No AppImage was produced: `appimagetool` is not installed.
- `release.ps1` has not been executed or parsed: there is no PowerShell on this
  machine and no Windows box in this worktree. Treat its command sequence as
  unverified until it runs on Windows.
- No MSI has been built or installed anywhere.

## Still open

- `figtree-app` is the binary name; a release may want `figtree`. Renaming it
  changes the desktop entry, `AppRun` and the MSI shortcut together.
- Code signing (Windows) and a maintained `wix\main.wxs` are not set up.
- .deb dependencies are whatever `cargo-deb` infers from the linked libraries;
  they have not been reviewed against a clean machine.

## Windows build from this Linux host

No sudo and no network installer is needed: the cross toolchain and the NSIS
compiler are fetched as `.deb` files and unpacked into `~/opt`.

```bash
# one-off: mingw (for the MSVC-free gnu target) and NSIS
mkdir -p /tmp/mingw && cd /tmp/mingw
apt-get download binutils-mingw-w64-base binutils-mingw-w64-x86-64 \
  mingw-w64-common mingw-w64-x86-64-dev gcc-mingw-w64-base \
  gcc-mingw-w64-x86-64-posix gcc-mingw-w64-x86-64-posix-runtime
mkdir -p ~/opt/mingw && for d in *.deb; do dpkg -x "$d" ~/opt/mingw; done
ln -sf x86_64-w64-mingw32-gcc-posix ~/opt/mingw/usr/bin/x86_64-w64-mingw32-gcc

mkdir -p /tmp/nsis && cd /tmp/nsis
apt-get download nsis nsis-common
mkdir -p ~/opt/nsis && for d in *.deb; do dpkg -x "$d" ~/opt/nsis; done

# build the GUI exe and the installer
export PATH=$HOME/opt/mingw/usr/bin:$HOME/.cargo/bin:$PATH
cargo build --release -p figtree-app --target x86_64-pc-windows-gnu
NSISDIR=$HOME/opt/nsis/usr/share/nsis ~/opt/nsis/usr/bin/makensis \
  -DVERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -1) \
  -DROOT=$PWD tools/package/figtree.nsi
```

`tools/package/figtree.nsi` installs `figtree-app.exe` plus the `spec/` folder it
reads at run time, and points the shortcuts' "start in" at the install
directory. Windowing is GUI-subsystem in release builds, so no console opens
behind the app. **The installer has not been run on a Windows machine yet** —
that is the next check.
