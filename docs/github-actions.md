# GitHub Actions maintenance

This repo locks every GitHub Action its workflows use, so CI runs only the exact commits recorded
in the repo. It also checks the workflows with [arbitre](https://arbitre.jdx.dev).
[mise](https://mise.jdx.dev) installs that and the other tools that check the repo at locked
versions. This guide covers what that means, and what to do when you change a workflow, review a
Renovate PR, or see one of these checks fail.

## Why

Workflows run third-party actions with access to the repo's token. A tag like `v4` is a pointer that the action's owner, or anyone who takes
over their account, can move to different code. `.github/workflows/actions.lock` records the exact
commit behind every action, including the actions those actions call. GitHub runs those commits
and nothing else, and any change to them shows up as a diff you can review.

The lockfile doesn't cover:

- reusable workflows called at job level (`jobs.<id>.uses`). Keep those pinned to a full commit
  SHA with a `# vX.Y.Z` comment.
- container images. Pin those by `@sha256:` digest.
- anything an action downloads while it runs. The exception is the tools that `jdx/mise-action`
  installs, which `.config/mise.lock` covers.
- packages that a script downloads, such as `npx awesome-lint`.
- the runner image.

## How CI gates merges

`.github/workflows/check.yml` ends with one job named `required`, and that is the only
check that branch protection requires. It depends on every job that must pass, and it fails if
any of them failed, was cancelled, or was skipped. To make a new job block merges, add it to
`required`'s `needs:`. You don't need to change any repo settings.

The `lockfile` job runs `gh-actions-lock --verify`. It fails when the lockfile doesn't match the
workflows, or when a locked commit no longer checks out upstream.

The `workflows` job runs arbitre. It finds mistakes, such as a wrong input or a broken
expression, and security problems, such as script injection or a token with too many permissions.
It also runs [shellcheck](https://www.shellcheck.net) on the scripts in `run:` steps. It covers
what [actionlint](https://github.com/rhysd/actionlint) and [zizmor](https://docs.zizmor.sh) check,
so the repo doesn't run those as well. arbitre's
[comparison with zizmor](https://arbitre.jdx.dev/zizmor-parity) lists the differences.
In CI it also runs the online checks, which ask GitHub about each action, for example whether a
security advisory affects its version. `mise run check` skips those; run
`mise exec -- arbitre --online` to include them.

## Setup

You only need this to change the workflows or run the checks, not to add a project to the list.

[Install mise](https://mise.jdx.dev/getting-started.html), then run these in the repo:

```sh
mise trust
mise install
```

`.config/mise.toml` sets `locked = true`, so mise installs these tools only as `.config/mise.lock`
records them. CI does the same.

`gh-actions-lock` uses your GitHub login, so run `gh auth login` if you haven't. The new entries
check also needs [Rust](https://rustup.rs), and awesome-lint needs [Node.js](https://nodejs.org).
mise doesn't install those here.

## Common tasks

### Run the checks

```sh
mise run check
```

This runs the checks that CI requires, apart from two that need a PR or GitHub's data: the link
check, and running the new entries check on a real PR. `mise tasks` lists the checks, so you can run
one by itself, such as `mise run check:typos`.

Every new job needs a `timeout-minutes`. Use 5 unless the job needs longer. Most jobs take under a
minute, and only the daily link check has a longer limit.

### Add or change an action

1. Edit the `uses:` line. Use an exact release tag (`owner/action@v1.2.3`) when the action
   publishes one. Don't use major-only tags
   like `@v2`.
2. Run `mise run lock-actions`. It writes the new entry and doesn't change the existing ones.
3. Run `mise run check`.
4. Commit the workflow and `actions.lock` together. In the PR, say why you chose that ref.

### Change a tool version

Renovate normally does this. To do it by hand:

1. Edit the version in `.config/mise.toml`.
2. Run `mise lock`. It updates `.config/mise.lock` for every platform, not only yours.
3. Run `mise install` and `mise run check`, as a new version can add checks.
4. Commit `.config/mise.toml` and `.config/mise.lock` together.

For `gh-actions-lock`, also change `ghActionsLock` in `renovate.json`. Renovate uses that version to
update `actions.lock`, and a different version may write a different file.

### Review a Renovate PR

Renovate updates the workflow and `actions.lock` in the same PR, and `.config/mise.toml` and
`.config/mise.lock` in another. It merges minor and patch updates by itself once checks pass, and
leaves major updates for a maintainer. Before merging one, check:

- the release notes for the new version.
- that only the commit for the action being bumped changed in `actions.lock`.
- that `owner_id` and `repo_id` didn't change. If they did, the repository behind that name is a
  different one, so investigate before merging.
- that in `.config/mise.lock`, only the tool being bumped changed, and that its `url`, `backend` and
  `signer` still point at the same project.

### The workflows check failed

The findings appear as annotations on the PR. Each one ends with the ID of its rule. To see why the
rule exists and how to fix it, run `mise exec -- arbitre --explain <rule>`. Some findings have
an automatic fix: preview it with `--diff` and apply it with `--fix`.

If a finding doesn't apply, ignore it on that line only, and say why:

```yaml
  # Safe because <reason>.
  # zizmor: ignore[<rule>]
```

arbitre reads zizmor's ignore comments, so this also works for people with zizmor in their editor.

The only one ignored today is `dangerous-triggers` in `new-entries.yml`. The comment at the top of
that file explains why it needs `pull_request_target` and what keeps it safe. Read it before
changing that workflow.

If mise reports that a checksum doesn't match, **stop.** The download changed after it was locked,
so ask a maintainer.

### The lockfile check failed

Run `mise run check:actions-lock` locally. Each finding links to its fix.

| Finding | Do |
| --- | --- |
| `not-pinned`, `stale`, `ref-changed`, `repo-renamed` | Run `mise run lock-actions` and commit. |
| `tag-commit-mismatch`, `incomplete-lockfile` | Read the upstream diff, then run `mise exec -- gh-actions-lock --relock` on the affected workflow. |
| `reachability-unknown`, `ancestry-unknown` | GitHub didn't respond. Re-run the job. |
| `unreachable-pin`, `misleading-sha`, `repo-replaced` | **Stop.** Either upstream history was rewritten or this is an attack. Ask a maintainer. |

Warnings such as `ref-moved` don't fail the check.

## Never

- Edit `actions.lock` or `.config/mise.lock` by hand.
- Delete either one to make an error go away. Regenerating it from scratch accepts whatever is
  upstream today, and the record of what you reviewed is lost.
- Run `--accept-moved` in CI or a script. Run it only after a person has checked why the commit
  moved.

To undo a bad lockfile change, restore the file from the default branch and run
`mise run lock-actions` again:

```sh
jj restore --from 'trunk()' .github/workflows/actions.lock     # jj
git checkout origin/HEAD -- .github/workflows/actions.lock     # git
```

## More

- [arbitre rules](https://arbitre.jdx.dev/rules) and
  [how to ignore a finding](https://arbitre.jdx.dev/ignore)
- [mise.lock](https://mise.jdx.dev/dev-tools/mise-lock.html)
- [gh-actions-lock](https://github.com/github/gh-actions-lock) and its
  [troubleshooting guide](https://github.com/github/gh-actions-lock/blob/main/docs/troubleshooting.md)
- [Workflow dependency lockfiles](https://docs.github.com/en/actions/concepts/security/workflow-dependency-lockfiles)
