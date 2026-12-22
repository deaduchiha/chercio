use crate::player::json::Json;
use sha2::{Digest, Sha256};
use std::{
    fmt::Write as _,
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_PAGE_URL: &str = "https://github.com/deaduchiha/chercio/releases";
pub const MANIFEST_URL: &str =
    "https://github.com/deaduchiha/chercio/releases/latest/download/release-manifest.json";

const ALLOWED_URL_PREFIX: &str = "https://github.com/deaduchiha/chercio/releases/";
const MAX_MANIFEST_BYTES: usize = 65_536;
const MAX_INSTALLER_BYTES: u64 = 150 * 1024 * 1024;
const HASH_CHUNK_BYTES: usize = 64 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseUpdate {
    pub version: String,
    pub tag: String,
    pub patch: String,
    pub release_url: String,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
    pub sha256: Option<String>,
    pub size_bytes: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(ReleaseUpdate),
    Downloading(ReleaseUpdate),
    Ready {
        update: ReleaseUpdate,
        installer_path: PathBuf,
    },
    Error(String),
}

impl UpdateStatus {
    pub fn available_update(&self) -> Option<&ReleaseUpdate> {
        match self {
            Self::Available(u) | Self::Downloading(u) | Self::Ready { update: u, .. } => Some(u),
            _ => None,
        }
    }
}

pub fn parse_semver(raw: &str) -> Option<(u32, u32, u32)> {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    let mut parts = stripped.split('.');
    let parse_part = |s: &str| {
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        s.parse::<u32>().ok()
    };
    let major = parse_part(parts.next()?)?;
    let minor = parse_part(parts.next()?)?;
    let patch = parse_part(parts.next()?)?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    matches!(
        (parse_semver(latest), parse_semver(current)),
        (Some(l), Some(c)) if l > c
    )
}

fn validate_release_url(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty()
        || trimmed.len() > 512
        || trimmed.chars().any(|c| c.is_whitespace() || c.is_control())
        || !trimmed.starts_with(ALLOWED_URL_PREFIX)
    {
        return None;
    }
    Some(trimmed.to_owned())
}

fn sanitize_asset_name(name: &str) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed.len() > 160
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    {
        return None;
    }
    Some(trimmed.to_owned())
}

fn validate_sha256_hex(hex: &str) -> Option<String> {
    let trimmed = hex.trim();
    if trimmed.len() != 64 || !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some(trimmed.to_ascii_lowercase())
}

fn platform_asset_keys() -> &'static [&'static str] {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        &["macosArm64Dmg", "macosArm64Zip"]
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        &["macosX64Dmg", "macosX64Zip"]
    }
    #[cfg(target_os = "windows")]
    {
        &["windowsSetup", "windowsZip"]
    }
    #[cfg(not(any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "x86_64"),
        target_os = "windows"
    )))]
    {
        &[]
    }
}

pub fn parse_manifest(body: &str, current_version: &str) -> Result<Option<ReleaseUpdate>, String> {
    parse_manifest_for_keys(body, current_version, platform_asset_keys())
}

