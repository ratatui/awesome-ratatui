//! Fetches stars, activity and downloads for each entry into data/stats.json.
//!
//! - GitHub entries: stars, last push, archived, and the latest release, via the GraphQL API in
//!   batches. Needs `GITHUB_TOKEN` (locally: `GITHUB_TOKEN=$(gh auth token)`).
//! - crates.io entries: total and recent (90 day) downloads.
//!
//! An entry whose lookup fails keeps its previous stats, so a flaky week doesn't blank it.
//! Entries on other hosts have no stats yet.
//!
//! Run with `cargo run --bin stats`. The weekly stats workflow runs it and commits the result.

use std::collections::BTreeMap;
use std::{env, fs};

use anyhow::{Context, Result, bail};
use check_new_entries::{Entry, read_entries, read_sections};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const STATS: &str = "data/stats.json";
const GITHUB_GRAPHQL: &str = "https://api.github.com/graphql";
const CRATES_API: &str = "https://crates.io/api/v1/crates";
const USER_AGENT: &str = "awesome-ratatui-stats (https://github.com/ratatui/awesome-ratatui)";
const GITHUB_BATCH: usize = 50;
const CRATES_BATCH: usize = 50;

#[derive(Debug, Default, Serialize, Deserialize)]
struct StatsFile {
    updated: String,
    entries: BTreeMap<String, Stats>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
struct Stats {
    #[serde(skip_serializing_if = "Option::is_none")]
    stars: Option<u64>,
    /// Date of the last push to any branch, as YYYY-MM-DD.
    #[serde(skip_serializing_if = "Option::is_none")]
    pushed: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    archived: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    release: Option<Release>,
    #[serde(skip_serializing_if = "Option::is_none")]
    downloads: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    recent_downloads: Option<u64>,
    /// The project's website, from GitHub's homepage field or the crate's homepage.
    #[serde(skip_serializing_if = "Option::is_none")]
    homepage: Option<String>,
    /// For crates.io entries, the repository the crate links to.
    #[serde(skip_serializing_if = "Option::is_none")]
    repository: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Release {
    tag: String,
    /// Publish date, as YYYY-MM-DD.
    date: String,
}

fn is_false(value: &bool) -> bool {
    !value
}

fn main() -> Result<()> {
    let token = env::var("GITHUB_TOKEN").context("GITHUB_TOKEN is not set")?;
    let sections = read_sections()?;
    let entries = read_entries(&sections)?;
    let mut stats = read_previous_stats()?;
    stats
        .entries
        .retain(|slug, _| entries.iter().any(|entry| &entry.slug == slug));

    // Crates first: their repository links add GitHub lookups for crates.io entries.
    let crates = entries_by(&entries, crate_name);
    let mut github = entries_by(&entries, github_repo);
    for batch in crates.chunks(CRATES_BATCH) {
        github.extend(fetch_crates(batch, &mut stats.entries)?);
    }
    for batch in github.chunks(GITHUB_BATCH) {
        fetch_github(&token, batch, &mut stats.entries)?;
    }

    stats.updated = Timestamp::now().to_string()[..10].to_string();
    let json = serde_json::to_string_pretty(&stats)? + "\n";
    fs::write(STATS, json).context("writing data/stats.json")?;
    println!(
        "Updated {} entries ({} GitHub, {} crates.io).",
        stats.entries.len(),
        github.len(),
        crates.len()
    );
    Ok(())
}

fn read_previous_stats() -> Result<StatsFile> {
    let Ok(text) = fs::read_to_string(STATS) else {
        return Ok(StatsFile::default());
    };
    serde_json::from_str(&text).context("parsing data/stats.json")
}

/// Pairs each entry's slug with the lookup key `key` finds in its URL, skipping the others.
fn entries_by<T>(entries: &[Entry], key: impl Fn(&str) -> Option<T>) -> Vec<(String, T)> {
    entries
        .iter()
        .filter_map(|entry| Some((entry.slug.clone(), key(&entry.url)?)))
        .collect()
}

/// The owner and repository name of a GitHub URL.
fn github_repo(url: &str) -> Option<(String, String)> {
    let path = url.strip_prefix("https://github.com/")?;
    let mut parts = path.split(['/', '#', '?']);
    let owner = parts.next().filter(|owner| !owner.is_empty())?;
    let repo = parts.next().filter(|repo| !repo.is_empty())?;
    Some((owner.to_string(), repo.trim_end_matches(".git").to_string()))
}

/// A homepage worth linking: a web URL that isn't just the repository or crate page again.
fn website(url: &str) -> Option<String> {
    let url = url.trim();
    let is_web = url.starts_with("https://") || url.starts_with("http://");
    let is_repeat = ["github.com/", "crates.io/", "docs.rs/", "lib.rs/"]
        .iter()
        .any(|host| url.contains(host));
    (is_web && !is_repeat).then(|| url.to_string())
}

/// The crate name of a crates.io URL.
fn crate_name(url: &str) -> Option<String> {
    let path = url.strip_prefix("https://crates.io/crates/")?;
    let name = path.split('/').next().filter(|name| !name.is_empty())?;
    Some(name.to_string())
}

/// Looks up a batch of repositories in one GraphQL query, one aliased field per repository.
fn fetch_github(
    token: &str,
    batch: &[(String, (String, String))],
    stats: &mut BTreeMap<String, Stats>,
) -> Result<()> {
    let fields: String = batch
        .iter()
        .enumerate()
        .map(|(index, (_, (owner, name)))| repository_field(index, owner, name))
        .collect();
    let response: Value = ureq::post(GITHUB_GRAPHQL)
        .header("Authorization", &format!("Bearer {token}"))
        .header("User-Agent", USER_AGENT)
        .send_json(json!({ "query": format!("{{{fields}}}") }))
        .context("querying GitHub")?
        .body_mut()
        .read_json()
        .context("reading GitHub's response")?;
    let Some(data) = response.get("data").filter(|data| !data.is_null()) else {
        bail!("GitHub returned no data: {response}");
    };
    for (index, (slug, (owner, name))) in batch.iter().enumerate() {
        let repo = &data[format!("r{index}")];
        if repo.is_null() {
            eprintln!("warning: {slug}: GitHub has no repository {owner}/{name}");
            continue;
        }
        let entry = stats.entry(slug.clone()).or_default();
        entry.stars = repo["stargazerCount"].as_u64();
        entry.pushed = repo["pushedAt"].as_str().map(date);
        entry.archived = repo["isArchived"].as_bool().unwrap_or(false);
        entry.release = release(&repo["latestRelease"]);
        if let Some(homepage) = repo["homepageUrl"].as_str().and_then(website) {
            entry.homepage = Some(homepage);
        }
    }
    Ok(())
}

fn repository_field(index: usize, owner: &str, name: &str) -> String {
    let owner = Value::from(owner);
    let name = Value::from(name);
    format!(
        "r{index}: repository(owner: {owner}, name: {name}) {{ \
         stargazerCount pushedAt isArchived homepageUrl latestRelease {{ tagName publishedAt }} }} "
    )
}

fn release(release: &Value) -> Option<Release> {
    let tag = release["tagName"].as_str()?;
    let date = release["publishedAt"].as_str()?;
    Some(Release {
        tag: tag.to_string(),
        date: self::date(date),
    })
}

/// The YYYY-MM-DD part of an ISO 8601 timestamp.
fn date(timestamp: &str) -> String {
    timestamp.chars().take(10).collect()
}

/// Looks up a batch of crates in one crates.io request. Returns the GitHub repositories the
/// crates link to, so their stars can be looked up too.
fn fetch_crates(
    batch: &[(String, String)],
    stats: &mut BTreeMap<String, Stats>,
) -> Result<Vec<(String, (String, String))>> {
    let ids: Vec<String> = batch
        .iter()
        .map(|(_, name)| format!("ids[]={name}"))
        .collect();
    let url = format!("{CRATES_API}?per_page={}&{}", batch.len(), ids.join("&"));
    let response: Value = ureq::get(&url)
        .header("User-Agent", USER_AGENT)
        .call()
        .context("querying crates.io")?
        .body_mut()
        .read_json()
        .context("reading crates.io's response")?;
    let found = response["crates"].as_array().cloned().unwrap_or_default();
    let mut repos = Vec::new();
    for (slug, name) in batch {
        let Some(krate) = found.iter().find(|krate| krate["id"] == name.as_str()) else {
            eprintln!("warning: {slug}: crates.io has no crate {name}");
            continue;
        };
        let entry = stats.entry(slug.clone()).or_default();
        entry.downloads = krate["downloads"].as_u64();
        entry.recent_downloads = krate["recent_downloads"].as_u64();
        entry.homepage = krate["homepage"].as_str().and_then(website);
        entry.repository = krate["repository"].as_str().map(str::to_string);
        if let Some(repo) = krate["repository"].as_str().and_then(github_repo) {
            repos.push((slug.clone(), repo));
        }
    }
    Ok(repos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_github_urls() {
        let repo = |owner: &str, name: &str| Some((owner.to_string(), name.to_string()));
        assert_eq!(github_repo("https://github.com/a/b"), repo("a", "b"));
        assert_eq!(
            github_repo("https://github.com/a/b/tree/main/x"),
            repo("a", "b")
        );
        assert_eq!(github_repo("https://github.com/a/b.git"), repo("a", "b"));
        assert_eq!(github_repo("https://github.com/a/b#readme"), repo("a", "b"));
        assert_eq!(github_repo("https://github.com/a"), None);
        assert_eq!(github_repo("https://gitlab.com/a/b"), None);
    }

    #[test]
    fn parses_crate_urls() {
        assert_eq!(
            crate_name("https://crates.io/crates/tui-big-text"),
            Some("tui-big-text".into())
        );
        assert_eq!(crate_name("https://crates.io/crates/"), None);
        assert_eq!(crate_name("https://github.com/a/b"), None);
    }

    #[test]
    fn keeps_only_separate_websites() {
        assert_eq!(
            website("https://yazi-rs.github.io"),
            Some("https://yazi-rs.github.io".into())
        );
        assert_eq!(
            website(" https://example.com/ "),
            Some("https://example.com/".into())
        );
        assert_eq!(website("https://github.com/a/b"), None);
        assert_eq!(website("https://docs.rs/x"), None);
        assert_eq!(website(""), None);
    }

    #[test]
    fn quotes_repository_names() {
        let field = repository_field(3, "o\"wner", "name");
        assert!(field.starts_with(r#"r3: repository(owner: "o\"wner", name: "name")"#));
    }
}
