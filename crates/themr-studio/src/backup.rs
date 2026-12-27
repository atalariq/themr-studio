//! One file with every palette this browser stores, and the way back.
//!
//! Local storage is the only copy of a saved palette or a draft, and a browser
//! may clear it. Restoring only ever adds: a palette that is here already is
//! skipped, and one whose name is taken gets the next free name.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use themr_engine::{Palette, from_native_json, preset, to_native_json};

use crate::state::same_content;
use crate::storage::{Lists, plain_name, saved_name, wip_name};

const SCHEMA_ID: &str = "themr.backup/1";

#[derive(Serialize, Deserialize)]
struct Doc {
    schema: String,
    /// Native documents by name.
    #[serde(default)]
    saved: BTreeMap<String, Value>,
    #[serde(default)]
    drafts: BTreeMap<String, Value>,
}

pub fn is_backup(text: &str) -> bool {
    serde_json::from_str::<Value>(text)
        .ok()
        .and_then(|doc| Some(doc.get("schema")?.as_str()?.starts_with("themr.backup/")))
        .unwrap_or(false)
}

/// An entry this version cannot read is carried as it is: a newer version may.
fn document(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.to_owned()))
}

pub fn write(lists: &Lists) -> String {
    let documents = |list: &BTreeMap<String, String>| {
        list.iter()
            .map(|(name, text)| (name.clone(), document(text)))
            .collect()
    };
    let doc = Doc {
        schema: SCHEMA_ID.into(),
        saved: documents(&lists.saved),
        drafts: documents(&lists.drafts),
    };
    serde_json::to_string_pretty(&doc).expect("a backup serialises") + "\n"
}

/// What a restore did, for the message that reports it.
#[derive(Debug, Default, PartialEq)]
pub struct Restored {
    pub added: usize,
    pub already_here: usize,
    /// Old and new name of each palette whose name was taken.
    pub renamed: Vec<(String, String)>,
    pub unreadable: Vec<String>,
}

impl Restored {
    pub fn summary(&self) -> String {
        let mut out = format!("restored {}", palettes(self.added));
        if self.already_here > 0 {
            out += &format!(", {} already here", self.already_here);
        }
        out
    }

    /// The names to read at leisure, which a toast does not leave time for.
    pub fn details(&self) -> String {
        let mut out: Vec<String> = self
            .renamed
            .iter()
            .map(|(from, to)| format!("{from} is now {to}"))
            .collect();
        if !self.unreadable.is_empty() {
            out.push(format!("could not be read: {}", self.unreadable.join(", ")));
        }
        out.join("; ")
    }
}

pub fn palettes(count: usize) -> String {
    format!("{count} palette{}", if count == 1 { "" } else { "s" })
}

/// Which of the two lists a palette belongs to.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Saved,
    Draft,
}

/// Put `palette` into its list under `name` or the next free one. `None` when
/// the same palette already has one of those names.
fn place(lists: &mut Lists, kind: Kind, name: &str, mut palette: Palette) -> Option<String> {
    let stem = match plain_name(name) {
        "" => "Untitled",
        stem => stem,
    };
    for n in 1.. {
        let candidate = match kind {
            Kind::Saved => saved_name(stem, n),
            Kind::Draft => wip_name(stem, n),
        };
        let own = match kind {
            Kind::Saved => &lists.saved,
            Kind::Draft => &lists.drafts,
        };
        if let Some(known) = own.get(&candidate).and_then(|t| from_native_json(t).ok())
            && same_content(&known, &palette)
        {
            return None;
        }
        if lists.has(&candidate) || preset(&candidate).is_some() {
            continue;
        }
        palette.name.clone_from(&candidate);
        let own = match kind {
            Kind::Saved => &mut lists.saved,
            Kind::Draft => &mut lists.drafts,
        };
        own.insert(candidate.clone(), to_native_json(&palette));
        return Some(candidate);
    }
    unreachable!("an unbounded range has a free name")
}

/// Add a palette that is only on the screen, so the backup holds it too.
pub fn add_draft(lists: &mut Lists, palette: Palette) {
    let name = palette.name.clone();
    place(lists, Kind::Draft, &name, palette);
}

/// Merge the backup `text` into `lists`.
pub fn merge(lists: &mut Lists, text: &str) -> Result<Restored, String> {
    if !is_backup(text) {
        return Err("this is not a themr backup; use Import for a single palette".into());
    }
    let doc: Doc =
        serde_json::from_str(text).map_err(|e| format!("this backup cannot be read: {e}"))?;
    if doc.schema != SCHEMA_ID {
        return Err(format!(
            "this backup is a {}; this version reads {SCHEMA_ID}",
            doc.schema
        ));
    }
    let mut restored = Restored::default();
    let entries = doc
        .saved
        .into_iter()
        .map(|(name, value)| (Kind::Saved, name, value))
        .chain(
            doc.drafts
                .into_iter()
                .map(|(name, value)| (Kind::Draft, name, value)),
        );
    for (kind, name, mut value) in entries {
        // The key is the palette's identity, and the reader checks the name.
        if let Some(fields) = value.as_object_mut() {
            fields.insert("name".into(), Value::String(name.clone()));
        }
        let Ok(palette) = from_native_json(&value.to_string()) else {
            restored.unreadable.push(name);
            continue;
        };
        match place(lists, kind, &name, palette) {
            None => restored.already_here += 1,
            Some(stored) => {
                restored.added += 1;
                if stored != name {
                    restored.renamed.push((name, stored));
                }
            }
        }
    }
    Ok(restored)
}
