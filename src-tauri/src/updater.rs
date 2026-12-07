use crate::models::{UpdateAsset, UpdateCheck};
use crate::paths;
use base64::Engine;
use reqwest::blocking::Client;
use reqwest::header::{ACCEPT, USER_AGENT};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

const OWNER: &str = "AmantesNihilo";
const REPO: &str = "zapret-universal-interface";
const LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/AmantesNihilo/zapret-universal-interface/releases/latest";
const RELEASES_URL: &str = "https://github.com/AmantesNihilo/zapret-universal-interface/releases";
const DOWNLOAD_URL_PREFIX: &str =
    "https://github.com/AmantesNihilo/zapret-universal-interface/releases/download/";

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: String,
    published_at: Option<String>,
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
    digest: Option<String>,
}

pub fn check() -> Result<UpdateCheck, String> {
    let release = fetch_latest_release()?;
    Ok(build_update_check(release))
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgress {
    pub phase: &'static str,
    pub downloaded: u64,
    pub total: u64,
}

pub struct PreparedUpdate {
    directory: PathBuf,
    artifact: PathBuf,
    portable: bool,
    digest: String,
}

impl Drop for PreparedUpdate {
    fn drop(&mut self) {
        if !self.directory.as_os_str().is_empty() {
            let _ = std::fs::remove_dir_all(&self.directory);
        }
    }
}

pub fn prepare_update(mut progress: impl FnMut(UpdateProgress)) -> Result<PreparedUpdate, String> {
    let update = check()?;
    if !update.can_install {
        return Err("No verified update package is available.".into());
    }
    let portable = update.distribution == "portable";
    let asset = if portable {
        update.portable_asset
    } else {
        update.installer_asset
    }
    .ok_or("Update package is missing")?;
    let digest = asset
        .digest
        .as_deref()
        .and_then(sha256_digest)
        .ok_or("Update SHA-256 is missing")?;
    validate_download_url(&asset.download_url)?;
    const MAX_DOWNLOAD: u64 = 512 * 1024 * 1024;
    if !(1..=MAX_DOWNLOAD).contains(&asset.size) {
        return Err("Invalid update package size".into());
    }

    // Use the same volume as the application so portable updates can rename files for rollback.
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let parent = exe.parent().ok_or("Application directory is missing")?;
    let stage_root = if portable {
        parent.join("data").join("updates")
    } else {
        paths::data_dir().join("updates")
    };
    std::fs::create_dir_all(&stage_root).map_err(|error| error.to_string())?;
    let directory = stage_root.join(format!("update-{:016x}", rand::random::<u64>()));
    std::fs::create_dir(&directory).map_err(|error| error.to_string())?;
    let artifact = directory.join(if portable { "package.zip" } else { "setup.exe" });
    let prepared = PreparedUpdate {
        directory,
        artifact,
        portable,
        digest: digest.to_owned(),
    };

    progress(UpdateProgress {
        phase: "downloading",
        downloaded: 0,
        total: asset.size,
    });
    let client = http_client(Duration::from_secs(180))?;
    let mut response = client
        .get(&asset.download_url)
        .header(USER_AGENT, user_agent())
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .map_err(|error| error.to_string())?;
    let mut file = File::create(&prepared.artifact).map_err(|error| error.to_string())?;
    let mut hash = Sha256::new();
    let mut written = 0;
    let mut buffer = [0u8; 32 * 1024];
    let mut last_event = std::time::Instant::now();
    loop {
        let read = response
            .read(&mut buffer)
            .map_err(|error| error.to_string())?;
        if read == 0 {
            break;
        }
        written += read as u64;
        if written > asset.size {
            return Err("Update package is larger than expected".into());
        }
        file.write_all(&buffer[..read])
            .map_err(|error| error.to_string())?;
        hash.update(&buffer[..read]);
        if last_event.elapsed() >= Duration::from_millis(80) {
            progress(UpdateProgress {
                phase: "downloading",
                downloaded: written,
                total: asset.size,
            });
            last_event = std::time::Instant::now();
        }
    }
    progress(UpdateProgress {
        phase: "verifying",
        downloaded: written,
        total: asset.size,
    });
    let actual = hex::encode(hash.finalize());
    if written != asset.size || !actual.eq_ignore_ascii_case(digest) {
        return Err("Update integrity check failed (SHA-256 or size)".into());
    }
    file.sync_all().map_err(|error| error.to_string())?;
    Ok(prepared)
}

fn sha256_digest(value: &str) -> Option<&str> {
    let hex = value.strip_prefix("sha256:")?;
    (hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit())).then_some(hex)
}

