import { execFileSync } from "node:child_process";

// The README migration created files for every project that was already listed.
const ENTRY_IMPORT = "eaf72329aa666c23fd10fc392d79c3a94b014c57";
const ENTRY_PATH = /^data\/entries\/([^/]+)\.toml$/;

export function recentSlugs(repo: string): string[] {
  const git = (...args: string[]) =>
    execFileSync("git", args, { cwd: repo, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });

  try {
    if (git("rev-parse", "--is-shallow-repository").trim() === "true") {
      git("fetch", "--unshallow", "--no-tags", "origin");
    }

    const paths = git(
      "log",
      "--first-parent",
      "--diff-merges=first-parent",
      "--find-renames",
      "--diff-filter=A",
      "--name-only",
      "--format=",
      "-z",
      `${ENTRY_IMPORT}..HEAD`,
      "--",
      "data/entries/",
    );

    const slugs = new Set<string>();
    for (const path of paths.split("\0")) {
      const match = ENTRY_PATH.exec(path);
      if (match) slugs.add(match[1]);
    }
    return [...slugs];
  } catch (error) {
    console.warn(`recent entries: couldn't read Git history (${error}); hiding Recently added`);
    return [];
  }
}
