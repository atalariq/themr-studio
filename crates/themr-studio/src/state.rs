//! Shared UI state. One place owns every mutation so undo behaves the same for
//! a slider drag, a preset load, an import, a compare pick, a fusion, and a fix.

use leptos::prelude::*;
use themr_engine::{
    Foundations, History, Oklch, Palette, PrimitiveKey, SemanticKey, SyntaxKey, SyntaxTarget,
    Typography, commit, create_history, preset, redo, undo,
};

use crate::storage;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    App,
    Editor,
    Terminal,
    Components,
    Landing,
    Dashboard,
    Mobile,
    Docs,
}

impl Scene {
    /// Picker order. The preview picker renders this list, so a scene added
    /// here appears both as a control and as a `Preview` match arm.
    pub const ALL: [Scene; 8] = [
        Scene::App,
        Scene::Editor,
        Scene::Terminal,
        Scene::Components,
        Scene::Landing,
        Scene::Dashboard,
        Scene::Mobile,
        Scene::Docs,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Scene::App => "App",
            Scene::Editor => "Editor",
            Scene::Terminal => "Terminal",
            Scene::Components => "Components",
            Scene::Landing => "Landing",
            Scene::Dashboard => "Dashboard",
            Scene::Mobile => "Mobile",
            Scene::Docs => "Docs",
        }
    }
}

/// What the main pane shows: the preview scenes or one workbench workspace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Workspace {
    Preview,
    Type,
    Map,
    Ramp,
    Compare,
    Fusion,
}

/// Compare palette content ignoring `name` so no-op drags on a built-in preset
/// never fork a WIP draft or push a rename-only history entry.
fn palette_content_eq(a: &Palette, b: &Palette) -> bool {
    a.mode == b.mode
        && a.neutral == b.neutral
        && a.text == b.text
        && a.hues == b.hues
        && a.semantic == b.semantic
        && a.syntax == b.syntax
        && a.slot_map == b.slot_map
        && a.passthrough == b.passthrough
        && a.foundations == b.foundations
        && a.extra == b.extra
}

#[derive(Clone, Copy)]
pub struct Studio {
    pub history: RwSignal<History<Palette>>,
    pub drag: RwSignal<Option<Palette>>,
    pub toast: RwSignal<String>,
    pub toast_seq: RwSignal<u32>,
    pub drafts: RwSignal<Vec<String>>,
    pub saved: RwSignal<Vec<String>>,
    pub last_wip: RwSignal<Option<String>>,
    /// Themes in Compare columns 2..=6 (1..=5 names; Column 1 is always active).
    pub compare_names: RwSignal<Vec<String>>,
    /// Source names for Fusion (2..=6 entries; index 0 may be `"__active__"`).
    pub fusion_sources: RwSignal<Vec<String>>,
}

impl Studio {
    pub fn new(initial: Palette) -> Self {
        let initial_compare = {
            let stored: Vec<String> = storage::compare_list()
                .into_iter()
                .filter(|name| storage::resolve_any(name).is_some())
                .take(5)
                .collect();
            if stored.is_empty() {
                let fallback = if initial.name == "Wana Light" {
                    "Flexoki Light"
                } else {
                    "Nord"
                };
                vec![fallback.to_string()]
            } else {
                stored
            }
        };
        let mut initial_fusion = vec!["__active__".to_string()];
        initial_fusion.extend(initial_compare.iter().cloned().take(5));

        Self {
            history: RwSignal::new(create_history(initial)),
            drag: RwSignal::new(None),
            toast: RwSignal::new(String::new()),
            toast_seq: RwSignal::new(0),
            drafts: RwSignal::new(storage::draft_names()),
            saved: RwSignal::new(storage::saved_names()),
            last_wip: RwSignal::new(storage::last_wip()),
            compare_names: RwSignal::new(initial_compare),
            fusion_sources: RwSignal::new(initial_fusion),
        }
    }

    pub fn palette_untracked(&self) -> Palette {
        self.history.get_untracked().present
    }

    pub fn is_wip_name(&self, name: &str) -> bool {
        name.ends_with(" (WIP)") || self.drafts.get_untracked().iter().any(|d| d == name)
    }

    pub fn refresh_lists(&self) {
        self.drafts.set(storage::draft_names());
        self.saved.set(storage::saved_names());
        self.last_wip.set(storage::last_wip());
        self.prune_unresolved_lists();
    }

