//! Reads the list's data files, shared by the `readme` and `stats` commands.
//!
//! - `data/sections.toml` lists the sections in order.
//! - `data/entries/*.toml` holds one entry per file. Each names its section, and the file
//!   name (without `.toml`) is the entry's slug.
//! - `data/screenshots/<slug>.webp` is the entry's screenshot, if it has one.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

pub const SECTIONS: &str = "data/sections.toml";
pub const ENTRIES: &str = "data/entries";

#[derive(Debug, Deserialize)]
struct Sections {
    section: Vec<Section>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub id: String,
    pub level: usize,
    pub title: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    #[serde(skip)]
    pub slug: String,
    pub name: String,
    pub url: String,
    pub section: String,
    pub description: String,
    /// Where the entry's screenshot comes from. scripts/screenshots.sh saves a copy as
    /// data/screenshots/<slug>.webp.
    #[serde(default)]
    pub screenshot: Option<String>,
}

pub fn read_sections() -> Result<Vec<Section>> {
    let text = fs::read_to_string(SECTIONS).context("reading data/sections.toml")?;
    let sections: Sections = toml::from_str(&text).context("parsing data/sections.toml")?;
    let mut ids = HashSet::new();
    for section in &sections.section {
        if !(2..=4).contains(&section.level) {
            bail!(
                "section {} has level {}; use 2, 3 or 4",
                section.id,
                section.level
            );
        }
        if !ids.insert(&section.id) {
            bail!("section id {} is used twice", section.id);
        }
    }
    Ok(sections.section)
}

/// Reads every entry, sorted by lowercase name, and checks that each names a known section.
pub fn read_entries(sections: &[Section]) -> Result<Vec<Entry>> {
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
    let mut entry: Entry =
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
    let stem = path.file_stem().context("entry file has no name")?;
    entry.slug = stem.to_string_lossy().into_owned();
    Ok(entry)
}
