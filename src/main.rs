//! Checks that each GitHub project added to README.md by a pull request is
//! established enough to list. Run by .github/workflows/new-entries.yml.
//!
//! A project passes when, as of today:
//! - it is at least `MIN_AGE_DAYS` old, counted from the repository's creation or its first commit,
//!   whichever is later (the same rule as sindresorhus/awesome);
//! - it has commits on at least `MIN_ACTIVE_DAYS` different days, so a repo created and pushed in
//!   one sitting does not count as established.
//!
//! A project with at least `MIN_STARS` stars passes either way.
//!
//! The result is a label on the pull request rather than a failed check, because
//! it's a prompt for a maintainer's judgment and it changes as the project ages.
//! A failed run means the check itself broke.
//!
//! Pass a pull request number to check it, or nothing to check every open pull
//! request labeled `STILL_BAKING` again. Labels and comments are only written in
//! GitHub Actions, so it's safe to run locally:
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
use octocrab::models::pulls::PullRequest;
use octocrab::models::repos::RepoCommit;
use octocrab::params::State;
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

/// Set by this check while a project is too new.
const STILL_BAKING: &str = "still baking";
/// Set by this check when an entry doesn't link to GitHub, so it can't be measured.
const NEEDS_MANUAL_CHECK: &str = "needs manual check";
/// Set by a maintainer to list a project anyway. Clears the other two.
const EXCEPTION: &str = "exception";

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let token = env::var("GITHUB_TOKEN").context("GITHUB_TOKEN is not set")?;
    let github = Octocrab::builder().personal_token(token).build()?;
    match env::args().nth(1) {
        Some(number) => {
            let number = number.parse().context("not a pull request number")?;
            check_pull_request(&github, number).await
        }
        None => recheck_baking(&github).await,
    }
}

/// Checks the entries a pull request adds, writes a table of the results to the
/// job summary, and updates the labels and comment on the pull request.
async fn check_pull_request(github: &Octocrab, number: u64) -> Result<()> {
    let review = review(github, number).await?;
    if review.is_empty() {
        println!("No new entries in README.md.");
    } else {
        write_summary(&review)?;
        print_warnings(&review);
    }
    publish(github, number, &review).await
}

/// Checks every open pull request that is still baking again. One that can't be
/// checked doesn't stop the others, but fails the run at the end.
async fn recheck_baking(github: &Octocrab) -> Result<()> {
    let mut failures = 0;
    for number in baking_pull_requests(github).await? {
        if let Err(error) = recheck(github, number).await {
            println!("::error::Could not check #{number} again: {error:#}");
            failures += 1;
        }
    }
    if failures > 0 {
        bail!("{} could not be checked", plural(failures, "pull request"));
    }
    Ok(())
}

async fn baking_pull_requests(github: &Octocrab) -> Result<Vec<u64>> {
    let pulls = github.pulls("ratatui", "awesome-ratatui");
    let first_page = pulls.list().state(State::Open).per_page(100).send().await?;
    let open = github.all_pages(first_page).await?;
    let baking = open
        .iter()
        .filter(|pr| label_names(pr).iter().any(|name| name == STILL_BAKING));
    Ok(baking.map(|pr| pr.number).collect())
}

/// Updates the pull request only if it has finished baking. Otherwise the
/// comment's day counts would be edited daily, which bumps the pull request to
/// the top of the list each time.
async fn recheck(github: &Octocrab, number: u64) -> Result<()> {
    let review = review(github, number).await?;
    if review.is_baking() {
        println!("#{number} is still baking.");
        return Ok(());
    }
    println!("#{number} has finished baking.");
    publish(github, number, &review).await
}

/// What the check found out about a pull request.
struct Review {
    results: Vec<RepoResult>,
    /// Links that aren't on GitHub, so they can't be measured.
    others: Vec<String>,
    /// The labels the pull request had before this check.
    labels: Vec<String>,
}

impl Review {
    fn is_empty(&self) -> bool {
        self.results.is_empty() && self.others.is_empty()
    }

