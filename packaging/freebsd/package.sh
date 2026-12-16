#!/usr/bin/env bash
# Build and package MailWaraq for FreeBSD:
#
#   $DIST/mailwaraq-<version>-freebsd-<arch>.tar.gz   bin/ (mailwaraq, mailwaraq-cli) and share/
#                                                      (desktop entry, metainfo, icons, docs)
#
# Usage: packaging/freebsd/package.sh [--skip-build]
#
# Needs: bash, cargo, and the libraries the window loads at run time (libxkbcommon, wayland or
# libX11, mesa-libs or vulkan-loader). Run by .github/workflows/package.yml inside a FreeBSD VM.
set -euo pipefail
# shellcheck source=../env.sh
. "$(dirname "${BASH_SOURCE[0]}")/../env.sh"
LINUX="$ROOT/packaging/linux"
APP_ID=com.waraqapps.mailwaraq

SKIP_BUILD=0
while [[ $# -gt 0 ]]; do
  case "$1" in
    --skip-build) SKIP_BUILD=1; shift ;;
    -h | --help) sed -n '2,10p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

ARCH="$(uname -m)"
case "$ARCH" in
  amd64 | x86_64) ARCH=x86_64 ;;
  arm64 | aarch64) ARCH=aarch64 ;;
  *) echo "unsupported architecture $ARCH" >&2; exit 2 ;;
esac
BASENAME="mailwaraq-$VERSION-freebsd-$ARCH"

echo "==> MailWaraq $VERSION for FreeBSD $ARCH"

if [[ $SKIP_BUILD == 0 ]]; then
  (cd "$ROOT" && cargo build --release --locked -p mailwaraq -p mailwaraq-cli)
fi
BIN="$CARGO_TARGET_DIR/release"
WORK="$CARGO_TARGET_DIR/freebsd-package"
STAGE="$WORK/$BASENAME"
rm -rf "$WORK"

# BSD install has no -D: make the directories first.
mkdir -p "$STAGE/bin" "$STAGE/share/applications" "$STAGE/share/mime/packages" "$STAGE/share/metainfo" \
  "$STAGE/share/icons" "$STAGE/share/doc/mailwaraq"
install -m 755 "$BIN/mailwaraq" "$STAGE/bin/mailwaraq"
install -m 755 "$BIN/mailwaraq-cli" "$STAGE/bin/mailwaraq-cli"
strip "$STAGE/bin/mailwaraq" "$STAGE/bin/mailwaraq-cli" 2>/dev/null || true
install -m 644 "$LINUX/$APP_ID.desktop" "$STAGE/share/applications/$APP_ID.desktop"
install -m 644 "$LINUX/$APP_ID.mime.xml" "$STAGE/share/mime/packages/$APP_ID.xml"
sed -e "s/@VERSION@/$VERSION/g" -e "s/@DATE@/$MAILWARAQ_BUILD_DATE/g" \
  "$LINUX/$APP_ID.metainfo.xml.in" >"$STAGE/share/metainfo/$APP_ID.metainfo.xml"
cp -R "$ROOT/assets/app-icon/hicolor" "$STAGE/share/icons/"
copy_docs "$STAGE/share/doc/mailwaraq"

tar -C "$WORK" -czf "$DIST/$BASENAME.tar.gz" "$BASENAME"
echo "wrote $DIST/$BASENAME.tar.gz"
"$STAGE/bin/mailwaraq-cli" --version
echo "==> done"
