//! GitHub release update checker over minimal HTTPS (`native-tls`), no heavy HTTP crate needed.

use crate::core::service::{ForgetagService, UpdateTarget};
use native_tls::TlsConnector;
use serde::Deserialize;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

pub const UPDATE_REPO: &str = "noirlang/forgetag";
pub const UPDATE_REPO_URL: &str = "https://github.com/noirlang/forgetag";
pub const CREATOR_URL: &str = "https://github.com/noirlang";

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    Latest {
        version: String,
    },
    Available {
        version: String,
        url: String,
        asset_name: Option<String>,
    },
    Error(String),
}

#[derive(Debug, Deserialize)]
struct GitHubReleaseAsset {
    name: Option<String>,
    browser_download_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: Option<String>,
    html_url: Option<String>,
    assets: Option<Vec<GitHubReleaseAsset>>,
}

#[derive(Debug, Deserialize)]
struct GitHubTag {
    name: Option<String>,
}

fn normalize_version(version: &str) -> String {
    let trimmed = version.trim();
    let stripped = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    stripped
        .split(['+', '-'])
        .next()
        .unwrap_or(stripped)
        .to_string()
}

pub fn compare_versions(left: &str, right: &str) -> std::cmp::Ordering {
    let parse = |v: &str| -> Vec<u64> {
        normalize_version(v)
            .split('.')
            .map(|part| part.parse::<u64>().unwrap_or(0))
            .collect()
    };
    let lp = parse(left);
    let rp = parse(right);
    let len = lp.len().max(rp.len());
    for i in 0..len {
        let l = lp.get(i).copied().unwrap_or(0);
        let r = rp.get(i).copied().unwrap_or(0);
        match l.cmp(&r) {
            std::cmp::Ordering::Equal => continue,
            ord => return ord,
        }
    }
    std::cmp::Ordering::Equal
}

fn deb_arch(arch: &str) -> &str {
    match arch {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        other => other,
    }
}

fn windows_arch(arch: &str) -> &str {
    match arch {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    }
}

fn release_asset_names(version: &str, target: &UpdateTarget) -> Vec<String> {
    let clean = normalize_version(version);
    match target.os.as_str() {
        "windows" => {
            let arch = windows_arch(&target.arch);
            vec![
                "forgetag.msi".to_string(),
                format!("forgetag_{clean}_{arch}_en-US.msi"),
                format!("forgetag_{clean}_{arch}.msi"),
                format!("forgetag-{clean}-{arch}.msi"),
                format!("forgetag-{clean}.msi"),
                format!("forgetag-windows-{arch}.zip"),
            ]
        }
        "linux" => {
            let compact = "forgetag.appimage".to_string();
            let app_image = format!("forgetag_{clean}_{}.AppImage", deb_arch(&target.arch));
            let deb = format!("forgetag_{clean}_{}.deb", deb_arch(&target.arch));
            let rpm = format!("forgetag-{clean}-1.{}.rpm", target.arch);
            match target.package_kind.as_str() {
                "deb" => vec![deb, compact, app_image, rpm],
                "rpm" => vec![rpm, compact, app_image, deb],
                _ => vec![compact, app_image, deb, rpm],
            }
        }
        "macos" => vec!["forgetag.dmg".to_string(), format!("forgetag_{clean}.dmg")],
        _ => Vec::new(),
    }
}

fn pick_release_asset<'a>(
    assets: &'a [GitHubReleaseAsset],
    version: &str,
    target: &UpdateTarget,
) -> Option<&'a GitHubReleaseAsset> {
    let names: Vec<String> = release_asset_names(version, target)
        .into_iter()
        .map(|n| n.to_ascii_lowercase())
        .collect();
    if let Some(exact) = assets.iter().find(|asset| {
        asset
            .name
            .as_deref()
            .is_some_and(|name| names.contains(&name.to_ascii_lowercase()))
    }) {
        return Some(exact);
    }

    let has_ext = |ext: &str| {
        let suffix = format!(".{}", ext.to_ascii_lowercase());
        assets.iter().find(|asset| {
            asset
                .name
                .as_deref()
                .is_some_and(|n| n.to_ascii_lowercase().ends_with(&suffix))
        })
    };

    if !target.extension.is_empty() {
        if let Some(found) = has_ext(&target.extension) {
            return Some(found);
        }
    }
    if target.os != "linux" {
        return None;
    }

    has_ext("appimage")
        .or_else(|| has_ext("deb"))
        .or_else(|| has_ext("rpm"))
}

