#!/usr/bin/env bash
# Publishes the CI prerelease built from HEAD as the stable release for the
# workspace version, with the asset names the in-app updater looks for.
# Usage: scripts/release.sh   (after pushing HEAD to main and waiting for CI)
set -euo pipefail

REPO="noirlang/forgetag"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT_DIR/Cargo.toml" | head -n1)"
TAG="v$VERSION"
SHA="$(git -C "$ROOT_DIR" rev-parse HEAD)"
SOURCE_TAG="commit-$SHA"
NOTES="$ROOT_DIR/docs/releases/$TAG.md"

[[ -f "$NOTES" ]] || { echo "Release notes not found: $NOTES" >&2; exit 1; }
if gh release view "$TAG" --repo "$REPO" >/dev/null 2>&1; then
  echo "$TAG already exists." >&2
  exit 1
fi
if ! gh release view "$SOURCE_TAG" --repo "$REPO" >/dev/null 2>&1; then
  echo "CI prerelease $SOURCE_TAG not found. Push HEAD to main and wait for the workflow." >&2
  exit 1
fi

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
gh release download "$SOURCE_TAG" --repo "$REPO" --dir "$WORK/ci"

mkdir -p "$WORK/out"
copy_asset() {
  local pattern="$1" target="$2" match
  match="$(find "$WORK/ci" -maxdepth 1 -name "$pattern" | head -n1)"
  [[ -n "$match" ]] || { echo "Missing CI asset: $pattern" >&2; exit 1; }
  cp "$match" "$WORK/out/$target"
}
copy_asset "*-linux-x64.AppImage" "forgetag.AppImage"
copy_asset "*-linux-x64.deb" "forgetag.deb"
copy_asset "*-linux-x64.rpm" "forgetag.rpm"
copy_asset "*-linux-x64.pkg.tar.zst" "forgetag.pkg.tar.zst"
copy_asset "*-windows-x64.msi" "forgetag.msi"
(cd "$WORK/out" && sha256sum forgetag.* > SHA256SUMS.txt)

gh release create "$TAG" "$WORK"/out/* \
  --repo "$REPO" \
  --target "$SHA" \
  --title "forgetag $TAG" \
  --notes-file "$NOTES" \
  --latest
echo "Published $TAG"
