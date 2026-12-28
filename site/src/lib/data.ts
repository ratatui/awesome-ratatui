// Loads the list for the site: sections and entries from data/, stats from the `stats` branch, and
// screenshots from site/.screenshots (see scripts/screenshots.mjs).

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import type { ImageMetadata } from "astro";
import { parse } from "smol-toml";
import { recentSlugs } from "./recent";

const DATA = resolve(process.cwd(), "../data");
const STATS_URL =
  process.env.STATS_URL ??
  "https://raw.githubusercontent.com/ratatui/awesome-ratatui/stats/stats.json";

export interface Section {
  id: string;
  level: 2 | 3 | 4;
  title: string;
  /** The title without its leading emoji. */
  name: string;
  emoji?: string;
  /** Ids of the enclosing sections, outermost first. */
  parents: string[];
}

export interface Release {
  tag: string;
  date: string;
}

export interface Stats {
  stars?: number;
  pushed?: string;
  archived?: boolean;
  release?: Release;
  downloads?: number;
  recent_downloads?: number;
  homepage?: string;
  repository?: string;
}

export interface Entry {
  slug: string;
  name: string;
  url: string;
  section: string;
  description: string;
  screenshot?: string;
  stats: Stats;
  image?: ImageMetadata;
}

function splitEmoji(title: string): { name: string; emoji?: string } {
  const match = /^(\p{Extended_Pictographic}[\p{Extended_Pictographic}\u200d\ufe0f]*)\s+(.*)$/u.exec(
    title,
  );
  return match ? { emoji: match[1], name: match[2] } : { name: title };
}

function loadSections(): Section[] {
  const { section } = parse(readFileSync(join(DATA, "sections.toml"), "utf8")) as {
    section: { id: string; level: 2 | 3 | 4; title: string }[];
  };
  const stack: Section[] = [];
  return section.map(({ id, level, title }) => {
    while (stack.length && stack[stack.length - 1].level >= level) stack.pop();
    const result = { id, level, title, ...splitEmoji(title), parents: stack.map((s) => s.id) };
    stack.push(result);
    return result;
  });
}

async function loadStats(): Promise<Record<string, Stats>> {
  const local = join(DATA, "stats.json");
  if (existsSync(local)) {
    return JSON.parse(readFileSync(local, "utf8")).entries;
  }
  try {
    const response = await fetch(STATS_URL);
    if (!response.ok) throw new Error(`${response.status}`);
    return (await response.json()).entries;
  } catch (error) {
    console.warn(`stats: couldn't fetch ${STATS_URL} (${error}); building without stats`);
    return {};
  }
}

const screenshots = import.meta.glob<{ default: ImageMetadata }>("../../.screenshots/*.webp", {
  eager: true,
});

function screenshot(slug: string): ImageMetadata | undefined {
  return screenshots[`../../.screenshots/${slug}.webp`]?.default;
}

function loadEntries(stats: Record<string, Stats>): Entry[] {
  const dir = join(DATA, "entries");
  return readdirSync(dir)
    .filter((file) => file.endsWith(".toml"))
    .map((file) => {
      const slug = file.slice(0, -".toml".length);
      const raw = parse(readFileSync(join(dir, file), "utf8")) as Omit<Entry, "slug" | "stats">;
      return { ...raw, slug, stats: stats[slug] ?? {}, image: screenshot(slug) };
    })
    .sort(byStars);
}

// Within a section the best-known projects lead; ties and unmeasured ones go A–Z.
function byStars(a: Entry, b: Entry): number {
  const stars = (b.stats.stars ?? 0) - (a.stats.stars ?? 0);
  return stars || a.name.toLowerCase().localeCompare(b.name.toLowerCase());
}

// The site opens with Apps, which make a stronger first impression than Libraries. README.md keeps
// the order in sections.toml.
const SITE_ORDER = ["apps", "libraries"];

function siteOrder(all: Section[]): Section[] {
  const top = (section: Section) => (section.level === 2 ? section.id : section.parents[0]);
  const rank = (section: Section) => {
    const index = SITE_ORDER.indexOf(top(section));
    return index === -1 ? SITE_ORDER.length : index;
  };
  // Array.prototype.sort is stable, so sections keep their order within each top-level group.
  return [...all].sort((a, b) => rank(a) - rank(b));
}

export const sections = siteOrder(loadSections());
const stats = await loadStats();
export const entries = loadEntries(stats);

export function recentlyAdded(): Entry[] {
  const bySlug = new Map(entries.map((entry) => [entry.slug, entry]));
  return recentSlugs(resolve(DATA, ".."))
    .flatMap((slug) => {
      const entry = bySlug.get(slug);
      return entry ? [entry] : [];
    })
    .slice(0, 6);
}

export const sectionById = new Map(sections.map((section) => [section.id, section]));

/** Entries in a section or any of its subsections. */
export function entriesIn(sectionId: string): Entry[] {
  return entries.filter(
    (entry) =>
      entry.section === sectionId || sectionById.get(entry.section)?.parents.includes(sectionId),
  );
}

export function children(sectionId: string): Section[] {
  return sections.filter((section) => section.parents.at(-1) === sectionId);
}

/**
 * The most-starred projects with screenshots, at most one from each second-level section.
 */
export const featured: Entry[] = (() => {
  const picked: Entry[] = [];
  const used = new Set<string>();
  for (const entry of entries) {
    if (!entry.image || entry.stats.archived) continue;
    const section = sectionById.get(entry.section)!;
    const group = section.level === 2 ? section.id : (section.parents[1] ?? section.id);
    if (used.has(group)) continue;
    used.add(group);
    picked.push(entry);
    if (picked.length === 6) break;
  }
  return picked;
})();

export const topSections = sections.filter((section) => section.level === 2);

export const totalStars = entries.reduce((sum, entry) => sum + (entry.stats.stars ?? 0), 0);