pub fn launch_helper(
    mut prepared: PreparedUpdate,
    language: &str,
    theme: &str,
) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let powershell = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .ok_or("Windows directory is missing")?
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let script: Vec<u8> = include_str!("update-helper.ps1")
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let script = base64::engine::general_purpose::STANDARD.encode(script);
    let mut helper = Command::new(powershell)
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-STA",
            "-EncodedCommand",
        ])
        .arg(script)
        .env("ZUI_UPDATE_PARENT", std::process::id().to_string())
        .env("ZUI_UPDATE_EXE", exe)
        .env("ZUI_UPDATE_PACKAGE", &prepared.artifact)
        .env(
            "ZUI_UPDATE_MODE",
            if prepared.portable {
                "portable"
            } else {
                "installed"
            },
        )
        .env("ZUI_UPDATE_DIGEST", &prepared.digest)
        .env(
            "ZUI_UPDATE_LANG",
            if language == "ru" { "ru" } else { "en" },
        )
        .env("ZUI_UPDATE_THEME", theme)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(0x08000000)
        .spawn()
        .map_err(|error| error.to_string())?;
    let ready = prepared.directory.join("helper-ready.flag");
    let deadline = std::time::Instant::now() + Duration::from_secs(12);
    loop {
        if let Some(status) = helper.try_wait().map_err(|error| error.to_string())? {
            return Err(format!("Update helper closed unexpectedly ({status})"));
        }
        if ready.is_file() {
            break;
        }
        if std::time::Instant::now() >= deadline {
            let _ = helper.kill();
            let _ = helper.wait();
            return Err("The update window did not start".into());
        }
        std::thread::sleep(Duration::from_millis(60));
    }
    prepared.directory.clear();
    Ok(())
}

pub fn report_ready() {
    let path = std::env::var_os("ZUI_UPDATE_READY_PATH");
    let token = std::env::var("ZUI_UPDATE_READY_TOKEN");
    std::env::remove_var("ZUI_UPDATE_READY_PATH");
    std::env::remove_var("ZUI_UPDATE_READY_TOKEN");
    if let (Some(path), Ok(token)) = (path, token) {
        let _ = std::fs::write(path, token);
    }
}

pub fn is_allowed_release_url(url: &str) -> bool {
    url == RELEASES_URL
        || url.starts_with(&format!("{RELEASES_URL}/"))
        || url.starts_with(DOWNLOAD_URL_PREFIX)
}

fn fetch_latest_release() -> Result<GithubRelease, String> {
    let client = http_client(Duration::from_secs(15))?;
    let text = client
        .get(LATEST_RELEASE_URL)
        .header(USER_AGENT, user_agent())
        .header(ACCEPT, "application/vnd.github+json")
        .send()
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .text()
        .map_err(|error| error.to_string())?;

    serde_json::from_str(&text).map_err(|error| error.to_string())
}

fn build_update_check(release: GithubRelease) -> UpdateCheck {
    let current_version = env!("CARGO_PKG_VERSION").to_string();
    let latest_version = clean_version(&release.tag_name);
    let installer_asset = pick_installer_asset(&release.assets);
    let portable_asset = pick_portable_asset(&release.assets);
    let distribution = paths::distribution_mode().to_string();
    let update_available = is_newer_version(&latest_version, &current_version);
    let can_install = update_available
        && match distribution.as_str() {
            "installed" => installer_asset.as_ref().is_some_and(|asset| {
                asset.kind == "setup" && asset.digest.as_deref().and_then(sha256_digest).is_some()
            }),
            "portable" => portable_asset.as_ref().is_some_and(|asset| {
                asset.name.to_ascii_lowercase().ends_with(".zip")
                    && asset.digest.as_deref().and_then(sha256_digest).is_some()
            }),
            _ => false,
        };

    UpdateCheck {
        update_available,
        current_version,
        latest_version: Some(latest_version),
        release_name: release.name,
        release_notes: release.body.map(trim_release_notes),
        release_url: Some(release.html_url),
        published_at: release.published_at,
        distribution,
        can_install,
        installer_asset,
        portable_asset,
    }
}

fn pick_installer_asset(assets: &[GithubAsset]) -> Option<UpdateAsset> {
    assets
        .iter()
        .filter(|asset| {
            let name = asset.name.to_ascii_lowercase();
            name.ends_with(".exe")
                && name.contains("setup")
                && (name.contains("zui") || name.contains("z2"))
        })
        .max_by_key(|asset| score_installer_name(&asset.name))
        .or_else(|| {
            assets
                .iter()
                .find(|asset| asset.name.to_ascii_lowercase().ends_with(".msi"))
        })
        .map(to_update_asset)
}

fn pick_portable_asset(assets: &[GithubAsset]) -> Option<UpdateAsset> {
    assets
        .iter()
        .find(|asset| {
            let name = asset.name.to_ascii_lowercase();
            name.contains("portable") && (name.ends_with(".zip") || name.ends_with(".7z"))
        })
        .map(to_update_asset)
}