    fn is_baking(&self) -> bool {
        !self.is_exception() && !self.unbaked().is_empty()
    }

    fn needs_manual_check(&self) -> bool {
        !self.is_exception() && !self.others.is_empty()
    }

    fn is_exception(&self) -> bool {
        self.has_label(EXCEPTION)
    }

    fn has_label(&self, label: &str) -> bool {
        self.labels.iter().any(|name| name == label)
    }

    /// The projects that break a rule.
    fn unbaked(&self) -> Vec<&RepoResult> {
        let results = self.results.iter();
        results
            .filter(|result| !result.problems.is_empty())
            .collect()
    }
}

/// Measures each project that a pull request adds, as of now.
async fn review(github: &Octocrab, number: u64) -> Result<Review> {
    let pulls = github.pulls("ratatui", "awesome-ratatui");
    let pr = pulls.get(number).await?;
    let patch = readme_patch(github, &pulls, number).await?;
    let (repos, others) = new_entries(&patch);

    let now = Timestamp::now();
    let mut results = Vec::new();
    for (owner, repo) in repos {
        results.push(check_repo(github, owner, repo, now).await?);
    }
    Ok(Review {
        results,
        others: others.into_iter().map(String::from).collect(),
        labels: label_names(&pr),
    })
}

fn label_names(pr: &PullRequest) -> Vec<String> {
    let labels = pr.labels.iter().flatten();
    labels.map(|label| label.name.clone()).collect()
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

/// Measures how old and how active a repository is as of `now`, and lists the
/// rules it breaks.
async fn check_repo(
    github: &Octocrab,
    owner: &str,
    repo: &str,
    now: Timestamp,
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
    let age = now.duration_since(started_at);
    let age_days = age.as_hours() / 24;
    let active_days = count_active_days(&repos, now).await?;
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
fn write_summary(review: &Review) -> Result<()> {
    let summary = summary(review);
    match env::var("GITHUB_STEP_SUMMARY") {
        Ok(path) => fs::write(path, summary)?,
        Err(_) => print!("{summary}"),
    }
    Ok(())
}

/// Formats the results as a Markdown table, with the rule underneath so a
/// contributor whose project is too new can see what's expected. Links that aren't
/// on GitHub get a row asking for a manual check.
fn summary(review: &Review) -> String {
    let status = if review.is_exception() {
        "A maintainer made an exception for this pull request."
    } else if review.is_baking() {
        "Some projects need more time. We'll check again every day. If you think we've missed something, tell us in a comment."
    } else if review.needs_manual_check() {
        "All GitHub projects meet the listing criteria. Non-GitHub links need manual review below. Thanks for contributing!"
    } else {
        "All checked projects meet the listing criteria. Thanks for contributing!"
    };
    let checked = review.results.iter().map(summary_row);
    let unchecked = review
        .others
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
        {MIN_ACTIVE_DAYS} different days, or have at least {MIN_STARS} stars. A maintainer can still
        make an exception. See [Let it bake]({LET_IT_BAKE_URL}) for why.
    "}
}

/// Shows what needs attention as annotations on the check.
fn print_warnings(review: &Review) {
    for result in review.unbaked() {
        let problems = result.problems.join("; ");
        println!("::warning::{} is still baking: {problems}.", result.name);
    }
    for url in &review.others {
        println!("::warning::{url} is not a GitHub link, so check its age by hand.");
    }
}

/// Updates the labels and comment on the pull request. Does nothing outside
/// GitHub Actions. The labels are the result of this check, so failing to set
/// them is an error. The comment only explains them.
async fn publish(github: &Octocrab, number: u64, review: &Review) -> Result<()> {
    if env::var("GITHUB_ACTIONS").as_deref() != Ok("true") {
        return Ok(());
    }
    sync_labels(github, number, review).await?;
    if let Err(error) = sync_pr_comment(github, number, review).await {
        println!("::warning::Could not post the pull request comment: {error:#}");
    }
    Ok(())
}

/// Adds or removes the labels this check owns, and leaves any others alone.
async fn sync_labels(github: &Octocrab, number: u64, review: &Review) -> Result<()> {
    let issues = github.issues("ratatui", "awesome-ratatui");
    let wanted_labels = [
        (STILL_BAKING, review.is_baking()),
        (NEEDS_MANUAL_CHECK, review.needs_manual_check()),
    ];
    for (label, wanted) in wanted_labels {
        match (wanted, review.has_label(label)) {
            (true, false) => {
                issues.add_labels(number, &[label.to_string()]).await?;
            }
            (false, true) => {
                issues.remove_label(number, label).await?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Posts a comment explaining why a project needs to bake, or updates the
/// existing one when the check is rerun. Once the project is ready, or a
/// maintainer makes an exception, the existing comment is updated to say so.
async fn sync_pr_comment(github: &Octocrab, number: u64, review: &Review) -> Result<()> {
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

    let body = pr_comment_body(review);
    if let Some(comment_id) = existing {
        issues.update_comment(comment_id, &body).await?;
    } else if review.is_baking() {
        issues.create_comment(number, &body).await?;
    }
    Ok(())
}

/// Builds the comment shown on the pull request while a project is baking, or
/// once one that was baking is ready.
fn pr_comment_body(review: &Review) -> String {
    let mut body = format!("{PR_COMMENT_MARKER}\n\n");
    if review.is_exception() {
        body.push_str("A maintainer made an exception here, so there's no need to wait. 🧀\n");
        return body;
    }

    let unbaked = review.unbaked();
    if unbaked.is_empty() {
        body.push_str("Thanks for your patience! This has finished baking, so it's ready for a maintainer to look at. 🧀\n");
    } else {
        if unbaked.len() == 1 {
            body.push_str("Thanks for sharing this! We're going to let it bake a little longer before listing it:\n\n");
        } else {
            body.push_str("Thanks for sharing these! We're going to let some of them bake a little longer before listing them:\n\n");
        }
        for result in unbaked {
            body.push_str(&format!(
                "- **{}**: {}.\n",
                result.name,
                result.problems.join("; ")
            ));
        }
        body.push_str(&baking_advice());
    }
    if !review.others.is_empty() {
        body.push_str("\nWe can't automatically check these non-GitHub links, so a maintainer will review them:\n");
        for url in &review.others {
            // The link is the contributor's text, so show it as code. That stops it from
            // mentioning people or adding its own formatting to a comment we post.
            body.push_str(&format!("- `{}`\n", url.replace('`', "")));
        }
    }
    body
}

/// Explains why projects need to bake, how to ask for an exception, and what
/// happens next. The longer version is in contributing.md.
fn baking_advice() -> String {
    formatdoc! {"

        People use this list to find things they can use, build on or learn from, so we look for signs that a project will stick around. A script can't really tell, so it uses rough proxies: {MIN_AGE_DAYS} days old with commits on {MIN_ACTIVE_DAYS} different days, or {MIN_STARS} stars. It's not a verdict on your project or how you made it. [More about why]({LET_IT_BAKE_URL}).

        **Think we've missed something?** Tell us here. Who uses it, what's new about it, or what others could learn from it all help, and a maintainer will take a look.

        **Otherwise, there's nothing you need to do.** We'll check again every day, and update this comment once it's ready for a maintainer to look at. In the meantime, the [Discord]({DISCORD_URL}), [forum]({FORUM_URL}) and [r/ratatui]({REDDIT_URL}) are good places to get feedback, meet people working on similar things, and maybe find someone to build with.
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
        problems => format!("⏳ {}", problems.join("; ")),
    };
    format!(
        "| {link} | {age} | {} | {} | {verdict} |\n",
        active_days, result.stars
    )
}

/// Formats a count with a word, adding "s" unless the count is 1: `1 day`, `5 days`.
fn plural(count: i64, word: &str) -> String {
    let suffix = if count == 1 { "" } else { "s" };
    format!("{count} {word}{suffix}")
}
