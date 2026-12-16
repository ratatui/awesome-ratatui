# GitHub Actions maintenance

This repo locks every GitHub Action its workflows use, so CI runs only the exact commits recorded
in the repo. It also checks the workflows with [jactionlint](https://jactionlint.jdx.dev), which
[mise](https://mise.jdx.dev) installs at a locked version. This guide covers what that means, and
what to do when you change a workflow, review a Renovate PR, or see one of these checks fail.

There are two lockfiles:

| File | Locks | Written by | Checked by |
| --- | --- | --- | --- |
| `.github/workflows/actions.lock` | The commit behind each action | `gh actions-lock` | The `lockfile` job, and GitHub when a workflow runs |
| `mise.lock` | The version, download URL and checksum of each tool in `mise.toml` | `mise lock` | mise, when it installs a tool |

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
  installs, which `mise.lock` covers.
- packages that a script downloads, such as `npx awesome-lint`.
- the runner image.

## How CI gates merges

`.github/workflows/check.yml` ends with one job named `required`, and that is the only
check that branch protection requires. It depends on every job that must pass, and it fails if
any of them failed, was cancelled, or was skipped. To make a new job block merges, add it to
`required`'s `needs:`. You don't need to change any repo settings.

The `lockfile` job runs `gh actions-lock --verify`. It fails when the lockfile doesn't match the
workflows, or when a locked commit no longer checks out upstream.

The `workflows` job runs jactionlint. It finds mistakes, such as a wrong input or a broken
expression, and security problems, such as script injection or a token with too many permissions.
It also runs [shellcheck](https://www.shellcheck.net) on the scripts in `run:` steps. It covers
what [actionlint](https://github.com/rhysd/actionlint) and [zizmor](https://docs.zizmor.sh) check,
so the repo doesn't run those as well. jactionlint's
[comparison with zizmor](https://jactionlint.jdx.dev/zizmor-parity) lists the differences.

## Setup

You only need these to change the workflows, not to add a project to the list.

[Install mise](https://mise.jdx.dev/getting-started.html), then run these in the repo:

```sh
mise trust
mise install
gh extension install github/gh-actions-lock --pin v0.5.1
```

`mise.toml` sets `locked = true`, so mise installs these tools only as `mise.lock` records them. CI
does the same.

For `gh-actions-lock`, use the same version that the `lockfile` job pins, because a newer or older
version may write a different lockfile. `ghActionsLock` in `renovate.json` needs to match too.

## Common tasks

### Check the workflows

```sh
mise exec -- jactionlint
```

CI adds `--online`, which also asks GitHub about the actions, such as whether one has a published
security advisory. To run those checks locally, log in with `gh auth login` and add `--online`.

Every new job needs a `timeout-minutes`. The existing jobs use 10, and normally take under two
minutes.

### Add or change an action

1. Edit the `uses:` line. Use an exact release tag (`owner/action@v1.2.3`) when the action
   publishes one. Don't use major-only tags
   like `@v2`.
2. Run `gh actions-lock`. It writes the new entry and doesn't change the existing ones.
3. Run `mise exec -- jactionlint`.
4. Commit the workflow and `actions.lock` together. In the PR, say why you chose that ref.

### Change a tool version

Renovate normally does this. To do it by hand:

1. Edit the version in `mise.toml`.
2. Run `mise lock`. It updates `mise.lock` for every platform, not only yours.
3. Run `mise install` and `mise exec -- jactionlint`, as a new version can add checks.
4. Commit `mise.toml` and `mise.lock` together.

The version of mise itself is set in two places: `version` in the `workflows` job, which is what CI
runs, and `min_version` in `mise.toml`, which is the oldest version that works locally. Renovate
only updates the first. Raise `min_version` if a newer mise changes the `lockfile_version` in
`mise.lock`.

### Move from jactionlint to arbitre

jactionlint 2 is the last major version with that name. Version 3 will be called
[arbitre](https://github.com/jdx/arbitre), and the `jactionlint` tool in mise stays on version 2, so
Renovate won't propose the change. Once arbitre 3 is released:

1. Replace `jactionlint` with `arbitre` and its version in `mise.toml`, then run `mise lock`.
2. Replace the `jactionlint` command in `check.yml`, the `jactionlint ignore=` comment in
   `new-entries.yml`, and the commands and links in this guide.
3. Run `mise install` and `mise exec -- arbitre`. The rules and options stay the same, so it
   should pass.

The migration guide is part of the
[pull request that renames it](https://github.com/jdx/arbitre/pull/428).

### Review a Renovate PR

Renovate updates the workflow and `actions.lock` in the same PR, and `mise.toml` and `mise.lock` in
another. It merges minor and patch updates by itself once checks pass, and leaves major updates for
a maintainer. Before merging one, check:

- the release notes for the new version.
- that only the commit for the action being bumped changed in `actions.lock`.
- that `owner_id` and `repo_id` didn't change. If they did, the repository behind that name is a
  different one, so investigate before merging.
- that in `mise.lock`, only the tool being bumped changed, and that its `url`, `backend` and
  `signer` still point at the same project.

### The workflows check failed

The findings appear as annotations on the PR. Each one ends with the ID of its rule. To see why the
rule exists and how to fix it, run `mise exec -- jactionlint --explain <rule>`. Some findings have
an automatic fix: preview it with `--diff` and apply it with `--fix`.

A finding can appear without a change to the workflows, because the online checks use GitHub's
current data. If it's a security advisory for an action, update that action.

If a finding doesn't apply, ignore it on that line only, and say why:

```yaml
  # Safe because <reason>.
  # jactionlint ignore=<rule>
```

The only one ignored today is `dangerous-triggers` in `new-entries.yml`. The comment at the top of
that file explains why it needs `pull_request_target` and what keeps it safe. Read it before
changing that workflow.

If mise fails to install a tool because `mise.lock` has no entry for it, run `mise lock` and commit
the result. If a checksum doesn't match, **stop.** The download changed after it was locked, so ask
a maintainer.

### The lockfile check failed

Run `gh actions-lock --verify` locally. Each finding links to its fix.

| Finding | Do |
| --- | --- |
| `not-pinned`, `stale`, `ref-changed`, `repo-renamed` | Run `gh actions-lock` and commit. |
| `tag-commit-mismatch`, `incomplete-lockfile` | Read the upstream diff, then run `--relock` on the affected workflow. |
| `reachability-unknown`, `ancestry-unknown` | GitHub didn't respond. Re-run the job. |
| `unreachable-pin`, `misleading-sha`, `repo-replaced` | **Stop.** Either upstream history was rewritten or this is an attack. Ask a maintainer. |

Warnings such as `ref-moved` don't fail the check.

## Never

- Edit `actions.lock` or `mise.lock` by hand.
- Delete either one to make an error go away. Regenerating it from scratch accepts whatever is
  upstream today, and the record of what you reviewed is lost.
- Run `--accept-moved` in CI or a script. Run it only after a person has checked why the commit
  moved.

To undo a bad lockfile change, restore the file from the default branch and run
`gh actions-lock` again:

```sh
jj restore --from 'trunk()' .github/workflows/actions.lock     # jj
git checkout origin/HEAD -- .github/workflows/actions.lock     # git
```

## More

- [jactionlint rules](https://jactionlint.jdx.dev/rules) and
  [how to ignore a finding](https://jactionlint.jdx.dev/ignore)
- [mise.lock](https://mise.jdx.dev/dev-tools/mise-lock.html)
- [gh-actions-lock](https://github.com/github/gh-actions-lock) and its
  [troubleshooting guide](https://github.com/github/gh-actions-lock/blob/main/docs/troubleshooting.md)
- [Workflow dependency lockfiles](https://docs.github.com/en/actions/concepts/security/workflow-dependency-lockfiles)
