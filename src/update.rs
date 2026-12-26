//! `cartacolibri doctor --check-update`: asks, only when told to, whether a newer version is
//! published. Reads the public list of releases (or, without any, of tags) on [`API_HOST`];
//! nothing is downloaded or installed. That server sees the IP address of the request.

use serde::Deserialize;
use std::cmp::Ordering;
use std::time::Duration;

/// The version of this program.
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
/// The only host contacted.
pub const API_HOST: &str = "api.github.com";
/// Where a newer version can be taken from by hand.
pub const RELEASES_URL: &str = "https://github.com/chiuta/CartaColibri/releases";

const API: &str = "https://api.github.com/repos/chiuta/CartaColibri";
/// A longer answer is not a list of releases.
const MAX_BODY: u64 = 8 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Ident {
    // the order of the variants matters: in SemVer numeric identifiers sort before text ones
    Num(u64),
    Alpha(String),
}

/// A SemVer version read from a tag (`v1.2.3`, `0.2.0-alpha.10+build`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    core: [u64; 4],
    pre: Vec<Ident>,
}

impl Ord for Version {
    fn cmp(&self, o: &Self) -> Ordering {
        self.core
            .cmp(&o.core)
            .then_with(|| match (self.pre.is_empty(), o.pre.is_empty()) {
                // a pre-release comes before its final version
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&o.pre),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// `None` for anything that does not look like a version `v?<digit>…` (such as `engine-v2`).
pub fn parse_version(tag: &str) -> Option<Version> {
    let s = tag.strip_prefix('v').unwrap_or(tag);
    if !s.starts_with(|c: char| c.is_ascii_digit())
        || !s
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'))
    {
        return None;
    }
    let s = s.split('+').next().unwrap_or(s); // build metadata does not count
    let (nums, pre) = match s.split_once('-') {
        Some((n, p)) => (n, Some(p)),
        None => (s, None),
    };
    let mut core = [0u64; 4];
    for (i, n) in nums.split('.').enumerate() {
        *core.get_mut(i)? = n.parse().ok()?;
    }
    let mut ids = Vec::new();
    for p in pre.into_iter().flat_map(|p| p.split('.')) {
        if p.is_empty() {
            return None;
        }
        ids.push(match p.parse() {
            Ok(n) => Ident::Num(n),
            Err(_) => Ident::Alpha(p.to_string()),
        });
    }
    Some(Version { core, pre: ids })
}

/// The tag with the highest version (the order of the list does not matter).
fn newest(tags: impl IntoIterator<Item = String>) -> Option<String> {
    tags.into_iter()
        .filter_map(|t| parse_version(&t).map(|v| (v, t)))
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, t)| t)
}

fn unexpected() -> String {
    format!("unexpected answer from {API_HOST}")
}

/// Newest version in a `…/releases` answer: drafts are skipped, pre-releases count.
fn newest_release(json: &str) -> Result<Option<String>, String> {
    #[derive(Deserialize)]
    struct Release {
        tag_name: String,
        #[serde(default)]
        draft: bool,
    }
    let all: Vec<Release> = serde_json::from_str(json).map_err(|_| unexpected())?;
    Ok(newest(
        all.into_iter().filter(|r| !r.draft).map(|r| r.tag_name),
    ))
}

/// Newest version in a `…/tags` answer.
fn newest_tag(json: &str) -> Result<Option<String>, String> {
    #[derive(Deserialize)]
    struct Tag {
        name: String,
    }
    let all: Vec<Tag> = serde_json::from_str(json).map_err(|_| unexpected())?;
    Ok(newest(all.into_iter().map(|t| t.name)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing published is newer than this program.
    UpToDate,
    /// This newer version is published.
    Newer(String),
}

fn evaluate(current: &str, latest: Option<String>) -> Outcome {
    match latest {
        Some(tag) if parse_version(&tag) > parse_version(current) => {
            Outcome::Newer(tag.strip_prefix('v').unwrap_or(&tag).to_string())
        }
        _ => Outcome::UpToDate,
    }
}

/// The releases first; the tags only when no release has a version.
fn check_with(
    current: &str,
    fetch: &mut dyn FnMut(&str) -> Result<String, String>,
) -> Result<Outcome, String> {
    let mut latest = newest_release(&fetch(&format!("{API}/releases?per_page=20"))?)?;
    if latest.is_none() {
        latest = newest_tag(&fetch(&format!("{API}/tags?per_page=30"))?)?;
    }
    Ok(evaluate(current, latest))
}

/// One GET from [`API_HOST`]; a redirect is followed only when it stays on that host.
fn get(agent: &ureq::Agent, url: &str) -> Result<String, String> {
    let mut url = url.to_string();
    for _ in 0..3 {
        let mut r = agent
            .get(&url)
            .header("Accept", "application/vnd.github+json")
            .call()
            .map_err(|e| format!("cannot reach {API_HOST} (offline or blocked): {e}"))?;
        let status = r.status().as_u16();
        let header = |name: &str| r.headers().get(name).and_then(|v| v.to_str().ok());
        if status == 429 || (status == 403 && header("x-ratelimit-remaining") == Some("0")) {
            return Err(
                "GitHub has rate-limited anonymous requests from your address; try again later"
                    .into(),
            );
        }
        if (300..400).contains(&status)
            && let Some(next) = header("location")
            && next.starts_with(&format!("https://{API_HOST}/"))
        {
            url = next.to_string();
            continue;
        }
        if status != 200 {
            return Err(format!("{API_HOST} answered HTTP {status}"));
        }
        return r
            .body_mut()
            .with_config()
            .limit(MAX_BODY)
            .read_to_string()
            .map_err(|_| unexpected());
    }
    Err(unexpected())
}

/// The request itself. A proxy from the environment (`HTTPS_PROXY`, `ALL_PROXY`) is used.
pub fn check() -> Result<Outcome, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .https_only(true)
        .http_status_as_error(false)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .user_agent(format!("CartaColibri/{CURRENT} (check-update)"))
        .build()
        .into();
    check_with(CURRENT, &mut |url| get(&agent, url))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        parse_version(s).unwrap()
    }

    #[test]
    fn semver_precedence() {
        let ascending = [
            "v0.1.9",
            "v0.2.0-alpha",
            "v0.2.0-alpha.1",
            "v0.2.0-alpha.2",
            "v0.2.0-alpha.9",
            "v0.2.0-alpha.10",
            "v0.2.0-alpha.15",
            "v0.2.0-beta",
            "v0.2.0-rc1",
            "v0.2.0",
            "0.2.1",
            "0.3.0-alpha.1",
            "0.10.0",
        ];
        for w in ascending.windows(2) {
            assert!(v(w[0]) < v(w[1]), "{} < {}", w[0], w[1]);
        }
        assert_eq!(v("v1.2"), v("1.2.0"));
        assert_eq!(v("1.2.3+build.7"), v("1.2.3"));
        for bad in [
            "",
            "latest",
            "engine-v2.0.0",
            "v1.x",
            "1.0.0-",
            "1.0.0 rc",
            "v1\u{1b}[2J",
        ] {
            assert!(parse_version(bad).is_none(), "{bad:?}");
        }
    }

    // the shape of the real list: not in version order, alphas, a draft, a foreign tag
    const RELEASES: &str = r#"[
        {"tag_name":"v0.2.0","draft":true,"prerelease":false},
        {"tag_name":"v0.2.0-alpha.15","draft":false,"prerelease":true},
        {"tag_name":"v0.2.0-alpha.9","draft":false,"prerelease":true},
        {"tag_name":"v0.2.0-alpha.11","draft":false,"prerelease":true,"assets":[{"name":"a.zip"}]},
        {"tag_name":"engine-v9.0.0","draft":false,"prerelease":false}
    ]"#;