fn https_get_json(host: &str, path: &str) -> Result<(u16, String), String> {
    let stream = TcpStream::connect((host, 443)).map_err(|e| e.to_string())?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(12)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(12)));
    let connector = TlsConnector::new().map_err(|e| e.to_string())?;
    let mut tls = connector.connect(host, stream).map_err(|e| e.to_string())?;

    let req = format!(
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: forgetag/{}\r\nAccept: application/vnd.github+json\r\nConnection: close\r\n\r\n",
        env!("CARGO_PKG_VERSION")
    );
    tls.write_all(req.as_bytes()).map_err(|e| e.to_string())?;

    let mut raw = Vec::new();
    tls.read_to_end(&mut raw).map_err(|e| e.to_string())?;

    let header_end = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "Invalid HTTP response".to_string())?;
    let headers = String::from_utf8_lossy(&raw[..header_end]);
    let status = headers
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| "Invalid HTTP status".to_string())?;
    let body_bytes = &raw[header_end + 4..];

    let is_chunked = headers.lines().any(|l| {
        l.to_ascii_lowercase().starts_with("transfer-encoding:")
            && l.to_ascii_lowercase().contains("chunked")
    });

    let decoded = if is_chunked {
        decode_chunked(body_bytes)?
    } else {
        body_bytes.to_vec()
    };

    let body = String::from_utf8(decoded).map_err(|e| e.to_string())?;
    Ok((status, body))
}

fn decode_chunked(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut pos = 0;
    let mut out = Vec::new();
    while pos < bytes.len() {
        let Some(rel) = bytes[pos..].windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let line = std::str::from_utf8(&bytes[pos..pos + rel]).map_err(|e| e.to_string())?;
        let hex = line.split(';').next().unwrap_or("").trim();
        let len = usize::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
        pos += rel + 2;
        if len == 0 {
            break;
        }
        if pos + len > bytes.len() {
            return Err("Truncated chunked response".to_string());
        }
        out.extend_from_slice(&bytes[pos..pos + len]);
        pos += len + 2;
    }
    Ok(out)
}

pub fn check_for_update(current_version: &str) -> Result<UpdateStatus, String> {
    let target = ForgetagService::update_target();
    let (status, body) = https_get_json(
        "api.github.com",
        &format!("/repos/{UPDATE_REPO}/releases/latest"),
    )?;

    let (latest_version, latest_url, assets) = if (200..300).contains(&status) {
        let release: GitHubRelease = serde_json::from_str(&body).map_err(|e| e.to_string())?;
        (
            release.tag_name.unwrap_or_default(),
            release
                .html_url
                .unwrap_or_else(|| UPDATE_REPO_URL.to_string()),
            release.assets.unwrap_or_default(),
        )
    } else {
        let (tag_status, tag_body) = https_get_json(
            "api.github.com",
            &format!("/repos/{UPDATE_REPO}/tags?per_page=1"),
        )?;
        if !(200..300).contains(&tag_status) {
            return Err("GitHub update check failed.".to_string());
        }
        let tags: Vec<GitHubTag> = serde_json::from_str(&tag_body).map_err(|e| e.to_string())?;
        let version = tags
            .into_iter()
            .next()
            .and_then(|t| t.name)
            .unwrap_or_default();
        let url = if version.is_empty() {
            UPDATE_REPO_URL.to_string()
        } else {
            format!("{UPDATE_REPO_URL}/releases/tag/{version}")
        };
        (version, url, Vec::new())
    };

    if latest_version.is_empty() {
        return Err("No release or tag found.".to_string());
    }

    if compare_versions(&latest_version, current_version) == std::cmp::Ordering::Greater {
        let asset = pick_release_asset(&assets, &latest_version, &target);
        Ok(UpdateStatus::Available {
            version: latest_version,
            url: asset
                .and_then(|a| a.browser_download_url.clone())
                .unwrap_or(latest_url),
            asset_name: asset.and_then(|a| a.name.clone()),
        })
    } else {
        Ok(UpdateStatus::Latest {
            version: latest_version,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_strings() {
        assert_eq!(
            compare_versions("v0.0.5", "0.0.4"),
            std::cmp::Ordering::Greater
        );
        assert_eq!(
            compare_versions("0.0.4", "v0.0.4"),
            std::cmp::Ordering::Equal
        );
        assert_eq!(compare_versions("0.0.3", "0.0.4"), std::cmp::Ordering::Less);
    }
}
