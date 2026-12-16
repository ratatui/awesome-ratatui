//! Checks that each GitHub project added to README.md by a pull request is
//! established enough to list. Run by .github/workflows/new-entries.yml.
//!
//! A project passes when, as of the day the pull request was opened:
//! - it is at least `MIN_AGE_DAYS` old, counted from the repository's creation or its first commit,
//!   whichever is later (the same rule as sindresorhus/awesome);
//! - it has commits on at least `MIN_ACTIVE_DAYS` different days, so a repo created and pushed in
//!   one sitting does not count as established.
//!
//! A project with at least `MIN_STARS` stars passes either way. Stars are counted
//! now, since GitHub doesn't keep a history of them.
//!
//! Pass the pull request number as the only argument. To run it locally:
//!
//! ```sh
//! GITHUB_TOKEN=$(gh auth token) cargo run 591
//! ```

#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::{env, fs};

use anyhow::{Context, Result, bail};
use indoc::formatdoc;
use itertools::{Either, Itertools};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use octocrab::Octocrab;
use octocrab::models::repos::RepoCommit;
use octocrab::pulls::PullRequestHandler;
use octocrab::repos::RepoHandler;

const MIN_AGE_DAYS: i64 = 30;
const MIN_ACTIVE_DAYS: i64 = 5;
const MIN_STARS: u32 = 50;
const LET_IT_BAKE_URL: &str =
    "https://github.com/ratatui/awesome-ratatui/blob/main/contributing.md#let-it-bake";
const DISCORD_URL: &str = "https://discord.com/invite/pMCEU9hNEj";
const FORUM_URL: &str = "https://forum.ratatui.rs/";
const REDDIT_URL: &str = "https://www.reddit.com/r/ratatui/";
const PR_COMMENT_MARKER: &str = "<!-- check-new-entries -->";

/// Checks the entries a pull request adds to README.md, writes a table of the
/// results to the job summary, and exits with an error if any project is too
/// new. Entries that don't link to GitHub can't be checked, so they get a row
/// asking for a manual check, and a warning.
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let token = env::var("GITHUB_TOKEN").context("GITHUB_TOKEN is not set")?;
    let github = Octocrab::builder().personal_token(token).build()?;
    let number = env::args().nth(1).context("pass a pull request number")?;

    let pulls = github.pulls("ratatui", "awesome-ratatui");
    let pr = pulls.get(number.parse()?).await?;
    let opened_at = pr.created_at.context("pull request has no creation date")?;
    let patch = readme_patch(&github, &pulls, pr.number).await?;

    let (repos, others) = new_entries(&patch);
    if repos.is_empty() && others.is_empty() {
        println!("No new entries in README.md.");
        return Ok(());
    }

    let mut results = Vec::new();
    for (owner, repo) in &repos {
        results.push(check_repo(&github, owner, repo, opened_at).await?);
    }

    write_summary(&results, &others)?;
    if env::var("GITHUB_ACTIONS").as_deref() == Ok("true") {
        if let Err(error) = sync_pr_comment(&github, pr.number, &results, &others).await {
            println!("::warning::Could not post the pull request comment: {error:#}");
        }
    }
    for url in &others {
        println!("::warning::{url} is not a GitHub link, so check its age by hand.");
    }
    fail_if_any_problems(&results)
}

/// Fetches the pull request's diff of README.md. The workflow only runs when
/// README.md changes, so a missing file is an error. GitHub leaves the patch out
/// for very large diffs, which is also an error rather than a silent pass.
async fn readme_patch(
    github: &Octocrab,
    pulls: &PullRequestHandler<'_>,
    number: u64,
) -> Result<String> {
    let mut files = pulls.list_files(number).await?;
    let readme = loop {
        let next_page = files.next.clone();
        if let Some(readme) = files
            .items
            .into_iter()
            .find(|file| file.filename == "README.md")
        {
            break Some(readme);
        }
        match github
            .get_page::<octocrab::models::repos::DiffEntry>(&next_page)
            .await?
        {
            Some(page) => files = page,
            None => break None,
        }
    };
    let readme = readme.context("pull request doesn't change README.md")?;
    readme
        .patch
        .context("README.md diff is too large for GitHub to include")
}

