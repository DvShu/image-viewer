use std::{io::Read, time::Duration};

use reqwest::{StatusCode, blocking::Client, redirect::Policy};
use semver::Version;
use serde::Deserialize;

pub(crate) const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const API_URL: &str = "https://api.github.com/repos/DvShu/image-viewer/releases/latest";
const RELEASES_URL: &str = "https://github.com/DvShu/image-viewer/releases";
const MAX_RESPONSE_BYTES: u64 = 1024 * 1024;

#[derive(Debug)]
pub(crate) enum CheckResult {
    Available(Update),
    UpToDate,
    NoRelease,
    Unavailable,
    RateLimited,
    Failed,
}

#[derive(Debug)]
pub(crate) struct Update {
    pub(crate) tag: String,
    pub(crate) notes: Option<String>,
}

impl Update {
    pub(crate) fn download_url(&self) -> String {
        format!(
            "{RELEASES_URL}/download/{}/{}",
            self.tag,
            asset_name(&self.tag)
        )
    }
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    published_at: Option<String>,
    body: Option<String>,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    state: String,
}

pub(crate) fn check() -> CheckResult {
    lookup().unwrap_or(CheckResult::Failed)
}

fn lookup() -> Option<CheckResult> {
    let current = Version::parse(CURRENT_VERSION).ok()?;
    let response = Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .timeout(Duration::from_secs(8))
        .user_agent(concat!("image-viewer/", env!("CARGO_PKG_VERSION")))
        .build()
        .ok()?
        .get(API_URL)
        .header("Accept", "application/vnd.github+json")
        .send()
        .ok()?;
    match response.status() {
        StatusCode::NOT_FOUND => return Some(CheckResult::NoRelease),
        StatusCode::TOO_MANY_REQUESTS => return Some(CheckResult::RateLimited),
        StatusCode::FORBIDDEN
            if response
                .headers()
                .get("x-ratelimit-remaining")
                .is_some_and(|remaining| remaining == "0") =>
        {
            return Some(CheckResult::RateLimited);
        }
        StatusCode::OK => {}
        _ => return None,
    }

    let mut body = Vec::new();
    response
        .take(MAX_RESPONSE_BYTES + 1)
        .read_to_end(&mut body)
        .ok()?;
    if body.len() as u64 > MAX_RESPONSE_BYTES {
        return None;
    }
    Some(evaluate(serde_json::from_slice(&body).ok()?, &current))
}

fn asset_name(tag: &str) -> String {
    format!("image-viewer-{tag}-windows-x64.zip")
}

fn evaluate(release: Release, current: &Version) -> CheckResult {
    let Some(version) = release
        .tag_name
        .strip_prefix('v')
        .and_then(|tag| Version::parse(tag).ok())
    else {
        return CheckResult::Unavailable;
    };
    if release.draft
        || release.prerelease
        || !version.pre.is_empty()
        || !version.build.is_empty()
        || !release
            .published_at
            .is_some_and(|date| !date.trim().is_empty())
        || !release
            .assets
            .iter()
            .any(|asset| asset.state == "uploaded" && asset.name == asset_name(&release.tag_name))
    {
        return CheckResult::Unavailable;
    }

    if !version.cmp_precedence(current).is_gt() {
        return CheckResult::UpToDate;
    }
    CheckResult::Available(Update {
        tag: release.tag_name,
        notes: release.body.and_then(|notes| {
            let mut chars = notes.trim().chars();
            let mut preview: String = chars.by_ref().take(12_000).collect();
            if chars.next().is_some() {
                preview.push_str("\n…（更新说明已截断）");
            }
            (!preview.is_empty()).then_some(preview)
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str) -> Release {
        serde_json::from_value(serde_json::json!({
            "tag_name": tag, "draft": false, "prerelease": false,
            "published_at": "2026-12-23T00:00:00Z", "body": "  修复预览问题  ",
            "assets": [{"name": asset_name(tag), "state": "uploaded"}]
        }))
        .unwrap()
    }

    #[test]
    fn compares_numeric_versions_and_builds_the_official_download_url() {
        let CheckResult::Available(update) = evaluate(release("v0.10.0"), &Version::new(0, 9, 0))
        else {
            panic!("expected an update");
        };
        assert_eq!(update.notes.as_deref(), Some("修复预览问题"));
        assert_eq!(
            update.download_url(),
            "https://github.com/DvShu/image-viewer/releases/download/v0.10.0/image-viewer-v0.10.0-windows-x64.zip"
        );
    }

    #[test]
    fn does_not_offer_the_same_or_an_older_version() {
        for tag in ["v0.9.0", "v0.8.0"] {
            assert!(matches!(
                evaluate(release(tag), &Version::new(0, 9, 0)),
                CheckResult::UpToDate
            ));
        }
    }

    #[test]
    fn rejects_non_stable_unpublished_and_incomplete_releases() {
        let mut draft = release("v0.10.0");
        draft.draft = true;
        let mut prerelease = release("v0.10.0");
        prerelease.prerelease = true;
        let mut uploading = release("v0.10.0");
        uploading.assets[0].state = "new".into();
        let mut wrong_asset = release("v0.10.0");
        wrong_asset.assets[0].name = "image-viewer.zip".into();
        let mut unpublished = release("v0.10.0");
        unpublished.published_at = None;
        for item in [
            draft,
            prerelease,
            uploading,
            wrong_asset,
            unpublished,
            release("v0.10.0-rc.1"),
            release("latest"),
        ] {
            assert!(matches!(
                evaluate(item, &Version::new(0, 9, 0)),
                CheckResult::Unavailable
            ));
        }
    }
}
