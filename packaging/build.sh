#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ACTION="${1:-all}"
VERSION="${2:-$(sed -n 's/^version = "\([^"]*\)"/\1/p' "$ROOT/Cargo.toml" | head -n 1)}"
BIN="${BIN:-$ROOT/target/release/dev-cleaner}"
DIST="$ROOT/dist"
APP_ID="io.github.betzalel75.DevCleaner"
DESKTOP="$ROOT/packaging/linux/${APP_ID}.desktop"
METAINFO="$ROOT/packaging/linux/${APP_ID}.metainfo.xml"
ICON_SVG="$ROOT/packaging/linux/${APP_ID}.svg"

mkdir -p "$DIST"

require_binary() {
  if [ ! -x "$BIN" ]; then
    echo "Binaire introuvable : $BIN" >&2
    exit 1
  fi
}

build_deb() {
  require_binary
  local pkg="$DIST/deb/dev-cleaner_${VERSION}_amd64"
  local deb_version="${VERSION//-/\~}"
  rm -rf "$DIST/deb"
  mkdir -p "$pkg/DEBIAN"

  install -Dm755 "$BIN" "$pkg/usr/bin/dev-cleaner"
  install -Dm644 "$DESKTOP" "$pkg/usr/share/applications/${APP_ID}.desktop"
  install -Dm644 "$METAINFO" "$pkg/usr/share/metainfo/${APP_ID}.metainfo.xml"
  install -Dm644 "$ICON_SVG" "$pkg/usr/share/icons/hicolor/scalable/apps/${APP_ID}.svg"
  for size in 16 32 48 64 128 256 512; do
    install -Dm644 "$ROOT/packaging/linux/icons/hicolor/${size}x${size}/apps/${APP_ID}.png" \
      "$pkg/usr/share/icons/hicolor/${size}x${size}/apps/${APP_ID}.png"
  done

  cat > "$pkg/DEBIAN/control" <<EOF
Package: dev-cleaner
Version: $deb_version
Section: utils
Priority: optional
Architecture: amd64
Maintainer: Betzalel75 <Betzalel75@users.noreply.github.com>
Depends: libc6, libfontconfig1, libfreetype6, libx11-6, libx11-xcb1, libxkbcommon0, libxkbcommon-x11-0, libxcb1
Description: Nettoyage interactif des artefacts de développement
 Application Rust + Slint qui détecte et supprime les artefacts de build
 (caches, node_modules, target...) dans les répertoires de développement.
 Interface graphique légère, 100 % locale, avec simulation et exclusions.
EOF

  dpkg-deb --build --root-owner-group "$pkg" "$DIST/dev-cleaner_${deb_version}_amd64.deb"
}

build_rpm() {
  require_binary
  local topdir="$DIST/rpm/rpmbuild"
  local rpm_version="${VERSION//-/\~}"
  rm -rf "$DIST/rpm"
  mkdir -p "$topdir"/{BUILD,RPMS,SOURCES,SPECS,SRPMS}

  rpmbuild -bb "$ROOT/packaging/rpm/dev-cleaner.spec" \
    --define "_topdir $topdir" \
    --define "devcleaner_version $rpm_version" \
    --define "devcleaner_binary $BIN" \
    --define "devcleaner_root $ROOT"

  find "$topdir/RPMS" -name '*.rpm' -exec cp {} "$DIST/" \;
}

build_flatpak() {
  local flatpak_dir="$DIST/flatpak"
  local stage="$flatpak_dir/src"
  local build="$flatpak_dir/build"
  local repo="$flatpak_dir/repo"

  if ! command -v flatpak-builder >/dev/null 2>&1; then
    echo "flatpak-builder est requis (sudo apt install flatpak-builder appstream-compose)" >&2
    exit 1
  fi

  if [ ! -f "$ROOT/cargo-sources.json" ]; then
    echo "cargo-sources.json est requis (généré depuis Cargo.lock)" >&2
    exit 1
  fi

  rm -rf "$flatpak_dir"
  mkdir -p "$stage"
  tar -C "$ROOT" \
    --exclude='./.git' \
    --exclude='./target' \
    --exclude='./dist' \
    --exclude='./node_modules' \
    -cf - . | tar -C "$stage" -xf -

  cp "$ROOT/packaging/flatpak/${APP_ID}.yml" "$stage/manifest.yml"

  flatpak-builder --disable-rofiles-fuse --force-clean --repo "$repo" "$build" "$stage/manifest.yml"
  flatpak build-bundle "$repo" "$DIST/dev-cleaner-${VERSION}-x86_64.flatpak" "$APP_ID"
}

build_appimage() {
  require_binary
  local appdir="$DIST/appimage/dev-cleaner.AppDir"
  local icon_png="$ROOT/packaging/linux/icons/hicolor/256x256/apps/${APP_ID}.png"

  if ! command -v appimagetool >/dev/null 2>&1; then
    echo "appimagetool est requis" >&2
    exit 1
  fi

  rm -rf "$DIST/appimage"
  mkdir -p "$appdir/usr/bin" "$appdir/usr/share/applications" \
    "$appdir/usr/share/metainfo" "$appdir/usr/share/icons/hicolor/scalable/apps"
  install -Dm755 "$BIN" "$appdir/usr/bin/dev-cleaner"
  install -Dm644 "$DESKTOP" "$appdir/usr/share/applications/${APP_ID}.desktop"
  install -Dm644 "$METAINFO" "$appdir/usr/share/metainfo/${APP_ID}.metainfo.xml"
  install -Dm644 "$METAINFO" "$appdir/usr/share/metainfo/${APP_ID}.appdata.xml"
  install -Dm644 "$ICON_SVG" "$appdir/usr/share/icons/hicolor/scalable/apps/${APP_ID}.svg"
  for size in 16 32 48 64 128 256 512; do
    install -Dm644 "$ROOT/packaging/linux/icons/hicolor/${size}x${size}/apps/${APP_ID}.png" \
      "$appdir/usr/share/icons/hicolor/${size}x${size}/apps/${APP_ID}.png"
  done

  if command -v linuxdeploy >/dev/null 2>&1; then
    if ! APPIMAGE_EXTRACT_AND_RUN=1 linuxdeploy \
      --appdir "$appdir" \
      --executable "$BIN" \
      --desktop-file "$DESKTOP" \
      --icon-file "$icon_png"; then
      echo "Avertissement : linuxdeploy a échoué, AppImage générée sans bibliothèques embarquées" >&2
    fi
  fi

  cp "$DESKTOP" "$appdir/${APP_ID}.desktop"
  cp "$icon_png" "$appdir/${APP_ID}.png"
  [ -f "$appdir/.DirIcon" ] || cp "$icon_png" "$appdir/.DirIcon"
  if [ ! -x "$appdir/AppRun" ]; then
    cat > "$appdir/AppRun" <<'EOF'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/dev-cleaner" "$@"
EOF
    chmod +x "$appdir/AppRun"
  fi

  ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 appimagetool -n \
    "$appdir" "$DIST/dev-cleaner-${VERSION}-x86_64.AppImage"
}

case "$ACTION" in
  deb) build_deb ;;
  rpm) build_rpm ;;
  flatpak) build_flatpak ;;
  appimage) build_appimage ;;
  all)
    build_deb
    build_rpm
    build_flatpak
    build_appimage
    ;;
  *)
    echo "Usage : $0 <deb|rpm|flatpak|appimage|all> [version]" >&2
    exit 2
    ;;
esac
