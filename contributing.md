# Contribution Guidelines

- See [this guide](https://github.com/sindresorhus/awesome/blob/main/contributing.md) for a how-to tutorial for creating a pull request.

- Ensure your pull request adheres to the following guidelines:
  - [Let it bake](#let-it-bake)! Project should be at least 30 days old after its creation or first-commit date,
    with commits on 5 different days, or have at least 50 stars.
  - If your project doesn't qualify yet, please wait to open the pull request until it does.

- Add your project as a new file in [`data/entries/`](data/entries), named after the project in
  lowercase with hyphens, such as `data/entries/bevy-ratatui-camera.toml`:

  ```toml
  name = "bevy_ratatui_camera"
  url = "https://github.com/cxreiff/bevy_ratatui_camera"
  section = "frameworks"
  description = "A bevy plugin for rendering your bevy app to the terminal using ratatui."
  ```

  - `section` is the `id` of a section in [`data/sections.toml`](data/sections.toml).
  - `description` is a short, crisp description that ends with punctuation (usually ".").
  - `screenshot` is optional: a link to an image or GIF of your project, such as the one in its
    README. The site at awesome.ratatui.rs shows it on your project's card. You don't need to add
    the image itself; `scripts/screenshots.sh` makes a copy in `data/screenshots/` (stored with
    Git LFS).

- README.md is generated from `data/`, so don't edit it directly. After adding your file, run
  `cargo run --bin readme` and commit the updated README.md. CI checks that it's up to date.

- Make sure you put your project in the appropriate section.
- Consider using the [crates.io](https://crates.io) link for libraries and widgets.
- Check your spelling and grammar.
- Make sure your text editor is set to remove trailing whitespace.
- Make an individual pull request for each suggestion.
- If you filed an issue, add the issue number with a [GitHub closing phrase](https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/using-keywords-in-issues-and-pull-requests#linking-a-pull-request-to-an-issue), so that the issue gets closed automatically (e.g. `closes #123`).

## Let it bake

### Why we're asking

We'd like Awesome Ratatui to be more than a directory: a list where finding a project here means
it's worth your time, something you can install, depend on, or learn from. It isn't fully that
yet, but every new entry moves it one way or the other, so we're starting with what gets added.

The question we're asking about each submission is: will this still exist and work in six months?

### What we look for

It has become easy to put together a polished-looking project in an afternoon. That's great, and
we're not against it. Lots of good software starts that way, AI-assisted or not. But many projects
shared on day one are never touched again, and a list full of those leaves readers at dead ends.

What we really want to know is whether a project will stick around, and whether people can use it,
build on it or learn from it. A script can't measure that, so it checks rough proxies instead. A
project is ready for a maintainer to look at when it is:

- at least 30 days old (from repo creation or first commit, whichever is later) with commits on at
  least 5 different days, **or**
- at least 50 stars.

The first shows that someone has stuck with it for a while. The second shows that other people
already find it useful, which matters more than how long it's existed, so a new project with real
users doesn't have to wait.

These are hints, not the goal. Some projects that pass will still be abandoned, and some that don't
will turn out to be great. A small tool that's finished is fine too; it doesn't need constant
commits. If the numbers get your project wrong, see [Exceptions](#exceptions).

How a project was built doesn't matter. Whether it's handwritten, AI-assisted, or anything in
between, we care about whether someone is behind it and whether people use it.

### Build together

Building your own version of something is a great way to learn, and sometimes it's how a better idea
gets found. We're happy to list several projects that do similar things.

But if you'd like your project to have a longer life, other people help. It's worth seeing who else
is working on the same problem and saying hello. You might join forces, share a library, or just
swap ideas. If you go your own way, a line in your README about what's different helps people
choose.

### "Not yet" isn't "not good"

If your project doesn't qualify yet, that says nothing about its quality. It just hasn't had time
to show it'll stick around. Waiting doesn't cost much: the list isn't going anywhere, and a month
from now you'll probably have a better README, screenshots, and a clearer description, so the
listing will do more for you.

In the meantime, there are good places to share it, and to find early users and people to
build it with:

- the [Ratatui Discord](https://discord.com/invite/pMCEU9hNEj)
- the [Ratatui Forum](https://forum.ratatui.rs/)
- [r/ratatui](https://www.reddit.com/r/ratatui/) on Reddit
- the [Built With Ratatui](https://ratatui.rs/badge/) badge in your README

### Exceptions

The numbers are a guideline, not a hard rule. If your project falls short but there's a good reason
to list it now, tell us in the pull request. Things that help:

- other people filing issues or sending pull requests
- published releases on crates.io or package managers
- being part of a larger, maintained project
- being a port of an established tool
- being a useful example of a Ratatui technique others can learn from

A maintainer will take a look.

### What happens to your pull request

A check measures each GitHub project you add and labels the pull request:

| Label | Meaning |
| --- | --- |
| `still baking` | A project doesn't meet the numbers yet. We check again every day and remove the label once it does, so you don't need to do anything. |
| `needs manual check` | An entry doesn't link to GitHub, so a maintainer will check it by hand. |
| `exception` | A maintainer decided to list the project anyway. The other two labels are removed the next time the check runs. |

Neither of the first two is a rejection, and having no label isn't a promise to list it. A
maintainer makes the decision.

We'll adjust these thresholds as we learn what works. If you think they're wrong, open an issue;
we'd like to hear it.

## Changing the workflows

You don't need any tools to add a project. If you're changing something in `.github/workflows`, see
[GitHub Actions maintenance](docs/github-actions.md) for how to set up and run the checks.

Thank you for your suggestion! 🧀
