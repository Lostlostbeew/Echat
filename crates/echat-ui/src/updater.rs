use futures::io::AsyncReadExt as _;
use gpui_kit::http_client::{AsyncBody, HttpClient};
use semver::Version;
use serde_json::Value;
use std::sync::Arc;

const LATEST_RELEASE_URL: &str = "https://api.github.com/repos/Lostlostbeew/Echat/releases/latest";

pub enum UpdateCheck {
    UpToDate {
        version: String,
    },
    Available {
        version: String,
        download_url: String,
    },
}

pub async fn check_for_update(client: Arc<dyn HttpClient>) -> Result<UpdateCheck, String> {
    let request = gpui_kit::http_client::Request::builder()
        .uri(LATEST_RELEASE_URL)
        .header("User-Agent", "Echat-Updater")
        .header("Accept", "application/vnd.github+json")
        .body(AsyncBody::empty())
        .map_err(|error| format!("Tidak dapat menyiapkan permintaan GitHub: {error}"))?;
    let response = client
        .send(request)
        .await
        .map_err(|error| format!("Tidak dapat menghubungi GitHub: {error}"))?;

    if !response.status().is_success() {
        return Err(format!(
            "GitHub membalas dengan status HTTP {}.",
            response.status()
        ));
    }

    let mut body = response.into_body();
    let mut bytes = Vec::new();
    body.read_to_end(&mut bytes)
        .await
        .map_err(|error| format!("Gagal membaca data versi dari GitHub: {error}"))?;

    let release: Value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("Respons versi dari GitHub tidak valid: {error}"))?;
    let tag = release["tag_name"]
        .as_str()
        .ok_or_else(|| "Rilis terbaru tidak memiliki tag versi.".to_string())?;
    let latest = parse_version(tag)?;
    let current = parse_version(env!("CARGO_PKG_VERSION"))?;

    if latest <= current {
        return Ok(UpdateCheck::UpToDate {
            version: latest.to_string(),
        });
    }

    let expected_asset = platform_asset_name()?;
    let assets = release["assets"]
        .as_array()
        .ok_or_else(|| "Rilis terbaru tidak mencantumkan paket unduhan.".to_string())?;
    let download_url = select_download_url(assets, expected_asset)?;

    Ok(UpdateCheck::Available {
        version: latest.to_string(),
        download_url: download_url.to_string(),
    })
}

fn parse_version(tag: &str) -> Result<Version, String> {
    let version = tag.strip_prefix('v').unwrap_or(tag);
    Version::parse(version).map_err(|error| format!("Tag versi `{tag}` tidak valid: {error}"))
}

fn select_download_url(assets: &[Value], expected_asset: &str) -> Result<String, String> {
    assets
        .iter()
        .find(|asset| asset["name"].as_str() == Some(expected_asset))
        .and_then(|asset| asset["browser_download_url"].as_str())
        .map(str::to_string)
        .ok_or_else(|| format!("Paket {expected_asset} belum tersedia di rilis terbaru."))
}

fn platform_asset_name() -> Result<&'static str, String> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        return Ok("echat-linux-x86_64.tar.gz");
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        return Ok("echat-linux-aarch64.tar.gz");
    }
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        return Ok("echat-windows-x86_64.zip");
    }
    #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
    {
        return Ok("echat-windows-aarch64.zip");
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        return Ok("echat-macos-x86_64.tar.gz");
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        return Ok("echat-macos-aarch64.tar.gz");
    }
    #[allow(unreachable_code)]
    Err(format!(
        "Pembaruan otomatis belum menyediakan paket untuk {}-{}.",
        std::env::consts::OS,
        std::env::consts::ARCH
    ))
}

#[cfg(test)]
mod tests {
    use super::{parse_version, select_download_url};
    use serde_json::json;

    #[test]
    fn compares_release_tags_as_semantic_versions() {
        assert!(parse_version("v0.2.0").unwrap() > parse_version("0.1.9").unwrap());
        assert_eq!(
            parse_version("v0.1.1").unwrap(),
            parse_version("0.1.1").unwrap()
        );
    }

    #[test]
    fn rejects_non_semver_release_tags() {
        assert!(parse_version("latest").is_err());
    }

    #[test]
    fn selects_only_the_matching_platform_bundle() {
        let assets = json!([
            {
                "name": "echat-linux-aarch64.tar.gz",
                "browser_download_url": "https://example.test/arm.tar.gz"
            },
            {
                "name": "echat-linux-x86_64.tar.gz",
                "browser_download_url": "https://example.test/x64.tar.gz"
            }
        ]);

        assert_eq!(
            select_download_url(assets.as_array().unwrap(), "echat-linux-x86_64.tar.gz").unwrap(),
            "https://example.test/x64.tar.gz"
        );
        assert!(
            select_download_url(assets.as_array().unwrap(), "echat-windows-x86_64.zip").is_err()
        );
    }
}
