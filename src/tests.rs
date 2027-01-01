use indoc::indoc;
use serde_json::{Value, json};
use wiremock::matchers::{body_json, body_string_contains, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;

const COMMITS_PATH: &str = "/repos/owner/repo/commits";
const COMMENTS_PATH: &str = "/repos/ratatui/awesome-ratatui/issues/1/comments";
const LABELS_PATH: &str = "/repos/ratatui/awesome-ratatui/issues/1/labels";
const FILES_PATH: &str = "/repos/ratatui/awesome-ratatui/pulls/1/files";

#[test]
fn new_entries_splits_github_and_other_links() {
    let patch = indoc! {"
        @@ -1,2 +1,4 @@
         - [existing](https://github.com/owner/existing) - Already listed.
        +- [new](https://github.com/owner/new) - New.
        +- [crate](https://crates.io/crates/crate) - Not on GitHub.
        +Some text with a [link](https://github.com/owner/text).
    "};
    let (repos, others) = new_entries(patch);
    assert_eq!(repos, [("owner", "new")]);
    assert_eq!(others, ["https://crates.io/crates/crate"]);
}

#[test]
fn new_entries_skips_removed_entries() {
    assert_no_new_entries("-- [old](https://github.com/owner/old) - Old.");
}

#[test]
fn new_entries_skips_moved_entries() {
    assert_no_new_entries(indoc! {"
        -- [app](https://github.com/owner/app) - An app.
         - [other](https://github.com/owner/other) - Another app.
        +- [app](https://github.com/owner/app) - An app.
    "});
}

#[test]
fn new_entries_skips_entries_with_a_new_name() {
    assert_no_new_entries(indoc! {"
        -- [app](https://github.com/owner/app) - An app.
        +- [App](https://github.com/owner/app) - An app.
    "});
}

#[test]
fn new_entries_skips_entries_with_a_new_link() {
    assert_no_new_entries(indoc! {"
        -- [app](https://github.com/old-owner/app) - An app.
        +- [app](https://github.com/new-owner/app) - An app.
    "});
}

/// Moving an entry up the list puts the added line before the removed one.
#[test]
fn new_entries_ignores_the_order_of_lines() {
    assert_no_new_entries(indoc! {"
        +- [app](https://github.com/new-owner/app) - An app.
        -- [app](https://github.com/old-owner/app) - An app.
    "});
}

#[test]
fn new_entries_keeps_entries_that_replace_a_different_one() {
    let patch = indoc! {"
        -- [old](https://github.com/owner/old) - Old.
        +- [new](https://github.com/owner/new) - New.
    "};
    let (repos, others) = new_entries(patch);
    assert_eq!(repos, [("owner", "new")]);
    assert!(others.is_empty());
}

#[track_caller]
fn assert_no_new_entries(patch: &str) {
    let (repos, others) = new_entries(patch);
    assert!(repos.is_empty(), "unexpected repos: {repos:?}");
    assert!(others.is_empty(), "unexpected links: {others:?}");
}

#[test]
fn parse_entry_reads_name_and_link() {
    let expected = Some(("app", "https://github.com/owner/app"));
    assert_eq!(
        parse_entry("- [app](https://github.com/owner/app) - An app."),
        expected
    );
    assert_eq!(
        parse_entry("  - [app](https://github.com/owner/app)"),
        expected
    );
}

#[test]
fn parse_entry_rejects_other_lines() {
    assert_eq!(parse_entry(""), None);
    assert_eq!(parse_entry("## Heading"), None);
    assert_eq!(parse_entry("- plain item"), None);
    assert_eq!(parse_entry("- [name] without a link"), None);
    assert_eq!(parse_entry("- [name](https://unclosed.example"), None);
}

#[test]
fn github_repo_reads_owner_and_repo() {
    let expected = Some(("owner", "repo"));
    assert_eq!(github_repo("https://github.com/owner/repo"), expected);
    assert_eq!(github_repo("https://github.com/owner/repo/"), expected);
    assert_eq!(github_repo("https://github.com/owner/repo.git"), expected);
    assert_eq!(
        github_repo("https://github.com/owner/repo/tree/main"),
        expected
    );
    assert_eq!(github_repo("https://github.com/owner/repo?tab=x"), expected);
    assert_eq!(
        github_repo("https://github.com/owner/repo#readme"),
        expected
    );
}

#[test]
fn github_repo_rejects_other_links() {
    assert_eq!(github_repo("https://crates.io/crates/repo"), None);
    assert_eq!(github_repo("https://github.com/owner"), None);
    assert_eq!(github_repo("https://github.com/owner/"), None);
    assert_eq!(github_repo("https://github.com//repo"), None);
    assert_eq!(github_repo("https://github.com.example/owner/repo"), None);
}

#[test]
fn list_problems_passes_at_the_limits() {
    let problems = list_problems(MIN_AGE_DAYS, MIN_ACTIVE_DAYS, 0);
    assert!(problems.is_empty());
}

#[test]
fn list_problems_reports_each_rule() {
    assert_eq!(list_problems(29, 5, 49), ["only 29 days old"]);
    assert_eq!(list_problems(30, 4, 49), ["commits on only 4 days"]);
    assert_eq!(
        list_problems(1, 1, 0),
        ["only 1 day old", "commits on only 1 day"]
    );
}

#[test]
fn list_problems_passes_with_enough_stars() {
    assert!(list_problems(0, 0, MIN_STARS).is_empty());
}

#[test]
fn summary_row_shows_a_passing_project() {
    assert_eq!(
        summary_row(&passing()),
        "| [owner/good](https://github.com/owner/good) | 40 days | 5+ | 3 | ✅ |\n"
    );
}

#[test]
fn summary_row_shows_problems() {
    assert_eq!(
        summary_row(&failing("owner/bad")),
        "| [owner/bad](https://github.com/owner/bad) | 1 day | 2 | 0 | ⏳ only 1 day old; commits on only 2 days |\n"
    );
}

#[test]
fn summary_row_shows_dashes_when_stars_skip_the_checks() {
    let popular = RepoResult {
        age_days: None,
        active_days: None,
        stars: 50,
        ..passing()
    };
    assert_eq!(
        summary_row(&popular),
        "| [owner/good](https://github.com/owner/good) | — | — | 50 | ✅ |\n"
    );
}

#[test]
fn summary_status_matches_the_results() {
    let link = ["https://example.com"];
    let all_pass = "All checked projects meet the listing criteria.";
    let needs_review = "Non-GitHub links need manual review below.";
    let needs_time = "Some projects need more time.";

    assert!(summary(&review([passing()], [])).contains(all_pass));
    assert!(summary(&review([passing()], link)).contains(needs_review));
    assert!(summary(&review([passing(), failing("owner/bad")], [])).contains(needs_time));
    assert!(summary(&review([failing("owner/bad")], link)).contains(needs_time));
}

#[test]
fn summary_lists_projects_and_then_other_links() {
    let summary = summary(&review([passing()], ["https://example.com"]));
    let rows = indoc! {"
        | --- | --- | --- | --- | --- |
        | [owner/good](https://github.com/owner/good) | 40 days | 5+ | 3 | ✅ |
        | https://example.com | | | | ⚠️ not on GitHub, check by hand |

        Let it bake:"};
    assert!(summary.contains(rows), "{summary}");
}

#[test]
fn comment_lists_only_failed_projects() {
    let body = pr_comment_body(&review([passing(), failing("owner/bad")], []));
    assert!(body.starts_with(PR_COMMENT_MARKER));
    assert!(body.contains("let it bake a little longer"), "{body}");
    assert!(body.contains("- **owner/bad**: only 1 day old; commits on only 2 days.\n"));
    assert!(!body.contains("owner/good"));
    assert!(!body.contains("non-GitHub"));
}

#[test]
fn comment_uses_plural_for_several_failed_projects() {
    let body = pr_comment_body(&review([failing("owner/one"), failing("owner/two")], []));
    assert!(
        body.contains("let some of them bake a little longer"),
        "{body}"
    );
    assert!(body.contains("- **owner/one**"));
    assert!(body.contains("- **owner/two**"));
}

#[test]
fn comment_explains_the_wait_and_what_to_do_next() {
    let body = pr_comment_body(&review([failing("owner/bad")], []));
    let after_list = "only 2 days.\n\nPeople use this list";
    assert!(body.contains(after_list), "{body}");
    assert!(
        body.contains("\n\n**Think we've missed something?** "),
        "{body}"
    );
    assert!(
        body.contains("\n\n**Otherwise, there's nothing you need to do.**"),
        "{body}"
    );
    assert!(body.contains("30 days old with commits on 5 different days, or 50 stars"));
    assert!(body.contains("[r/ratatui](https://www.reddit.com/r/ratatui/)"));
}

#[test]
fn comment_says_when_a_project_is_ready() {
    let body = pr_comment_body(&review([passing()], []));
    assert!(body.starts_with(PR_COMMENT_MARKER));
    assert!(body.contains("finished baking"));
    assert!(!body.contains("rough proxies"));
}

#[test]
fn comment_shows_other_links_as_code() {
    let links = ["https://example.com", "`@someone` **bold**"];
    let body = pr_comment_body(&review([failing("owner/bad")], links));
    assert!(body.contains("- `https://example.com`\n"));
    assert!(body.contains("- `@someone **bold**`\n"), "{body}");
}

#[test]
fn comment_says_when_a_maintainer_makes_an_exception() {
    let body = pr_comment_body(&exception());
    assert!(body.starts_with(PR_COMMENT_MARKER));
    assert!(body.contains("made an exception"));
    assert!(!body.contains("owner/bad"));
    assert!(!body.contains("example.com"));
}

#[test]
fn review_status_follows_the_results() {
    let ready = review([passing()], []);
    assert!(!ready.is_baking() && !ready.needs_manual_check());

    let baking = review([passing(), failing("owner/bad")], []);
    assert!(baking.is_baking() && !baking.needs_manual_check());

    let unmeasured = review([passing()], ["https://example.com"]);
    assert!(!unmeasured.is_baking() && unmeasured.needs_manual_check());

    assert!(!exception().is_baking() && !exception().needs_manual_check());
}

#[test]
fn plural_adds_s_unless_one() {
    assert_eq!(plural(0, "day"), "0 days");
    assert_eq!(plural(1, "day"), "1 day");
    assert_eq!(plural(2, "day"), "2 days");
}

#[tokio::test]
async fn check_repo_passes_an_established_project() {
    let server = MockServer::start().await;
    mock_repo(&server, "2026-01-01T00:00:00Z", 3).await;
    mock_first_commit(&server, "2026-01-02T00:00:00Z").await;
    let days = [
        "2026-01-02",
        "2026-01-03",
        "2026-01-04",
        "2026-01-05",
        "2026-01-06",
    ];
    mock_commit_page(&server, 1, &days.map(noon)).await;

    let result = check(&server).await.unwrap();
    assert_eq!(result.name, "owner/repo");
    assert_eq!(result.age_days, Some(58));
    assert_eq!(result.active_days, Some(5));
    assert_eq!(result.stars, 3);
    assert!(result.problems.is_empty());
}

/// A repository can be created long after its first commit, for example when
/// older work is pushed to GitHub.
#[tokio::test]
async fn check_repo_counts_age_from_creation_if_later() {
    let server = MockServer::start().await;
    mock_repo(&server, "2026-02-19T00:00:00Z", 0).await;
    mock_first_commit(&server, "2025-01-01T00:00:00Z").await;
    mock_commit_page(&server, 1, &[noon("2025-01-01")]).await;
    mock_commit_page(&server, 2, &[]).await;

    let result = check(&server).await.unwrap();
    assert_eq!(result.age_days, Some(10));
    assert_eq!(
        result.problems,
        ["only 10 days old", "commits on only 1 day"]
    );
}

/// No commit requests are mocked, so this fails if the check makes any.
#[tokio::test]
async fn check_repo_skips_commits_with_enough_stars() {
    let server = MockServer::start().await;
    mock_repo(&server, "2026-02-28T00:00:00Z", MIN_STARS).await;

    let result = check(&server).await.unwrap();
    assert_eq!(result.stars, MIN_STARS);
    assert_eq!(result.age_days, None);
    assert_eq!(result.active_days, None);
    assert!(result.problems.is_empty());
}

#[tokio::test]
async fn check_repo_fails_when_the_repo_is_missing() {
    let server = MockServer::start().await;
    assert!(check(&server).await.is_err());
}

#[tokio::test]
async fn first_commit_is_on_the_last_page() {
    let server = MockServer::start().await;
    let last_page = format!(
        "<{}{COMMITS_PATH}?per_page=1&page=7>; rel=\"last\"",
        server.uri()
    );
    let newest = ResponseTemplate::new(200)
        .insert_header("link", last_page.as_str())
        .set_body_json([commit("2026-02-01T00:00:00Z")]);
    let oldest = ResponseTemplate::new(200).set_body_json([commit("2026-01-01T00:00:00Z")]);
    Mock::given(path(COMMITS_PATH))
        .and(query_param("page", "7"))
        .respond_with(oldest)
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(path(COMMITS_PATH))
        .respond_with(newest)
        .mount(&server)
        .await;

    let first = first_commit_date(&client(&server).repos("owner", "repo")).await;
    assert_eq!(first.unwrap(), date("2026-01-01T00:00:00Z"));
}

#[tokio::test]
async fn first_commit_fails_without_commits() {
    let server = MockServer::start().await;
    Mock::given(path(COMMITS_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .mount(&server)
        .await;

    let first = first_commit_date(&client(&server).repos("owner", "repo")).await;
    assert_error(first, "repository has no commits");
}

#[tokio::test]
async fn active_days_counts_each_day_once_across_pages() {
    let server = MockServer::start().await;
    let first_page = ["2026-01-03T09:00:00Z", "2026-01-03T18:00:00Z"].map(String::from);
    let second_page = ["2026-01-03T01:00:00Z", "2026-01-02T12:00:00Z"].map(String::from);
    mock_commit_page(&server, 1, &first_page).await;
    mock_commit_page(&server, 2, &second_page).await;
    mock_commit_page(&server, 3, &[]).await;

    assert_eq!(active_days(&server).await, 2);
}

/// Page 2 isn't mocked, so this fails if the check asks for it.
#[tokio::test]
async fn active_days_stops_once_there_are_enough() {
    let server = MockServer::start().await;
    let days = [
        "2026-01-01",
        "2026-01-02",
        "2026-01-03",
        "2026-01-04",
        "2026-01-05",
    ];
    mock_commit_page(&server, 1, &days.map(noon)).await;

    assert_eq!(active_days(&server).await, MIN_ACTIVE_DAYS);
}

#[tokio::test]
async fn active_days_only_asks_for_commits_before_now() {
    let server = MockServer::start().await;
    mock_commit_page(&server, 1, &[]).await;
    active_days(&server).await;

    let requests = server.received_requests().await.unwrap();
    let until = requests[0]
        .url
        .query_pairs()
        .find(|(name, _)| name == "until")
        .map(|(_, value)| date(&value));
    assert_eq!(until, Some(now()));
}

#[tokio::test]
async fn readme_patch_finds_readme_on_a_later_page() {
    let server = MockServer::start().await;
    let next_page = format!("<{}/next-files>; rel=\"next\"", server.uri());
    let first_page = ResponseTemplate::new(200)
        .insert_header("link", next_page.as_str())
        .set_body_json([file("docs/README.md", Some("+wrong"))]);
    let second_page = ResponseTemplate::new(200).set_body_json([file("README.md", Some("+right"))]);
    mount(&server, "GET", FILES_PATH, first_page).await;
    mount(&server, "GET", "/next-files", second_page).await;

    assert_eq!(patch(&server).await.unwrap(), "+right");
}

#[tokio::test]
async fn readme_patch_fails_without_a_readme_change() {
    let server = MockServer::start().await;
    let files = ResponseTemplate::new(200).set_body_json([file("Cargo.toml", Some("+x"))]);
    mount(&server, "GET", FILES_PATH, files).await;

    let expected = "pull request doesn't change README.md";
    assert_error(patch(&server).await, expected);
}

#[tokio::test]
async fn readme_patch_fails_when_the_diff_is_too_large() {
    let server = MockServer::start().await;
    let files = ResponseTemplate::new(200).set_body_json([file("README.md", None)]);
    mount(&server, "GET", FILES_PATH, files).await;

    let expected = "README.md diff is too large for GitHub to include";
    assert_error(patch(&server).await, expected);
}

#[tokio::test]
async fn sync_creates_a_comment_for_a_first_failure() {
    let server = MockServer::start().await;
    mock_comments(&server, &[]).await;
    expect_comment_write(&server, COMMENTS_PATH, "bake a little longer").await;

    sync(&server, [failing("owner/bad")]).await;
}

#[tokio::test]
async fn sync_updates_the_comment_for_another_failure() {
    let server = MockServer::start().await;
    mock_comments(&server, &[our_comment()]).await;
    expect_comment_write(&server, &comment_path(), "bake a little longer").await;

    sync(&server, [failing("owner/bad")]).await;
}

#[tokio::test]
async fn sync_updates_the_comment_once_the_check_passes() {
    let server = MockServer::start().await;
    mock_comments(&server, &[our_comment()]).await;
    expect_comment_write(&server, &comment_path(), "finished baking").await;

    sync(&server, [passing()]).await;
}

#[tokio::test]
async fn labels_are_added_when_needed() {
    let server = MockServer::start().await;
    expect_label_added(&server, STILL_BAKING).await;
    expect_label_added(&server, NEEDS_MANUAL_CHECK).await;

    let review = review([failing("owner/bad")], ["https://example.com"]);
    sync_labels(&client(&server), 1, &review).await.unwrap();
}

#[tokio::test]
async fn labels_are_removed_once_a_project_is_ready() {
    let server = MockServer::start().await;
    expect_label_removed(&server, "still%20baking").await;
    expect_label_removed(&server, "needs%20manual%20check").await;

    let review = Review {
        labels: label_list(&[STILL_BAKING, "bug", NEEDS_MANUAL_CHECK]),
        ..review([passing()], [])
    };
    sync_labels(&client(&server), 1, &review).await.unwrap();
}

#[tokio::test]
async fn labels_are_removed_for_an_exception() {
    let server = MockServer::start().await;
    expect_label_removed(&server, "still%20baking").await;

    let review = Review {
        labels: label_list(&[STILL_BAKING, EXCEPTION]),
        ..exception()
    };
    sync_labels(&client(&server), 1, &review).await.unwrap();
}

/// No writes are mocked, so this fails if the check changes a label.
#[tokio::test]
async fn labels_are_left_alone_when_they_are_right() {
    let server = MockServer::start().await;
    let baking = Review {
        labels: label_list(&[STILL_BAKING]),
        ..review([failing("owner/bad")], [])
    };
    sync_labels(&client(&server), 1, &baking).await.unwrap();

    let ready = review([passing()], []);
    sync_labels(&client(&server), 1, &ready).await.unwrap();
}

#[tokio::test]
async fn baking_pull_requests_finds_labeled_ones_on_every_page() {
    let server = MockServer::start().await;
    let next_page = format!("<{}/next-pulls>; rel=\"next\"", server.uri());
    let first_page = ResponseTemplate::new(200)
        .insert_header("link", next_page.as_str())
        .set_body_json([pull(1, &[STILL_BAKING]), pull(2, &["bug"])]);
    let second_page =
        ResponseTemplate::new(200).set_body_json([pull(3, &[]), pull(4, &["bug", STILL_BAKING])]);
    Mock::given(path("/repos/ratatui/awesome-ratatui/pulls"))
        .and(query_param("state", "open"))
        .respond_with(first_page)
        .mount(&server)
        .await;
    mount(&server, "GET", "/next-pulls", second_page).await;

    let baking = baking_pull_requests(&client(&server)).await;
    assert_eq!(baking.unwrap(), [1, 4]);
}

/// Neither pull request can be read, but the second must still be tried after the
/// first fails.
#[tokio::test]
async fn recheck_continues_after_a_failure() {
    let server = MockServer::start().await;
    let open = [pull(1, &[STILL_BAKING]), pull(2, &[STILL_BAKING])];
    let response = ResponseTemplate::new(200).set_body_json(open);
    mount(
        &server,
        "GET",
        "/repos/ratatui/awesome-ratatui/pulls",
        response,
    )
    .await;
    Mock::given(path("/repos/ratatui/awesome-ratatui/pulls/2"))
        .respond_with(ResponseTemplate::new(404))
        .expect(1)
        .mount(&server)
        .await;

    let rechecked = recheck_baking(&client(&server)).await;
    assert_error(rechecked, "2 pull requests could not be checked");
}

#[tokio::test]
async fn review_measures_projects_as_of_now() {
    let server = MockServer::start().await;
    let response = ResponseTemplate::new(200).set_body_json(pull(1, &["bug"]));
    mount(
        &server,
        "GET",
        "/repos/ratatui/awesome-ratatui/pulls/1",
        response,
    )
    .await;
    let patch = "+- [app](https://github.com/owner/repo) - An app.";
    let files = ResponseTemplate::new(200).set_body_json([file("README.md", Some(patch))]);
    mount(&server, "GET", FILES_PATH, files).await;
    let yesterday = Timestamp::now() - jiff::SignedDuration::from_hours(25);
    mock_repo(&server, &yesterday.to_string(), 0).await;
    mock_first_commit(&server, "2025-01-01T00:00:00Z").await;
    mock_commit_page(&server, 1, &[noon("2025-01-01")]).await;
    mock_commit_page(&server, 2, &[]).await;

    let review = super::review(&client(&server), 1).await.unwrap();
    assert_eq!(review.results[0].age_days, Some(1));
    assert_eq!(review.labels, ["bug"]);
    assert!(review.is_baking());
}

/// No writes are mocked, so this fails if the check tries to comment.
#[tokio::test]
async fn sync_does_not_comment_when_the_check_always_passed() {
    let server = MockServer::start().await;
    mock_comments(&server, &[]).await;

    sync(&server, [passing()]).await;
}

/// Someone can copy our marker, or the bot can post another comment. Neither is
/// ours to update.
#[tokio::test]
async fn sync_leaves_other_comments_alone() {
    let server = MockServer::start().await;
    let copied = comment(1, "someone", PR_COMMENT_MARKER);
    let unrelated = comment(2, "github-actions[bot]", "Something else");
    mock_comments(&server, &[copied, unrelated]).await;
    expect_comment_write(&server, COMMENTS_PATH, "bake a little longer").await;

    sync(&server, [failing("owner/bad")]).await;
}

#[tokio::test]
async fn sync_finds_the_comment_on_a_later_page() {
    let server = MockServer::start().await;
    let next_page = format!("<{}/next-comments>; rel=\"next\"", server.uri());
    let first_page = ResponseTemplate::new(200)
        .insert_header("link", next_page.as_str())
        .set_body_json([comment(1, "someone", "Nice!")]);
    let second_page = ResponseTemplate::new(200).set_body_json([our_comment()]);
    mount(&server, "GET", COMMENTS_PATH, first_page).await;
    mount(&server, "GET", "/next-comments", second_page).await;
    expect_comment_write(&server, &comment_path(), "bake a little longer").await;

    sync(&server, [failing("owner/bad")]).await;
}

fn review<const R: usize, const L: usize>(results: [RepoResult; R], links: [&str; L]) -> Review {
    Review {
        results: results.into(),
        others: links.map(String::from).into(),
        labels: Vec::new(),
    }
}

/// A pull request that would need both labels if it weren't an exception.
fn exception() -> Review {
    Review {
        labels: label_list(&[EXCEPTION]),
        ..review([failing("owner/bad")], ["https://example.com"])
    }
}

fn label_list(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn passing() -> RepoResult {
    RepoResult {
        name: "owner/good".to_string(),
        age_days: Some(40),
        active_days: Some(5),
        stars: 3,
        problems: Vec::new(),
    }
}

fn failing(name: &str) -> RepoResult {
    RepoResult {
        name: name.to_string(),
        age_days: Some(1),
        active_days: Some(2),
        stars: 0,
        problems: list_problems(1, 2, 0),
    }
}

#[track_caller]
fn assert_error<T>(result: Result<T>, expected: &str) {
    let error = result.err().expect("expected an error");
    assert_eq!(error.to_string(), expected);
}

fn client(server: &MockServer) -> Octocrab {
    let builder = Octocrab::builder().base_uri(server.uri()).unwrap();
    builder.build().unwrap()
}

async fn check(server: &MockServer) -> Result<RepoResult> {
    check_repo(&client(server), "owner", "repo", now()).await
}

async fn active_days(server: &MockServer) -> i64 {
    let github = client(server);
    let repos = github.repos("owner", "repo");
    count_active_days(&repos, now()).await.unwrap()
}

async fn patch(server: &MockServer) -> Result<String> {
    let github = client(server);
    let pulls = github.pulls("ratatui", "awesome-ratatui");
    readme_patch(&github, &pulls, 1).await
}

async fn sync(server: &MockServer, results: [RepoResult; 1]) {
    let synced = sync_pr_comment(&client(server), 1, &review(results, [])).await;
    synced.unwrap();
}

/// The date that ages are measured from.
fn now() -> Timestamp {
    date("2026-03-01T00:00:00Z")
}

fn date(value: &str) -> Timestamp {
    value.parse().unwrap()
}

fn noon(day: &str) -> String {
    format!("{day}T12:00:00Z")
}

async fn mount(server: &MockServer, verb: &str, url_path: &str, response: ResponseTemplate) {
    Mock::given(method(verb))
        .and(path(url_path))
        .respond_with(response)
        .mount(server)
        .await;
}

async fn mock_repo(server: &MockServer, created_at: &str, stars: u32) {
    let repo = json!({
        "id": 1,
        "name": "repo",
        "full_name": "owner/repo",
        "url": "https://api.github.com/repos/owner/repo",
        "created_at": created_at,
        "stargazers_count": stars,
    });
    let response = ResponseTemplate::new(200).set_body_json(repo);
    mount(server, "GET", "/repos/owner/repo", response).await;
}

/// Mocks the request for one commit per page, as if the repository had only one.
async fn mock_first_commit(server: &MockServer, committed_at: &str) {
    Mock::given(path(COMMITS_PATH))
        .and(query_param("per_page", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json([commit(committed_at)]))
        .mount(server)
        .await;
}

async fn mock_commit_page(server: &MockServer, page: u32, dates: &[String]) {
    let commits: Vec<_> = dates.iter().map(|date| commit(date)).collect();
    Mock::given(path(COMMITS_PATH))
        .and(query_param("per_page", "100"))
        .and(query_param("page", page.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(commits))
        .mount(server)
        .await;
}

async fn mock_comments(server: &MockServer, comments: &[Value]) {
    let response = ResponseTemplate::new(200).set_body_json(comments);
    mount(server, "GET", COMMENTS_PATH, response).await;
}

/// Expects exactly one request that writes a comment containing `text`. The mock
/// server checks this when it is dropped at the end of the test. Octocrab uses
/// POST for updates as well as new comments, so only the path differs.
async fn expect_comment_write(server: &MockServer, url_path: &str, text: &str) {
    Mock::given(method("POST"))
        .and(path(url_path))
        .and(body_string_contains(text))
        .respond_with(ResponseTemplate::new(200).set_body_json(our_comment()))
        .expect(1)
        .mount(server)
        .await;
}

async fn expect_label_added(server: &MockServer, label: &str) {
    Mock::given(method("POST"))
        .and(path(LABELS_PATH))
        .and(body_json(json!({ "labels": [label] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(server)
        .await;
}

async fn expect_label_removed(server: &MockServer, encoded_label: &str) {
    Mock::given(method("DELETE"))
        .and(path(format!("{LABELS_PATH}/{encoded_label}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(server)
        .await;
}

fn comment_path() -> String {
    "/repos/ratatui/awesome-ratatui/issues/comments/42".to_string()
}

fn our_comment() -> Value {
    comment(42, "github-actions[bot]", PR_COMMENT_MARKER)
}

fn comment(id: u64, login: &str, body: &str) -> Value {
    json!({
        "id": id,
        "node_id": "",
        "url": "https://api.github.com/comment",
        "html_url": "https://github.com/comment",
        "body": body,
        "user": user(login),
        "created_at": "2026-03-01T00:00:00Z",
    })
}

fn pull(number: u64, labels: &[&str]) -> Value {
    let url = "https://api.github.com/pull";
    let label = |name: &&str| {
        json!({
            "id": 1,
            "node_id": "",
            "url": url,
            "name": name,
            "color": "ededed",
            "default": false,
        })
    };
    let labels: Vec<_> = labels.iter().map(label).collect();
    let branch = json!({ "ref": "main", "sha": "abc" });
    json!({
        "url": url,
        "id": number,
        "number": number,
        "labels": labels,
        "head": branch,
        "base": branch,
    })
}

fn user(login: &str) -> Value {
    let url = "https://api.github.com/user";
    json!({
        "login": login,
        "id": 1,
        "node_id": "",
        "avatar_url": url,
        "gravatar_id": "",
        "url": url,
        "html_url": url,
        "followers_url": url,
        "following_url": url,
        "gists_url": url,
        "starred_url": url,
        "subscriptions_url": url,
        "organizations_url": url,
        "repos_url": url,
        "events_url": url,
        "received_events_url": url,
        "type": "User",
        "site_admin": false,
    })
}

/// The author date is deliberately much older than the commit date, because only
/// the commit date should count.
fn commit(committed_at: &str) -> Value {
    let url = "https://api.github.com/commit";
    json!({
        "url": url,
        "sha": "abc",
        "node_id": "",
        "html_url": url,
        "comments_url": url,
        "commit": {
            "url": url,
            "author": { "name": "A", "email": "a@example.com", "date": "2001-01-01T00:00:00Z" },
            "committer": { "name": "A", "email": "a@example.com", "date": committed_at },
            "message": "Change",
            "tree": { "sha": "abc", "url": url },
            "comment_count": 0,
        },
        "author": null,
        "committer": null,
        "parents": [],
    })
}

fn file(filename: &str, patch: Option<&str>) -> Value {
    let url = "https://api.github.com/file";
    json!({
        "sha": "abc",
        "filename": filename,
        "status": "modified",
        "additions": 1,
        "deletions": 0,
        "changes": 1,
        "blob_url": url,
        "raw_url": url,
        "contents_url": url,
        "patch": patch,
    })
}