fn parse_manifest_for_keys(
    body: &str,
    current_version: &str,
    keys: &[&str],
) -> Result<Option<ReleaseUpdate>, String> {
    let root = Json::parse(body).ok_or_else(|| "Invalid release manifest".to_owned())?;
    let version = root
        .get("version")
        .and_then(Json::as_str)
        .map(str::trim)
        .ok_or_else(|| "Missing version in release manifest".to_owned())?;
    if parse_semver(version).is_none() {
        return Err("Invalid version in release manifest".to_owned());
    }
    if !is_newer(version, current_version) {
        return Ok(None);
    }
    let tag = root
        .get("tag")
        .and_then(Json::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(|| format!("v{version}"), str::to_owned);
    let patch = root
        .get("patch")
        .and_then(Json::as_str)
        .map(str::trim)
        .unwrap_or("")
        .to_owned();
    let release_url = root
        .get("releaseUrl")
        .and_then(Json::as_str)
        .and_then(validate_release_url)
        .unwrap_or_else(|| RELEASES_PAGE_URL.to_owned());

    let mut download_url = None;
    let mut asset_name = None;
    let mut sha256 = None;
    let mut size_bytes = None;

    if let Some(assets) = root.get("assets") {
        for key in keys {
            let Some(entry) = assets.get(key) else {
                continue;
            };
            let url = entry.get("url").and_then(Json::as_str);
            let name = entry.get("name").and_then(Json::as_str);
            let hash = entry.get("sha256").and_then(Json::as_str);
            if let (Some(u), Some(n), Some(h)) = (
                url.and_then(validate_release_url),
                name.and_then(sanitize_asset_name),
                hash.and_then(validate_sha256_hex),
            ) {
                download_url = Some(u);
                asset_name = Some(n);
                sha256 = Some(h);
                size_bytes = entry.get("size").and_then(Json::as_u64);
                break;
            }
        }
    }

    Ok(Some(ReleaseUpdate {
        version: version.to_owned(),
        tag,
        patch,
        release_url,
        download_url,
        asset_name,
        sha256,
        size_bytes,
    }))
}

fn curl_command() -> Command {
    let bin = if cfg!(windows) { "curl.exe" } else { "curl" };
    #[allow(unused_mut)]
    let mut cmd = Command::new(bin);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

pub fn check_latest() -> UpdateStatus {
    let max_size = MAX_MANIFEST_BYTES.to_string();
    let user_agent = format!("Chercio/{CURRENT_VERSION}");
    let output = match curl_command()
        .args([
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            "=https",
            "--tlsv1.2",
            "--max-redirs",
            "5",
            "--connect-timeout",
            "4",
            "--max-time",
            "8",
            "--max-filesize",
            &max_size,
            "-H",
            "Accept: application/json",
            "-H",
            &format!("User-Agent: {user_agent}"),
            "--write-out",
            "\n%{http_code}",
            MANIFEST_URL,
        ])
        .output()
    {
        Ok(out) => out,
        Err(err) => return UpdateStatus::Error(format!("Could not check updates: {err}")),
    };
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let msg = stderr.trim();
        return UpdateStatus::Error(if msg.is_empty() {
            "Could not reach GitHub Releases".to_owned()
        } else {
            msg.to_owned()
        });
    }
    let Ok(text) = String::from_utf8(output.stdout) else {
        return UpdateStatus::Error("Invalid response encoding".to_owned());
    };
    let Some((body, code_str)) = text.rsplit_once('\n') else {
        return UpdateStatus::Error("Incomplete update response".to_owned());
    };
    let Ok(status) = code_str.trim().parse::<u16>() else {
        return UpdateStatus::Error("Invalid HTTP status from update server".to_owned());
    };
    if status == 404 {
        return UpdateStatus::UpToDate;
    }
    if status != 200 {
        return UpdateStatus::Error(format!("Update server returned HTTP {status}"));
    }
    match parse_manifest(body, CURRENT_VERSION) {
        Ok(Some(update)) => UpdateStatus::Available(update),
        Ok(None) => UpdateStatus::UpToDate,
        Err(err) => UpdateStatus::Error(err),
    }
}

pub fn updates_dir() -> Option<PathBuf> {
    Some(std::env::home_dir()?.join(".chercio").join("updates"))
}

pub fn verify_file_sha256(path: &Path, expected_hex: &str) -> Result<(), String> {
    let expected = validate_sha256_hex(expected_hex)
        .ok_or_else(|| "Invalid SHA-256 checksum in manifest".to_owned())?;
    let mut file = File::open(path).map_err(|e| format!("Failed to read download: {e}"))?;
    let len = file
        .metadata()
        .map_err(|e| format!("Failed to inspect download: {e}"))?
        .len();
    if len == 0 || len > MAX_INSTALLER_BYTES {
        return Err("Downloaded file size is outside expected limits".to_owned());
    }
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; HASH_CHUNK_BYTES];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Failed to hash download: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let mut actual = String::with_capacity(64);
    for byte in hasher.finalize() {
        let _ = write!(&mut actual, "{byte:02x}");
    }
    if actual != expected {
        return Err("Checksum verification failed — download removed".to_owned());
    }
    Ok(())
}