    #[test]
    fn the_newest_published_release_wins() {
        assert_eq!(
            newest_release(RELEASES).unwrap().as_deref(),
            Some("v0.2.0-alpha.15")
        );
        assert!(newest_release(r#"{"message":"Not Found"}"#).is_err());
        assert!(newest_release("<html>").is_err());
    }

    #[test]
    fn compares_with_the_running_version() {
        let run = |current: &str| check_with(current, &mut |_| Ok(RELEASES.into())).unwrap();
        // a build of the final version is newer than every alpha, an older alpha is not
        assert_eq!(run("0.2.0"), Outcome::UpToDate);
        assert_eq!(run("0.2.0-alpha.15"), Outcome::UpToDate);
        assert_eq!(
            run("0.2.0-alpha.9"),
            Outcome::Newer("0.2.0-alpha.15".into())
        );
        assert_eq!(
            run("0.2.0-alpha.2"),
            Outcome::Newer("0.2.0-alpha.15".into())
        );
    }

    #[test]
    fn tags_are_asked_only_when_there_is_no_release() {
        let mut asked = vec![];
        let got = check_with("0.2.0", &mut |url| {
            asked.push(url.to_string());
            Ok(if url.contains("/releases?") {
                "[]".into()
            } else {
                r#"[{"name":"v0.3.0"},{"name":"nightly"}]"#.into()
            })
        });
        assert_eq!(got, Ok(Outcome::Newer("0.3.0".into())));
        assert_eq!(asked.len(), 2);
        assert!(
            asked
                .iter()
                .all(|u| u.starts_with("https://api.github.com/"))
        );
        let mut asked = 0;
        let got = check_with("0.2.0", &mut |_| {
            asked += 1;
            Err("offline".into())
        });
        assert_eq!((got, asked), (Err("offline".to_string()), 1));
    }
}
