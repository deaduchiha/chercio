#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 2 || $# -gt 4 ]]; then
  echo "Usage: $0 <version> <arch> [binary_path] [out_dir]" >&2
  exit 1
fi

RAW_VERSION="$1"
VERSION="${RAW_VERSION#v}"
ARCH="$2"
BIN_PATH="${3:-target/release/chercio}"
OUT_DIR="${4:-dist}"

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PLIST_TEMPLATE="${ROOT_DIR}/packaging/macos/Info.plist"
ICON_PATH="${ROOT_DIR}/assets/brand/desktop/chercio.icns"

if [[ ! -f "${BIN_PATH}" ]]; then
  echo "Error: binary not found: ${BIN_PATH}" >&2
  exit 1
fi
if [[ ! -f "${ICON_PATH}" ]]; then
  echo "Error: macOS icon not found: ${ICON_PATH}" >&2
  exit 1
fi
if [[ ! -f "${PLIST_TEMPLATE}" ]]; then
  echo "Error: Info.plist template not found: ${PLIST_TEMPLATE}" >&2
  exit 1
fi

mkdir -p "${OUT_DIR}"
ABS_OUT="$(cd "${OUT_DIR}" && pwd)"

STAGE_DIR="$(mktemp -d "${TMPDIR:-/tmp}/chercio-macos-pkg.XXXXXX")"
trap 'rm -rf "${STAGE_DIR}"' EXIT

APP_BUNDLE="${STAGE_DIR}/Chercio.app"
mkdir -p "${APP_BUNDLE}/Contents/MacOS" "${APP_BUNDLE}/Contents/Resources"

cp "${BIN_PATH}" "${APP_BUNDLE}/Contents/MacOS/Chercio"
chmod +x "${APP_BUNDLE}/Contents/MacOS/Chercio"
cp "${ICON_PATH}" "${APP_BUNDLE}/Contents/Resources/chercio.icns"
sed "s/__VERSION__/${VERSION}/g" "${PLIST_TEMPLATE}" > "${APP_BUNDLE}/Contents/Info.plist"
plutil -lint "${APP_BUNDLE}/Contents/Info.plist"

if [[ -n "${APPLE_SIGNING_IDENTITY:-}" ]]; then
  echo "Signing Chercio.app with identity: ${APPLE_SIGNING_IDENTITY}"
  codesign --force --deep --options runtime --timestamp --sign "${APPLE_SIGNING_IDENTITY}" "${APP_BUNDLE}"
else
  echo "Ad-hoc signing Chercio.app"
  codesign --force --deep --sign - "${APP_BUNDLE}"
fi

# Replace staged copy in out_dir for local inspection if desired
rm -rf "${ABS_OUT}/Chercio.app"
cp -R "${APP_BUNDLE}" "${ABS_OUT}/Chercio.app"

ZIP_NAME="Chercio-${VERSION}-macos-${ARCH}.zip"
ZIP_PATH="${ABS_OUT}/${ZIP_NAME}"
rm -f "${ZIP_PATH}" "${ZIP_PATH}.sha256"
ditto -c -k --sequesterRsrc --keepParent "${APP_BUNDLE}" "${ZIP_PATH}"

DMG_STAGE="${STAGE_DIR}/dmg-root"
mkdir -p "${DMG_STAGE}"
cp -R "${APP_BUNDLE}" "${DMG_STAGE}/Chercio.app"
ln -s /Applications "${DMG_STAGE}/Applications"

DMG_NAME="Chercio-${VERSION}-macos-${ARCH}.dmg"
DMG_PATH="${ABS_OUT}/${DMG_NAME}"
rm -f "${DMG_PATH}" "${DMG_PATH}.sha256"

create_dmg() {
  local max_attempts=5
  local attempt
  for attempt in $(seq 1 "${max_attempts}"); do
    rm -f "${DMG_PATH}"
    sync
    if hdiutil create -volname "Chercio" -srcfolder "${DMG_STAGE}" -fs APFS -ov -format UDZO "${DMG_PATH}"; then
      return 0
    fi
    echo "Warning: hdiutil APFS create failed on attempt ${attempt}/${max_attempts}; trying HFS+ fallback..." >&2
    rm -f "${DMG_PATH}"
    sync
    if hdiutil create -volname "Chercio" -srcfolder "${DMG_STAGE}" -fs HFS+ -ov -format UDZO "${DMG_PATH}"; then
      return 0
    fi
    echo "Warning: hdiutil create failed on attempt ${attempt}/${max_attempts}; detaching stray volumes and retrying..." >&2
    for vol in /Volumes/Chercio*; do
      if [[ -e "${vol}" ]]; then
        hdiutil detach -force "${vol}" 2>/dev/null || true
      fi
    done
    if [[ "${attempt}" -lt "${max_attempts}" ]]; then
      sleep "$((attempt * 3))"
    fi
  done
  echo "Error: hdiutil create failed after ${max_attempts} attempts" >&2
  return 1
}

create_dmg

(
  cd "${ABS_OUT}"
  shasum -a 256 "${ZIP_NAME}" > "${ZIP_NAME}.sha256"
  shasum -a 256 "${DMG_NAME}" > "${DMG_NAME}.sha256"
)

echo "Packaged macOS artifacts:"
echo "  ${ABS_OUT}/Chercio.app"
echo "  ${ZIP_PATH}"
echo "  ${DMG_PATH}"