/// Finds the links of the entries the patch adds and splits them into GitHub
/// repositories (owner and repo) and other links. An entry whose name or link is
/// both removed and added was moved or edited rather than added, so it is left
/// out. That covers updating the link of a project that was renamed.
fn new_entries(patch: &str) -> (Vec<(&str, &str)>, Vec<&str>) {
    let mut added = Vec::new();
    let mut removed_names = HashSet::new();
    let mut removed_urls = HashSet::new();
    for line in patch.lines() {
        if let Some(entry) = line.strip_prefix('+').and_then(parse_entry) {
            added.push(entry);
        } else if let Some((name, url)) = line.strip_prefix('-').and_then(parse_entry) {
            removed_names.insert(name);
            removed_urls.insert(url);
        }
    }

    added
        .into_iter()
        .filter(|(name, url)| !removed_names.contains(name) && !removed_urls.contains(url))
        .partition_map(|(_name, url)| match github_repo(url) {
            Some(repo) => Either::Left(repo),
            None => Either::Right(url),
        })
}

/// Reads the name and link from a list entry such as
/// `- [name](https://github.com/owner/repo) - description.`.
fn parse_entry(line: &str) -> Option<(&str, &str)> {
    let entry = line.trim_start().strip_prefix("- [")?;
    let (name, rest) = entry.split_once("](")?;
    let (url, _description) = rest.split_once(')')?;
    Some((name, url))
}

/// Reads the owner and repo from a link such as `https://github.com/owner/repo`,
/// ignoring anything after them like `/tree/main` or `#section`.
fn github_repo(url: &str) -> Option<(&str, &str)> {
    let path = url.strip_prefix("https://github.com/")?;
    let path = path.split(['?', '#']).next()?;
    let mut parts = path.split('/');
    let owner = parts.next()?;
    let repo = parts.next()?.trim_end_matches(".git");
    (!owner.is_empty() && !repo.is_empty()).then_some((owner, repo))
}

struct RepoResult {
    name: String,
    age_days: Option<i64>,
    active_days: Option<i64>,
    stars: u32,
    problems: Vec<String>,
}

/// Measures how old and how active a repository was when the pull request was
/// opened, and lists the rules it breaks.
async fn check_repo(
    github: &Octocrab,
    owner: &str,
    repo: &str,
    opened_at: Timestamp,
) -> Result<RepoResult> {
    let repos = github.repos(owner, repo);
    let info = repos.get().await?;
    let name = info.full_name.context("repository has no name")?;
    let stars = info
        .stargazers_count
        .context("repository has no star count")?;

    if stars >= MIN_STARS {
        return Ok(RepoResult {
            name,
            age_days: None,
            active_days: None,
            stars,
            problems: Vec::new(),
        });
    }

    let created_at = info.created_at.context("repository has no creation date")?;
    let first_commit = first_commit_date(&repos).await?;
    let started_at = first_commit.max(created_at);
    let age = opened_at.duration_since(started_at);
    let age_days = age.as_hours() / 24;
    let active_days = count_active_days(&repos, opened_at).await?;
    let problems = list_problems(age_days, active_days, stars);
    Ok(RepoResult {
        name,
        age_days: Some(age_days),
        active_days: Some(active_days),
        stars,
        problems,
    })
}

/// Finds the date of the first commit. The commits API lists newest first, so
/// with one commit per page the last page holds the first commit. GitHub leaves
/// out the last page link when there's only one page. This takes two requests
/// however long the history is.
async fn first_commit_date(repos: &RepoHandler<'_>) -> Result<Timestamp> {
    let newest = repos.list_commits().per_page(1).send().await?;
    let Some(last_page) = newest.number_of_pages() else {
        let only_commit = newest.items.first().context("repository has no commits")?;
        return commit_date(only_commit);
    };

    let oldest = repos
        .list_commits()
        .per_page(1)
        .page(last_page)
        .send()
        .await?;
    let first_commit = oldest
        .items
        .first()
        .context("last page of commits is empty")?;
    commit_date(first_commit)
}

/// Counts distinct commit days up to `until`, fetching pages until the project
/// qualifies or the commit history runs out.
async fn count_active_days(repos: &RepoHandler<'_>, until: Timestamp) -> Result<i64> {
    let mut days = HashSet::new();
    let mut page_number = 1u32;
    loop {
        let page = repos
            .list_commits()
            .until(until)
            .per_page(100)
            .page(page_number)
            .send()
            .await?;
        for commit in &page.items {
            let committed_at = commit_date(commit)?;
            days.insert(TimeZone::UTC.to_datetime(committed_at).date());
        }
        if days.len() >= MIN_ACTIVE_DAYS as usize || page.items.is_empty() {
            break;
        }
        page_number += 1;
    }
    Ok(days.len().try_into()?)
}