    /// Prune any deleted/unresolvable draft or saved names from Compare & Fusion.
    pub fn prune_unresolved_lists(&self) {
        let current_cmp = self.compare_names.get_untracked();
        let mut pruned_cmp: Vec<String> = current_cmp
            .iter()
            .filter(|n| storage::resolve_any(n).is_some())
            .cloned()
            .collect();
        if pruned_cmp.is_empty() {
            let active_name = self.palette_untracked().name;
            let fallback = if active_name == "Nord" {
                "Wana Light"
            } else {
                "Nord"
            };
            pruned_cmp.push(fallback.to_string());
        }
        if pruned_cmp != current_cmp {
            storage::set_compare_list(&pruned_cmp);
            self.compare_names.set(pruned_cmp);
        }

        let current_fus = self.fusion_sources.get_untracked();
        let mut pruned_fus: Vec<String> = current_fus
            .iter()
            .filter(|n| *n == "__active__" || storage::resolve_any(n).is_some())
            .cloned()
            .collect();
        if pruned_fus.len() < 2 {
            if !pruned_fus.iter().any(|n| n == "__active__") {
                pruned_fus.insert(0, "__active__".to_string());
            }
            if pruned_fus.len() < 2 {
                pruned_fus.push("Nord".to_string());
            }
        }
        if pruned_fus != current_fus {
            self.fusion_sources.set(pruned_fus);
        }
    }

    fn persist_if_wip(&self, palette: &Palette) {
        if self.is_wip_name(&palette.name) && storage::save_draft(&palette.name, palette) {
            storage::set_last_wip(Some(&palette.name));
            self.drafts.set(storage::draft_names());
            self.last_wip.set(Some(palette.name.clone()));
        }
    }

    /// Ensure mutating a built-in preset forks it into a unique, non-colliding
    /// `<Preset> (WIP)` name so neither the built-in nor any existing WIP draft
    /// is overwritten.
    fn fork_builtin_to_wip(palette: &mut Palette) -> bool {
        if preset(&palette.name).is_some() {
            palette.name = storage::unique_wip_name(&palette.name);
            return true;
        }
        false
    }

    pub fn say(&self, message: impl Into<String>) {
        self.toast.set(message.into());
        // A new message cancels the previous timer: only the latest sequence may
        // clear the toast. Four seconds is enough to read one short sentence.
        #[cfg(target_arch = "wasm32")]
        {
            let seq = self.toast_seq.get_untracked().wrapping_add(1);
            self.toast_seq.set(seq);
            let toast = self.toast;
            let toast_seq = self.toast_seq;
            wasm_bindgen_futures::spawn_local(async move {
                sleep_ms(4000).await;
                if toast_seq.get_untracked() == seq {
                    toast.set(String::new());
                }
            });
        }
    }

    /// Commit a palette replacement (preset load, saved load, import, shared).
    pub fn commit(&self, next: Palette) {
        let old = self.history.get_untracked();
        self.history.set(commit(old, next));
        self.drag.set(None);
    }

    /// Commit an edit to the active palette. If the active palette is a
    /// built-in preset, forks its name into a unique `<Preset> (WIP)` draft and
    /// persists it into `DRAFTS_KEY` while preserving Undo back to the built-in.
    pub fn commit_edit(&self, mut next: Palette) {
        let before = self.palette_untracked();
        if palette_content_eq(&before, &next) {
            return;
        }
        let forked = Self::fork_builtin_to_wip(&mut next);
        self.commit(next.clone());
        self.persist_if_wip(&next);
        if forked {
            self.say(format!("saved draft {}", next.name));
        }
    }

    /// Begin a drag if none is open, then mutate the draft. `on:input` fires
    /// many times per drag; only the first one snapshots the pre-drag palette.
    pub fn set_primitive(&self, key: PrimitiveKey, value: Oklch) {
        if self.drag.get_untracked().is_none() {
            self.drag.set(Some(self.palette_untracked()));
        }
        let mut draft = self.palette_untracked();
        draft.set_primitive(key, value);
        self.history.update(|h| h.present = draft);
    }

    /// Close a drag into exactly one history entry. Ignores no-op drags where
    /// content matches `base` so built-in presets are never forked unnecessarily.
    pub fn commit_drag(&self) {
        let Some(base) = self.drag.get_untracked() else {
            return;
        };
        let mut current = self.palette_untracked();
        if palette_content_eq(&base, &current) {
            self.history.update(|h| h.present = base);
            self.drag.set(None);
            return;
        }
        let forked = Self::fork_builtin_to_wip(&mut current);
        let old = self.history.get_untracked();
        let merged = commit(
            History {
                past: old.past,
                present: base,
                future: old.future,
            },
            current.clone(),
        );
        self.history.set(merged);
        self.drag.set(None);
        self.persist_if_wip(&current);
        if forked {
            self.say(format!("saved draft {}", current.name));
        }
    }

    /// A typed value is its own action: close any open drag first so the two
    /// never merge, and skip the entry when nothing actually changed.
    pub fn set_primitive_commit(&self, key: PrimitiveKey, value: Oklch) {
        self.commit_drag();
        let before = self.palette_untracked();
        let mut next = before.clone();
        next.set_primitive(key, value);
        if !palette_content_eq(&before, &next) {
            self.commit_edit(next);
        }
    }

    pub fn set_semantic(&self, key: SemanticKey, hue: themr_engine::HueKey) {
        let mut draft = self.palette_untracked();
        draft.semantic.set(key, hue);
        self.commit_edit(draft);
    }

    pub fn set_syntax(&self, key: SyntaxKey, target: SyntaxTarget) {
        let mut draft = self.palette_untracked();
        draft.syntax.set(key, target);
        self.commit_edit(draft);
    }