fn score_installer_name(name: &str) -> u8 {
    let lower = name.to_ascii_lowercase();
    let mut score = 0;
    if lower.contains("zui") {
        score += 4;
    }
    if lower.contains("x64") {
        score += 2;
    }
    if lower.ends_with("-setup.exe") || lower.contains("setup") {
        score += 2;
    }
    score
}

fn to_update_asset(asset: &GithubAsset) -> UpdateAsset {
    let lower = asset.name.to_ascii_lowercase();
    let kind = if lower.ends_with(".msi") {
        "msi"
    } else if lower.contains("portable") {
        "portable"
    } else {
        "setup"
    };

    UpdateAsset {
        digest: asset.digest.clone(),
        name: asset.name.clone(),
        download_url: asset.browser_download_url.clone(),
        size: asset.size,
        kind: kind.into(),
    }
}

fn clean_version(tag: &str) -> String {
    tag.trim()
        .trim_start_matches('v')
        .trim_start_matches('V')
        .trim()
        .to_string()
}

fn is_newer_version(latest: &str, current: &str) -> bool {
    if let (Ok(latest), Ok(current)) = (
        semver::Version::parse(&clean_version(latest)),
        semver::Version::parse(&clean_version(current)),
    ) {
        return latest.cmp_precedence(&current).is_gt();
    }
    let latest_parts = parse_version_parts(latest);
    let current_parts = parse_version_parts(current);
    match (latest_parts, current_parts) {
        (Some(latest_parts), Some(current_parts)) => latest_parts > current_parts,
        _ => latest != current,
    }
}

fn parse_version_parts(value: &str) -> Option<Vec<u64>> {
    let raw = value
        .split(['-', '+'])
        .next()
        .unwrap_or(value)
        .trim()
        .trim_start_matches('v')
        .trim_start_matches('V');
    let normalized = raw
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
        .collect::<String>();
    let normalized = normalized.trim_matches('.');
    if normalized.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    for part in normalized.split('.') {
        parts.push(part.parse::<u64>().ok()?);
    }
    while parts.len() < 3 {
        parts.push(0);
    }
    Some(parts)
}

fn trim_release_notes(value: String) -> String {
    const LIMIT: usize = 2200;
    let trimmed = value.trim();
    if trimmed.chars().count() <= LIMIT {
        return trimmed.to_string();
    }
    let mut result: String = trimmed.chars().take(LIMIT).collect();
    result.push_str("...");
    result
}

fn validate_download_url(url: &str) -> Result<(), String> {
    if url.starts_with(DOWNLOAD_URL_PREFIX) {
        Ok(())
    } else {
        Err("Update asset URL is not allowed.".into())
    }
}

fn http_client(timeout: Duration) -> Result<Client, String> {
    Client::builder()
        .timeout(timeout)
        .build()
        .map_err(|error| error.to_string())
}

fn user_agent() -> String {
    format!("ZUI/{} ({OWNER}/{REPO})", env!("CARGO_PKG_VERSION"))
}

#[cfg(windows)]
trait CommandExtHidden {
    fn creation_flags(&mut self, flags: u32) -> &mut Self;
}

#[cfg(windows)]
impl CommandExtHidden for Command {
    fn creation_flags(&mut self, flags: u32) -> &mut Self {
        use std::os::windows::process::CommandExt;
        CommandExt::creation_flags(self, flags);
        self
    }
}

#[cfg(not(windows))]
trait CommandExtHidden {
    fn creation_flags(&mut self, _flags: u32) -> &mut Self;
}

#[cfg(not(windows))]
impl CommandExtHidden for Command {
    fn creation_flags(&mut self, _flags: u32) -> &mut Self {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::is_newer_version;

    #[test]
    fn compares_standard_versions() {
        assert!(is_newer_version("2.0.1", "2.0.0"));
        assert!(is_newer_version("v2.1.0", "2.0.9"));
        assert!(!is_newer_version("2.0.0", "2.0.0"));
        assert!(!is_newer_version("1.9.9", "2.0.0"));
    }

    #[test]
    fn upgrades_release_candidates_to_stable() {
        assert!(is_newer_version("v2.3.0", "2.3.0-rc.2"));
        assert!(is_newer_version("2.3.0-rc.10", "2.3.0-rc.2"));
        assert!(!is_newer_version("2.3.0-rc.2", "2.3.0"));
        assert!(!is_newer_version("2.3.0+another-build", "2.3.0"));
    }

    #[test]
    fn ignores_release_suffixes_for_ordering() {
        assert!(!is_newer_version("v1.5.0_hotfix", "2.0.0"));
        assert!(is_newer_version("v2.0.1_hotfix", "2.0.0"));
    }
}