pub fn download_and_verify(update: &ReleaseUpdate) -> Result<PathBuf, String> {
    let (Some(raw_url), Some(raw_name), Some(raw_sha)) = (
        update.download_url.as_deref(),
        update.asset_name.as_deref(),
        update.sha256.as_deref(),
    ) else {
        return Err("No verified installer available for this platform".to_owned());
    };
    let url = validate_release_url(raw_url)
        .ok_or_else(|| "Untrusted download URL in manifest".to_owned())?;
    let name =
        sanitize_asset_name(raw_name).ok_or_else(|| "Invalid installer filename".to_owned())?;
    let sha = validate_sha256_hex(raw_sha)
        .ok_or_else(|| "Invalid SHA-256 checksum in manifest".to_owned())?;

    let dir = updates_dir().ok_or_else(|| "Could not locate updates directory".to_owned())?;
    fs::create_dir_all(&dir).map_err(|e| format!("Could not create updates directory: {e}"))?;

    let final_path = dir.join(&name);
    if final_path.exists() && verify_file_sha256(&final_path, &sha).is_ok() {
        return Ok(final_path);
    }

    let part_path = dir.join(format!("{name}.part"));
    let _ = fs::remove_file(&part_path);
    let max_size = MAX_INSTALLER_BYTES.to_string();
    let part_arg = part_path.to_string_lossy().into_owned();
    let user_agent = format!("Chercio/{CURRENT_VERSION}");

    let output = curl_command()
        .args([
            "--silent",
            "--show-error",
            "--fail",
            "--location",
            "--proto",
            "=https",
            "--tlsv1.2",
            "--max-redirs",
            "5",
            "--connect-timeout",
            "8",
            "--max-time",
            "180",
            "--max-filesize",
            &max_size,
            "-H",
            &format!("User-Agent: {user_agent}"),
            "--output",
            &part_arg,
            &url,
        ])
        .output()
        .map_err(|e| {
            let _ = fs::remove_file(&part_path);
            format!("Download failed to start: {e}")
        })?;

    if !output.status.success() {
        let _ = fs::remove_file(&part_path);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let msg = stderr.trim();
        return Err(if msg.is_empty() {
            "Download failed".to_owned()
        } else {
            format!("Download failed: {msg}")
        });
    }

    if let Err(err) = verify_file_sha256(&part_path, &sha) {
        let _ = fs::remove_file(&part_path);
        return Err(err);
    }

    #[cfg(windows)]
    if final_path.exists() {
        let _ = fs::remove_file(&final_path);
    }
    fs::rename(&part_path, &final_path).map_err(|e| {
        let _ = fs::remove_file(&part_path);
        format!("Could not finalize installer: {e}")
    })?;
    Ok(final_path)
}