/// Returns when a commit was committed. That date changes when a commit is
/// rebased, unlike the author date, so it better reflects when work landed.
fn commit_date(commit: &RepoCommit) -> Result<Timestamp> {
    let committer = commit
        .commit
        .committer
        .as_ref()
        .context("commit has no committer")?;
    committer.date.context("commit has no committer date")
}

/// Describes each rule the project breaks, or returns an empty list if it
/// passes. Enough stars passes the project whatever its age or activity.
fn list_problems(age_days: i64, active_days: i64, stars: u32) -> Vec<String> {
    let mut problems = Vec::new();
    if stars >= MIN_STARS {
        return problems;
    }
    if age_days < MIN_AGE_DAYS {
        problems.push(format!("only {} old", plural(age_days, "day")));
    }
    if active_days < MIN_ACTIVE_DAYS {
        problems.push(format!("commits on only {}", plural(active_days, "day")));
    }
    problems
}

/// Writes the summary of the results. In Actions it goes to the job summary;
/// locally it is printed.
fn write_summary(results: &[RepoResult], others: &[&str]) -> Result<()> {
    let summary = summary(results, others);
    match env::var("GITHUB_STEP_SUMMARY") {
        Ok(path) => fs::write(path, summary)?,
        Err(_) => print!("{summary}"),
    }
    Ok(())
}

