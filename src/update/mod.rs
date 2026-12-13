//! Looking for a newer release on GitHub and fetching it.

mod install;

pub use install::{apply, relaunch};

use sha2::{Digest, Sha256};

const LATEST: &str = "https://api.github.com/repos/Abyssus-Corporation/Littera/releases/latest";

#[cfg(target_os = "windows")]
const ASSET: &str = "Littera-windows-x64.zip";
#[cfg(not(target_os = "windows"))]
const ASSET: &str = "Littera-macos.zip";

const LIMIT: u64 = 300 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Release {
    pub version: String,
    archive: String,
    sums: String,
}

#[derive(serde::Deserialize)]
struct Latest {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(serde::Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

/// The newest release, if it is newer than this build.
pub fn newer() -> Result<Option<Release>, String> {
    let latest: Latest =
        serde_json::from_slice(&get(LATEST)?).map_err(|error| error.to_string())?;
    let version = latest.tag_name.trim_start_matches('v').to_string();
    if parse(&version) <= parse(env!("CARGO_PKG_VERSION")) {
        return Ok(None);
    }
    let url = |name: &str| {
        latest
            .assets
            .iter()
            .find(|asset| asset.name == name)
            .map(|asset| asset.browser_download_url.clone())
            .ok_or_else(|| format!("the release has no {name}"))
    };
    Ok(Some(Release {
        archive: url(ASSET)?,
        sums: url("SHA256SUMS")?,
        version,
    }))
}

/// The release archive, checked against the release's SHA256SUMS.
pub fn download(release: &Release) -> Result<Vec<u8>, String> {
    let sums = String::from_utf8(get(&release.sums)?).map_err(|error| error.to_string())?;
    let archive = get(&release.archive)?;
    if !matches_sum(&sums, ASSET, &archive) {
        return Err("the download does not match the release".into());
    }
    Ok(archive)
}

fn get(url: &str) -> Result<Vec<u8>, String> {
    ureq::get(url)
        .header("User-Agent", "Littera")
        .call()
        .and_then(|mut response| response.body_mut().with_config().limit(LIMIT).read_to_vec())
        .map_err(|error| error.to_string())
}

fn matches_sum(sums: &str, name: &str, bytes: &[u8]) -> bool {
    let actual: String = Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    sums.lines().any(|line| {
        let mut parts = line.split_whitespace();
        parts.next() == Some(actual.as_str()) && parts.next() == Some(name)
    })
}

/// "1.2.3" as comparable numbers; anything unreadable counts as zero.
fn parse(version: &str) -> [u64; 3] {
    let mut parts = version.split('.').map(|part| part.parse().unwrap_or(0));
    std::array::from_fn(|_| parts.next().unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number_not_text() {
        assert!(parse("0.10.0") > parse("0.9.9"));
        assert!(parse("1.0") == parse("1.0.0"));
    }

    #[test]
    fn a_download_must_match_its_own_line() {
        let sums = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  a.zip\n";
        assert!(matches_sum(sums, "a.zip", b"abc"));
        assert!(!matches_sum(sums, "b.zip", b"abc"));
        assert!(!matches_sum(sums, "a.zip", b"abd"));
    }
}
