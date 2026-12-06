#!/usr/bin/env bash
# Linux packages for Figtree: .deb via cargo-deb, then an AppImage recipe.
#
#   tools/package/release.sh
#
# Does not install anything from the network. A missing tool is reported and
# that package is skipped; the rest still runs.
set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
cd "$root"
target=${CARGO_TARGET_DIR:-target}

version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -1)
out=${OUT:-out/package}
mkdir -p "$out"

cargo build --release -p figtree-app

# ---- .deb ---------------------------------------------------------------
if command -v cargo-deb >/dev/null 2>&1; then
    cargo deb -p figtree-app --no-build --output "$out"
    echo "built $(ls "$out"/*.deb 2>/dev/null | tail -1)"
else
    cat <<'EOF'
cargo-deb not found; not installing from the network. To build the .deb:
  cargo install cargo-deb
  cargo build --release -p figtree-app
  cargo deb -p figtree-app --no-build --output out/package
EOF
fi

# ---- AppImage ------------------------------------------------------------
# Recipe only: no appimagetool on this machine. Builds the AppDir layout and
# prints the final command.
appdir=$out/Figtree.AppDir
rm -rf "$appdir"
mkdir -p "$appdir/usr/bin" "$appdir/usr/share/applications"

cp "$target/release/figtree-app" "$appdir/usr/bin/figtree-app"

cat >"$appdir/AppRun" <<'EOF'
#!/bin/sh
here=$(dirname "$(readlink -f "$0")")
exec "$here/usr/bin/figtree-app" "$@"
EOF
chmod +x "$appdir/AppRun"

cat >"$appdir/usr/share/applications/figtree.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=Figtree
Comment=Accounting
Exec=figtree-app
Icon=figtree
Categories=Office;Finance;
Terminal=false
EOF
cp "$appdir/usr/share/applications/figtree.desktop" "$appdir/figtree.desktop"

# Icon art is not drawn yet (Phase 8: icons are redrawn, never copied), so the
# desktop entry points at a name with no file. appimagetool still packages.
export ARCH
case "$(uname -m)" in
    x86_64) ARCH=x86_64 ;;
    aarch64 | arm64) ARCH=aarch64 ;;
    *) ARCH=$(uname -m) ;;
esac

echo "AppDir ready: $appdir (version $version)"
if command -v appimagetool >/dev/null 2>&1; then
    appimagetool "$appdir" "$out/Figtree-$version-$ARCH.AppImage"
    echo "built $out/Figtree-$version-$ARCH.AppImage"
else
    echo "appimagetool not found; not installing from the network. To finish:"
    echo "  wget https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-\$ARCH.AppImage"
    echo "  chmod +x appimagetool-\$ARCH.AppImage"
    echo "  ./appimagetool-\$ARCH.AppImage $appdir $out/Figtree-$version-\$ARCH.AppImage"
fi