/// Formats the results as a Markdown table, with the rule underneath so a
/// contributor whose check failed can see what's expected. Links that aren't
/// on GitHub get a row asking for a manual check.
fn summary(results: &[RepoResult], others: &[&str]) -> String {
    let has_failures = results.iter().any(|result| !result.problems.is_empty());
    let status = match (has_failures, others.is_empty()) {
        (true, _) => {
            "Some projects need more time. Please open a new pull request once they meet the criteria below. If you think we've missed something, tell us in a comment."
        }
        (false, true) => "All checked projects meet the listing criteria. Thanks for contributing!",
        (false, false) => {
            "All GitHub projects meet the listing criteria. Non-GitHub links need manual review below. Thanks for contributing!"
        }
    };
    let checked = results.iter().map(summary_row);
    let unchecked = others
        .iter()
        .map(|url| format!("| {url} | | | | ⚠️ not on GitHub, check by hand |\n"));
    let rows: String = checked.chain(unchecked).collect();
    formatdoc! {"
        ### New entries

        {status}

        | Project | Age | Days with commits | Stars | Result |
        | --- | --- | --- | --- | --- |
        {rows}
        Let it bake: projects need to be at least {MIN_AGE_DAYS} days old, with commits on at least
        {MIN_ACTIVE_DAYS} different days, when the pull request is opened, or have at
        least {MIN_STARS} stars. A maintainer can still merge an exception. See [Let it bake]({LET_IT_BAKE_URL}) for why.
    "}
}

/// Posts a friendly rejection comment, or updates the existing one when the
/// check is rerun. If a previous rejection is now resolved, update it to say so.
async fn sync_pr_comment(
    github: &Octocrab,
    number: u64,
    results: &[RepoResult],
    others: &[&str],
) -> Result<()> {
    let issues = github.issues("ratatui", "awesome-ratatui");
    let mut page = issues.list_comments(number).per_page(100).send().await?;
    let existing = loop {
        let found = page.items.iter().find(|comment| {
            comment.user.login == "github-actions[bot]"
                && comment
                    .body
                    .as_deref()
                    .is_some_and(|body| body.contains(PR_COMMENT_MARKER))
        });
        if let Some(comment) = found {
            break Some(comment.id.clone());
        }
        match github
            .get_page::<octocrab::models::issues::Comment>(&page.next)
            .await?
        {
            Some(next) => page = next,
            None => break None,
        }
    };

    let body = pr_comment_body(results, others);
    if results.iter().any(|result| !result.problems.is_empty()) {
        if let Some(comment_id) = existing {
            issues.update_comment(comment_id, &body).await?;
        } else {
            issues.create_comment(number, &body).await?;
        }
    } else if let Some(comment_id) = existing {
        issues.update_comment(comment_id, &body).await?;
    }
    Ok(())
}

/// Builds the comment shown on the pull request for a failed check, or when a
/// previously failed check now passes.
fn pr_comment_body(results: &[RepoResult], others: &[&str]) -> String {
    let failed: Vec<_> = results
        .iter()
        .filter(|result| !result.problems.is_empty())
        .collect();
    let mut body = format!("{PR_COMMENT_MARKER}\n\n");
    if failed.is_empty() {
        body.push_str(
            "Thanks for sharing these projects! The GitHub projects are fully baked and ready for the list, so this check passes. 🧀\n",
        );
    } else {
        if failed.len() == 1 {
            body.push_str("Thanks for sharing this! We're going to let it bake a little longer before listing it:\n\n");
        } else {
            body.push_str("Thanks for sharing these! We're going to let some of them bake a little longer before listing them:\n\n");
        }
        for result in failed {
            body.push_str(&format!(
                "- **{}**: {}.\n",
                result.name,
                result.problems.join("; ")
            ));
        }
        body.push_str(&baking_advice());
    }
    if !others.is_empty() {
        body.push_str("\nWe can't automatically check these non-GitHub links, so a maintainer will review them:\n");
        for url in others {
            // The link is the contributor's text, so show it as code. That stops it from
            // mentioning people or adding its own formatting to a comment we post.
            body.push_str(&format!("- `{}`\n", url.replace('`', "")));
        }
    }
    body
}

/// Explains why projects need to bake, how to ask for an exception, and when to
/// come back. The longer version is in contributing.md.
fn baking_advice() -> String {
    formatdoc! {"

        People use this list to find things they can use, build on or learn from, so we look for signs that a project will stick around. A script can't really tell, so it uses rough proxies: {MIN_AGE_DAYS} days old with commits on {MIN_ACTIVE_DAYS} different days, or {MIN_STARS} stars. It's not a verdict on your project or how you made it. [More about why]({LET_IT_BAKE_URL}).

        **Think we've missed something?** Tell us here. Who uses it, what's new about it, or what others could learn from it all help, and a maintainer will take a look.

        **Otherwise, please open a new pull request once it qualifies.** We measure age and activity when the pull request opens. In the meantime, the [Discord]({DISCORD_URL}), [forum]({FORUM_URL}) and [r/ratatui]({REDDIT_URL}) are good places to get feedback, meet people working on similar things, and maybe find someone to build with.
    "}
}

/// Formats one result as a Markdown table row.
fn summary_row(result: &RepoResult) -> String {
    let link = format!("[{0}](https://github.com/{0})", result.name);
    let age = result
        .age_days
        .map(|days| plural(days, "day"))
        .unwrap_or_else(|| "—".to_string());
    let active_days = result
        .active_days
        .map(|days| {
            if days >= MIN_ACTIVE_DAYS {
                format!("{days}+")
            } else {
                days.to_string()
            }
        })
        .unwrap_or_else(|| "—".to_string());
    let verdict = match result.problems.as_slice() {
        [] => "✅".to_string(),
        problems => format!("❌ {}", problems.join("; ")),
    };
    format!(
        "| {link} | {age} | {} | {} | {verdict} |\n",
        active_days, result.stars
    )
}

/// Fails with one error per project that broke a rule, so the reasons show as
/// annotations on the check. Does nothing if every project passed.
fn fail_if_any_problems(results: &[RepoResult]) -> Result<()> {
    let failed: Vec<_> = results
        .iter()
        .filter(|result| !result.problems.is_empty())
        .collect();
    if failed.is_empty() {
        return Ok(());
    }
    for result in &failed {
        let problems = result.problems.join("; ");
        println!(
            "::error::Thanks for suggesting {}! It needs a little more time: {problems}. It will pass once it's at least {MIN_AGE_DAYS} days old with commits on {MIN_ACTIVE_DAYS} different days, or has at least {MIN_STARS} stars. Age and activity are measured when the pull request opens, so please open one once the project qualifies. Happy cooking! 🐀",
            result.name
        );
    }
    let count = plural(failed.len().try_into()?, "project");
    bail!("{count} not quite baked yet");
}

/// Formats a count with a word, adding "s" unless the count is 1: `1 day`, `5 days`.
fn plural(count: i64, word: &str) -> String {
    let suffix = if count == 1 { "" } else { "s" };
    format!("{count} {word}{suffix}")
}