pub fn open_installer(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err("Installer file no longer exists".to_owned());
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Could not open installer: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        Command::new("cmd")
            .args(["/C", "start", ""])
            .arg(path)
            .creation_flags(0x0800_0000)
            .spawn()
            .map_err(|e| format!("Could not open installer: {e}"))?;
        Ok(())
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("Could not open installer: {e}"))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_SHA_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const SAMPLE_SHA_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const SAMPLE_SHA_C: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

    fn sample_manifest() -> String {
        format!(
            r#"{{
  "schema": 1,
  "tag": "v0.3.2",
  "version": "0.3.2",
  "patch": "16.24.1",
  "releaseUrl": "https://github.com/deaduchiha/chercio/releases/tag/v0.3.2",
  "assets": {{
    "macosArm64Dmg": {{
      "name": "Chercio-0.3.2-macos-arm64.dmg",
      "url": "https://github.com/deaduchiha/chercio/releases/download/v0.3.2/Chercio-0.3.2-macos-arm64.dmg",
      "size": 18400000,
      "sha256": "{SAMPLE_SHA_A}"
    }},
    "macosX64Dmg": {{
      "name": "Chercio-0.3.2-macos-x64.dmg",
      "url": "https://github.com/deaduchiha/chercio/releases/download/v0.3.2/Chercio-0.3.2-macos-x64.dmg",
      "size": 19100000,
      "sha256": "{SAMPLE_SHA_B}"
    }},
    "windowsSetup": {{
      "name": "Chercio-0.3.2-windows-x64-setup.exe",
      "url": "https://github.com/deaduchiha/chercio/releases/download/v0.3.2/Chercio-0.3.2-windows-x64-setup.exe",
      "size": 15200000,
      "sha256": "{SAMPLE_SHA_C}"
    }}
  }}
}}"#
        )
    }

    #[test]
    fn semver_parsing_and_comparison() {
        assert_eq!(parse_semver("0.3.1"), Some((0, 3, 1)));
        assert_eq!(parse_semver("v0.3.2"), Some((0, 3, 2)));
        assert_eq!(parse_semver(" V1.12.0 "), Some((1, 12, 0)));
        assert_eq!(parse_semver("0.3"), None);
        assert_eq!(parse_semver("0.3.1.4"), None);
        assert_eq!(parse_semver("0.3.1-beta"), None);
        assert_eq!(parse_semver("abc"), None);

        assert!(is_newer("0.3.2", "0.3.1"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(is_newer("1.0.0", "0.99.99"));
        assert!(!is_newer("v0.3.1", "0.3.1"));
        assert!(!is_newer("0.3.0", "0.3.1"));
        assert!(!is_newer("bad", "0.3.1"));
    }

    #[test]
    fn manifest_parses_newer_and_selects_platform_asset() {
        let body = sample_manifest();

        let arm = parse_manifest_for_keys(&body, "0.3.1", &["macosArm64Dmg", "macosArm64Zip"])
            .unwrap()
            .expect("expected update");
        assert_eq!(arm.version, "0.3.2");
        assert_eq!(arm.tag, "v0.3.2");
        assert_eq!(arm.patch, "16.24.1");
        assert_eq!(
            arm.asset_name.as_deref(),
            Some("Chercio-0.3.2-macos-arm64.dmg")
        );
        assert_eq!(arm.sha256.as_deref(), Some(SAMPLE_SHA_A));
        assert_eq!(arm.size_bytes, Some(18_400_000));

        let x64 = parse_manifest_for_keys(&body, "0.3.1", &["macosX64Dmg", "macosX64Zip"])
            .unwrap()
            .expect("expected update");
        assert_eq!(
            x64.asset_name.as_deref(),
            Some("Chercio-0.3.2-macos-x64.dmg")
        );
        assert_eq!(x64.sha256.as_deref(), Some(SAMPLE_SHA_B));

        let win = parse_manifest_for_keys(&body, "0.3.1", &["windowsSetup", "windowsZip"])
            .unwrap()
            .expect("expected update");
        assert_eq!(
            win.asset_name.as_deref(),
            Some("Chercio-0.3.2-windows-x64-setup.exe")
        );
        assert_eq!(win.sha256.as_deref(), Some(SAMPLE_SHA_C));
    }

    #[test]
    fn manifest_returns_none_when_up_to_date_or_older() {
        let body = sample_manifest();
        assert_eq!(parse_manifest(&body, "0.3.2").unwrap(), None);
        assert_eq!(parse_manifest(&body, "0.4.0").unwrap(), None);
    }

    #[test]
    fn manifest_rejects_untrusted_urls_and_bad_sha256() {
        let bad = r#"{
  "version": "0.9.0",
  "releaseUrl": "https://evil.example/chercio",
  "assets": {
    "httpOnly": {
      "name": "ok.dmg",
      "url": "http://github.com/deaduchiha/chercio/releases/download/v0.9.0/ok.dmg",
      "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    },
    "evilDomain": {
      "name": "ok.dmg",
      "url": "https://evil.example/releases/download/v0.9.0/ok.dmg",
      "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    },
    "traversal": {
      "name": "../bad.dmg",
      "url": "https://github.com/deaduchiha/chercio/releases/download/v0.9.0/bad.dmg",
      "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    },
    "shortSha": {
      "name": "ok.dmg",
      "url": "https://github.com/deaduchiha/chercio/releases/download/v0.9.0/ok.dmg",
      "sha256": "abcd1234"
    }
  }
}"#;
        let update = parse_manifest_for_keys(
            bad,
            "0.3.1",
            &["httpOnly", "evilDomain", "traversal", "shortSha"],
        )
        .unwrap()
        .expect("should still report version with safe fallback releaseUrl");
        assert_eq!(update.release_url, RELEASES_PAGE_URL);
        assert_eq!(update.download_url, None);
        assert_eq!(update.asset_name, None);
        assert_eq!(update.sha256, None);
    }

    #[test]
    fn verify_file_sha256_accepts_match_and_rejects_mismatch() {
        let path =
            std::env::temp_dir().join(format!("chercio-updater-test-{}.bin", std::process::id()));
        let payload = b"chercio-release-check";
        fs::write(&path, payload).expect("write temp file");
        let mut expected = String::with_capacity(64);
        for byte in Sha256::digest(payload) {
            let _ = write!(&mut expected, "{byte:02x}");
        }
        assert!(verify_file_sha256(&path, &expected).is_ok());
        assert!(verify_file_sha256(&path, &expected.to_ascii_uppercase()).is_ok());
        assert!(verify_file_sha256(&path, SAMPLE_SHA_A).is_err());
        let _ = fs::remove_file(&path);
    }
}