    /// Typography is part of the palette, so it uses the same drag/commit path
    /// as a colour slider: `input` mutates the draft, `change` lands one entry.
    pub fn set_typography(&self, typography: Typography, commit_now: bool) {
        if self.drag.get_untracked().is_none() {
            self.drag.set(Some(self.palette_untracked()));
        }
        let mut draft = self.palette_untracked();
        draft.foundations.typography = typography;
        self.history.update(|h| h.present = draft);
        if commit_now {
            self.commit_drag();
        }
    }

    pub fn edit_foundations(&self, edit: impl FnOnce(&mut Foundations)) {
        self.commit_drag();
        let mut next = self.palette_untracked();
        let before = next.foundations.clone();
        edit(&mut next.foundations);
        if next.foundations != before {
            self.commit_edit(next);
        }
    }

    /// Load a theme by name from WIP drafts, Saved palettes, or Built-in presets.
    pub fn load_any(&self, name: &str) -> bool {
        if let Some(draft) = storage::load_draft(name) {
            self.commit(draft);
            storage::set_last_wip(Some(name));
            self.last_wip.set(Some(name.to_string()));
            self.say(format!("resumed {name}"));
            return true;
        }
        if let Some(saved) = storage::load(name) {
            self.commit(saved);
            self.say(format!("loaded {name}"));
            return true;
        }
        if let Some(p) = preset(name) {
            self.commit(p);
            self.say(format!("loaded {name}"));
            return true;
        }
        false
    }

    /// Save a brand-new WIP draft copy of `palette`, persisting it and switching to it.
    pub fn save_as_new_wip(&self, mut palette: Palette) {
        let candidate = storage::unique_wip_name(&palette.name);
        palette.name = candidate.clone();
        if storage::save_draft(&candidate, &palette) {
            storage::set_last_wip(Some(&candidate));
            self.commit(palette);
            self.refresh_lists();
            self.say(format!("created {candidate}"));
        } else {
            self.say("browser storage refused the WIP draft");
        }
    }

    /// Promote a WIP draft into Saved palettes under `target_name`.
    pub fn promote_wip(&self, wip_name: &str, target_name: &str) -> Result<(), String> {
        let target = target_name.trim();
        if target.is_empty() {
            return Err("give the saved palette a name first".into());
        }
        if preset(target).is_some() {
            return Err("that name is a built-in preset; choose another".into());
        }
        let palette = storage::load_draft(wip_name)
            .or_else(|| {
                let cur = self.palette_untracked();
                (cur.name == wip_name).then_some(cur)
            })
            .ok_or_else(|| format!("WIP draft '{wip_name}' not found"))?;

        if !storage::save(target, &palette) {
            return Err("browser storage refused the save".into());
        }
        storage::delete_draft(wip_name);
        if self.palette_untracked().name == wip_name {
            let mut promoted = palette;
            promoted.name = target.to_string();
            self.commit(promoted);
        }
        if self.last_wip.get_untracked().as_deref() == Some(wip_name) {
            let next_last = storage::draft_names().into_iter().next();
            storage::set_last_wip(next_last.as_deref());
        }
        self.refresh_lists();
        self.say(format!("promoted {wip_name} → {target}"));
        Ok(())
    }

    pub fn delete_wip(&self, wip_name: &str) {
        if storage::delete_draft(wip_name) {
            // If the active palette was the deleted draft, detach its name out
            // of WIP status so subsequent edits do not resurrect the deleted draft.
            let active = self.palette_untracked();
            if active.name == wip_name {
                let mut detached = active;
                let base = detached
                    .name
                    .strip_suffix(" (WIP)")
                    .unwrap_or(&detached.name)
                    .trim();
                detached.name = format!("{base} (unsaved)");
                self.history.update(|h| h.present = detached);
            }
            if self.last_wip.get_untracked().as_deref() == Some(wip_name) {
                let next_last = storage::draft_names().into_iter().next();
                storage::set_last_wip(next_last.as_deref());
            }
            self.refresh_lists();
            self.say(format!("deleted {wip_name}"));
        } else {
            self.say("browser storage refused the delete");
        }
    }

    pub fn set_compare_names(&self, names: Vec<String>) {
        let clamped: Vec<String> = names
            .into_iter()
            .filter(|n| storage::resolve_any(n).is_some())
            .take(5)
            .collect();
        storage::set_compare_list(&clamped);
        self.compare_names.set(clamped);
    }

    /// Undo restores in-memory history without resurrecting deleted/promoted WIP drafts.
    pub fn do_undo(&self) {
        let old = self.history.get_untracked();
        self.history.set(undo(old));
        self.drag.set(None);
    }

    /// Redo restores in-memory history without resurrecting deleted/promoted WIP drafts.
    pub fn do_redo(&self) {
        let old = self.history.get_untracked();
        self.history.set(redo(old));
        self.drag.set(None);
    }
}

#[cfg(target_arch = "wasm32")]
async fn sleep_ms(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(win) = web_sys::window() {
            let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}
