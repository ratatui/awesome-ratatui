const BUILT = new Date();

/** 1234 → "1.2k", 1234567 → "1.2M". */
export function compact(value: number): string {
  return new Intl.NumberFormat("en", { notation: "compact", maximumFractionDigits: 1 })
    .format(value)
    .toLowerCase();
}

/** A YYYY-MM-DD date as "3 days ago", "5 months ago", "2 years ago", relative to the build. */
export function ago(date: string): string {
  const days = Math.round((BUILT.getTime() - new Date(date).getTime()) / 86_400_000);
  const format = new Intl.RelativeTimeFormat("en", { numeric: "auto" });
  if (days < 14) return format.format(-days, "day");
  if (days < 60) return format.format(-Math.round(days / 7), "week");
  if (days < 730) return format.format(-Math.round(days / 30.4), "month");
  return format.format(-Math.round(days / 365.25), "year");
}

/** The host of a URL without "www.", such as "github.com". */
export function host(url: string): string {
  return new URL(url).hostname.replace(/^www\./, "");
}

/**
 * Descriptions may hold Markdown links. Renders them as HTML, escaping everything else.
 */
export function inlineMarkdown(text: string): string {
  const escape = (value: string) =>
    value.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  let out = "";
  let last = 0;
  for (const match of text.matchAll(/\[([^\]]+)\]\(([^)]+)\)/g)) {
    out += escape(text.slice(last, match.index));
    out += `<a href="${escape(match[2])}">${escape(match[1])}</a>`;
    last = match.index + match[0].length;
  }
  return out + escape(text.slice(last));
}

/** The description with Markdown links reduced to their text. */
export function plainText(text: string): string {
  return text.replace(/\[([^\]]+)\]\([^)]+\)/g, "$1");
}

const FORGES: Record<string, string> = {
  "github.com": "GitHub",
  "gitlab.com": "GitLab",
  "codeberg.org": "Codeberg",
  "git.sr.ht": "SourceHut",
};

/** "GitHub", "GitLab" and so on for a repository URL, or "Source" for other hosts. */
export function forge(url: string): string {
  return FORGES[host(url)] ?? "Source";
}

export function isForge(url: string): boolean {
  return host(url) in FORGES;
}
