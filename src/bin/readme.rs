//! Generates README.md from the files in data/.
//!
//! - `data/sections.toml` lists the sections in order.
//! - `data/entries/*.toml` holds one entry per file. Each names its section.
//! - `data/readme-template.md` holds the text around the list, with `{{contents}}` and
//!   `{{sections}}` where the generated parts go.
//!
//! Run `cargo run --bin readme` to write README.md, or `cargo run --bin readme -- --check` to
//! fail if README.md doesn't match the data.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

const README: &str = "README.md";
const SECTIONS: &str = "data/sections.toml";
const ENTRIES: &str = "data/entries";
const TEMPLATE: &str = "data/readme-template.md";

#[derive(Debug, Deserialize)]
struct Sections {
    section: Vec<Section>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Section {
    id: String,
    level: usize,
    title: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    name: String,
    url: String,
    section: String,
    description: String,
}

fn main() -> Result<()> {
    let check = env::args().nth(1).is_some_and(|arg| arg == "--check");
    let readme = render()?;
    if !check {
        return fs::write(README, readme).context("writing README.md");
    }
    let current = fs::read_to_string(README).context("reading README.md")?;
    if current != readme {
        bail!("README.md is out of date. Run `cargo run --bin readme` and commit the result.");
    }
    Ok(())
}

fn render() -> Result<String> {
    let sections = read_sections()?;
    let entries = read_entries(&sections)?;
    let template = fs::read_to_string(TEMPLATE).context("reading the README template")?;
    let readme = template
        .replace("{{contents}}", &contents(&sections))
        .replace("{{sections}}", &section_lists(&sections, &entries));
    Ok(readme.trim_end().to_string() + "\n")
}

fn read_sections() -> Result<Vec<Section>> {
    let text = fs::read_to_string(SECTIONS).context("reading data/sections.toml")?;
    let sections: Sections = toml::from_str(&text).context("parsing data/sections.toml")?;
    let mut ids = HashSet::new();
    for section in &sections.section {
        if !(2..=4).contains(&section.level) {
            bail!("section {} has level {}; use 2, 3 or 4", section.id, section.level);
        }
        if !ids.insert(&section.id) {
            bail!("section id {} is used twice", section.id);
        }
    }
    Ok(sections.section)
}

fn read_entries(sections: &[Section]) -> Result<Vec<Entry>> {
    let ids: HashSet<&str> = sections.iter().map(|section| section.id.as_str()).collect();
    let mut entries = Vec::new();
    for file in fs::read_dir(ENTRIES).context("reading data/entries")? {
        let path = file?.path();
        if path.extension().is_none_or(|extension| extension != "toml") {
            continue;
        }
        let entry = read_entry(&path)?;
        if !ids.contains(entry.section.as_str()) {
            bail!("{} names unknown section {}", path.display(), entry.section);
        }
        entries.push(entry);
    }
    entries.sort_by_cached_key(|entry| entry.name.to_lowercase());
    Ok(entries)
}

fn read_entry(path: &Path) -> Result<Entry> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}

/// The table of contents: a nested list linking to each heading.
fn contents(sections: &[Section]) -> String {
    let mut out = String::from("## Contents\n\n");
    for section in sections {
        let indent = "  ".repeat(section.level - 2);
        let anchor = anchor(&section.title);
        writeln!(out, "{indent}- [{}](#{anchor})", section.title).unwrap();
    }
    out
}

fn section_lists(sections: &[Section], entries: &[Entry]) -> String {
    let mut out = String::new();
    for section in sections {
        writeln!(out, "{} {}\n", "#".repeat(section.level), section.title).unwrap();
        let section_entries = entries.iter().filter(|entry| entry.section == section.id);
        let mut any = false;
        for entry in section_entries {
            writeln!(out, "- [{}]({}) - {}", entry.name, entry.url, entry.description).unwrap();
            any = true;
        }
        if any {
            out.push('\n');
        }
    }
    out
}

/// The anchor GitHub gives a heading: lowercase, spaces become hyphens, and punctuation and
/// emoji are dropped. Emoji variation selectors are kept, so they are percent-encoded.
fn anchor(title: &str) -> String {
    let mut out = String::new();
    for c in title.to_lowercase().chars() {
        let kept = match c {
            ' ' => '-',
            '-' | '_' | '\u{FE0F}' => c,
            c if c.is_alphanumeric() => c,
            _ => continue,
        };
        if kept.is_ascii() {
            out.push(kept);
            continue;
        }
        let mut bytes = [0; 4];
        for byte in kept.encode_utf8(&mut bytes).bytes() {
            write!(out, "%{byte:02X}").unwrap();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::anchor;

    #[test]
    fn anchors_match_github() {
        assert_eq!(anchor("📦 Libraries"), "-libraries");
        assert_eq!(anchor("🏗️ Frameworks"), "%EF%B8%8F-frameworks");
        assert_eq!(anchor("👨‍💻 System Administration"), "-system-administration");
        assert_eq!(
            anchor("Input, Navigation, and Layout"),
            "input-navigation-and-layout"
        );
    }
}
