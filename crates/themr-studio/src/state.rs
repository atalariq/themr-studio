//! Shared UI state. One place owns every mutation so undo behaves the same for
//! a slider drag, a preset load, an import, a compare pick, a fusion, and a fix.

use leptos::prelude::*;
use themr_engine::{
    Foundations, History, HueKey, Oklch, Palette, PrimitiveKey, SemanticKey, SyntaxKey,
    SyntaxTarget, Typography, commit, create_history, preset, redo, undo,
};

use crate::backup::{self, Restored};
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

/// Presses on one slider closer together than this share a history entry: a
/// held arrow key fires `change` on every repeat.
const SAME_GESTURE_MS: f64 = 1000.0;

/// How long a message stays: enough for one short sentence, longer when it
/// carries an Undo button.
const TOAST_MS: i32 = 4000;
const TOAST_UNDO_MS: i32 = 10_000;

/// The fusion source that follows the active palette.
pub const ACTIVE_SOURCE: &str = "__active__";

/// Equal apart from the name, so a no-op drag on a preset neither forks a
/// draft nor pushes a rename-only history entry.
pub fn same_content(a: &Palette, b: &Palette) -> bool {
    let mut renamed = a.clone();
    renamed.name.clone_from(&b.name);
    renamed == *b
}

/// A stored palette that was just deleted, kept while the message offers Undo.
#[derive(Clone, PartialEq)]
pub struct Removed {
    draft: bool,
    palette: Palette,
}

#[derive(Clone, Copy)]
pub struct Studio {
    pub history: RwSignal<History<Palette>>,
    pub drag: RwSignal<Option<Palette>>,
    pub toast: RwSignal<String>,
    pub toast_seq: RwSignal<u32>,
    pub removed: RwSignal<Option<Removed>>,
    /// Names of the stored drafts. A palette is a draft when its name is here,
    /// whatever the name looks like.
    pub drafts: RwSignal<Vec<String>>,
    pub saved: RwSignal<Vec<String>>,
    pub last_wip: RwSignal<Option<String>>,
    /// Themes in Compare columns 2..=6 (1..=5 names; Column 1 is always active).
    pub compare_names: RwSignal<Vec<String>>,
    /// Source names for Fusion (2..=6 entries; any may be `ACTIVE_SOURCE`).
    pub fusion_sources: RwSignal<Vec<String>>,
    /// The slider that made the newest history entry, and when.
    last_slide: StoredValue<Option<(&'static str, f64)>>,
    slide: StoredValue<&'static str>,
}

/// A second palette to stand next to the active one when none is chosen.
fn companion(active: &str) -> String {
    if active == "Nord" {
        "Wana Dark"
    } else {
        "Nord"
    }
    .to_string()
}

impl Studio {
    pub fn new(initial: Palette) -> Self {
        let mut compare: Vec<String> = storage::compare_list()
            .into_iter()
            .filter(|name| storage::resolve_any(name).is_some())
            .take(5)
            .collect();
        if compare.is_empty() {
            compare.push(companion(&initial.name));
        }
        let mut fusion = vec![ACTIVE_SOURCE.to_string()];
        fusion.extend(compare.iter().cloned());

        let studio = Self {
            history: RwSignal::new(create_history(initial)),
            drag: RwSignal::new(None),
            toast: RwSignal::new(String::new()),
            toast_seq: RwSignal::new(0),
            removed: RwSignal::new(None),
            drafts: RwSignal::new(storage::draft_names()),
            saved: RwSignal::new(storage::saved_names()),
            last_wip: RwSignal::new(storage::last_wip()),
            compare_names: RwSignal::new(compare),
            fusion_sources: RwSignal::new(fusion),
            last_slide: StoredValue::new(None),
            slide: StoredValue::new(""),
        };
        if let Some(copy) = storage::damaged_list() {
            studio.say(format!(
                "a stored palette list could not be read; a copy is in localStorage under {copy}"
            ));
        }
        studio
    }

    pub fn palette_untracked(&self) -> Palette {
        self.history.get_untracked().present
    }

    /// The working palette as another program should see it.
    pub fn export_palette(&self) -> Palette {
        let mut palette = self.history.get().present;
        palette.name = storage::plain_name(&palette.name).to_string();
        palette
    }

    pub fn is_draft(&self, name: &str) -> bool {
        self.drafts.with(|drafts| drafts.iter().any(|d| d == name))
    }

    pub fn refresh_lists(&self) {
        self.drafts.set(storage::draft_names());
        self.saved.set(storage::saved_names());
        self.last_wip.set(storage::last_wip());
        self.prune_unresolved_lists();
    }

    /// The palette behind `name`, read again whenever a stored one may have
    /// changed: an edit, the end of a drag, a save, a delete, another tab.
    pub fn resolve(&self, name: &str) -> Option<Palette> {
        self.history.track();
        self.drag.track();
        self.drafts.track();
        self.saved.track();
        storage::resolve_any(name)
    }

    /// Drop names that no longer resolve from Compare and Fusion.
    fn prune_unresolved_lists(&self) {
        let known = |name: &String| name == ACTIVE_SOURCE || storage::resolve_any(name).is_some();
        let active = self.palette_untracked().name;

        let compare = self.compare_names.get_untracked();
        let mut kept: Vec<String> = compare.iter().filter(|n| known(n)).cloned().collect();
        if kept.is_empty() {
            kept.push(companion(&active));
        }
        if kept != compare {
            storage::set_compare_list(&kept);
            self.compare_names.set(kept);
        }

        // Weights and locks go by position, so a lost source is replaced in place.
        let sources = self.fusion_sources.get_untracked();
        let kept: Vec<String> = sources
            .iter()
            .map(|n| {
                if known(n) {
                    n.clone()
                } else {
                    companion(&active)
                }
            })
            .collect();
        if kept != sources {
            self.fusion_sources.set(kept);
        }
    }

    pub fn say(&self, message: impl Into<String>) {
        self.removed.set(None);
        self.show(message.into(), TOAST_MS);
    }

    fn say_removed(&self, removed: Removed) {
        let message = format!("deleted {}", removed.palette.name);
        self.removed.set(Some(removed));
        self.show(message, TOAST_UNDO_MS);
    }

    pub fn dismiss_toast(&self) {
        self.removed.set(None);
        self.toast.set(String::new());
    }

    fn show(&self, message: String, for_ms: i32) {
        self.toast.set(message);
        // Only the latest sequence may clear the toast, so a new message
        // cancels the previous timer.
        let seq = self.toast_seq.get_untracked().wrapping_add(1);
        self.toast_seq.set(seq);
        #[cfg(target_arch = "wasm32")]
        {
            let studio = *self;
            wasm_bindgen_futures::spawn_local(async move {
                sleep_ms(for_ms).await;
                if studio.toast_seq.get_untracked() == seq {
                    studio.dismiss_toast();
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = for_ms;
    }

    /// Commit a palette replacement (preset load, saved load, import, shared).
    pub fn commit(&self, next: Palette) {
        self.commit_drag();
        let old = self.history.get_untracked();
        self.history.set(commit(old, next));
        self.last_slide.set_value(None);
    }

    /// Commit an edit to the active palette. A palette that is not a draft
    /// forks into one, so neither a preset nor a saved palette changes behind
    /// its name and every edit is stored somewhere.
    pub fn commit_edit(&self, mut next: Palette) {
        let before = self.palette_untracked().name;
        self.commit_drag();
        let active = self.palette_untracked();
        if next.name == before {
            next.name.clone_from(&active.name);
        }
        if same_content(&active, &next) {
            return;
        }
        let forked = self.fork(&mut next);
        self.commit(next);
        self.store_draft(forked);
    }

    /// Give a palette that is not a draft the name of a new one.
    fn fork(&self, palette: &mut Palette) -> bool {
        let is_draft = self
            .drafts
            .with_untracked(|drafts| drafts.contains(&palette.name));
        if !is_draft {
            palette.name = storage::unique_wip_name(&palette.name);
        }
        !is_draft
    }

    /// Write the active palette to its draft, creating the draft for a fork.
    fn store_draft(&self, forked: bool) {
        let palette = self.palette_untracked();
        let name = palette.name.clone();
        if !storage::save_draft(&name, &palette) {
            self.say(
                "browser storage refused the draft; download native JSON to keep this palette",
            );
            return;
        }
        storage::set_last_wip(Some(&name));
        self.last_wip.set(Some(name.clone()));
        if forked {
            self.drafts.set(storage::draft_names());
            self.say(format!("saved draft {name}"));
        }
    }

    /// Begin a drag if none is open, then mutate the palette in place.
    /// `on:input` fires many times per drag; only the first one snapshots the
    /// palette from before it.
    fn slide(&self, control: &'static str, edit: impl FnOnce(&mut Palette)) {
        if self.slide.get_value() != control {
            self.commit_drag();
        }
        if self.drag.get_untracked().is_none() {
            self.drag.set(Some(self.palette_untracked()));
            self.slide.set_value(control);
        }
        let mut draft = self.palette_untracked();
        edit(&mut draft);
        self.history.update(|h| h.present = draft);
    }

    pub fn set_primitive(&self, key: PrimitiveKey, value: Oklch) {
        self.slide(key.as_str(), |p| p.set_primitive(key, value));
    }

    /// Close a drag into one history entry, or into the entry the same slider
    /// made a moment ago.
    pub fn commit_drag(&self) {
        let Some(base) = self.drag.get_untracked() else {
            return;
        };
        let mut current = self.palette_untracked();
        let old = self.history.get_untracked();
        if same_content(&base, &current) {
            self.history.set(History {
                present: base,
                ..old
            });
            self.drag.set(None);
            return;
        }
        let control = self.slide.get_value();
        let now = now_ms();
        let same_gesture = self
            .last_slide
            .get_value()
            .is_some_and(|(last, at)| last == control && now - at < SAME_GESTURE_MS);
        let forked = self.fork(&mut current);
        self.history.set(if same_gesture && !forked {
            History {
                past: old.past,
                present: current,
                future: Vec::new(),
            }
        } else {
            commit(
                History {
                    present: base,
                    ..old
                },
                current,
            )
        });
        self.last_slide.set_value(Some((control, now)));
        self.drag.set(None);
        self.store_draft(forked);
    }

    /// A typed value is its own action, never part of an open drag.
    pub fn set_primitive_commit(&self, key: PrimitiveKey, value: Oklch) {
        self.commit_drag();
        let mut next = self.palette_untracked();
        next.set_primitive(key, value);
        self.commit_edit(next);
    }

    pub fn set_semantic(&self, key: SemanticKey, hue: HueKey) {
        self.commit_drag();
        let mut next = self.palette_untracked();
        next.semantic.set(key, hue);
        self.commit_edit(next);
    }

    pub fn set_syntax(&self, key: SyntaxKey, target: SyntaxTarget) {
        self.commit_drag();
        let mut next = self.palette_untracked();
        next.syntax.set(key, target);
        self.commit_edit(next);
    }

    /// Typography is part of the palette, so it uses the same drag/commit path
    /// as a colour slider: `input` mutates the draft, `change` lands one entry.
    pub fn set_typography(&self, typography: Typography, commit_now: bool) {
        if commit_now {
            self.edit_foundations(|f| f.typography = typography);
        } else {
            self.slide("typography", |p| p.foundations.typography = typography);
        }
    }

    pub fn edit_foundations(&self, edit: impl FnOnce(&mut Foundations)) {
        self.commit_drag();
        let mut next = self.palette_untracked();
        edit(&mut next.foundations);
        self.commit_edit(next);
    }

    /// Load a theme by name from WIP drafts, Saved palettes, or Built-in presets.
    pub fn load_any(&self, name: &str) {
        if let Some(draft) = storage::load_draft(name) {
            self.commit(draft);
            storage::set_last_wip(Some(name));
            self.last_wip.set(Some(name.to_string()));
            self.say(format!("resumed {name}"));
        } else if let Some(palette) = storage::load(name).or_else(|| preset(name)) {
            self.commit(palette);
            self.say(format!("loaded {name}"));
        } else {
            self.say(format!("the stored palette {name} cannot be read"));
        }
    }

    /// Open a palette that came from outside: an import, a link, a bridge file.
    /// It gets a free name when a different palette here already has its own,
    /// so neither one can later be stored over the other.
    pub fn open(&self, mut palette: Palette) -> String {
        let name = match storage::plain_name(&palette.name) {
            "" => "Untitled",
            name => name,
        };
        let taken = storage::resolve_any(name).is_some_and(|known| !same_content(&known, &palette));
        palette.name = if taken {
            storage::unique_name(name)
        } else {
            name.to_string()
        };
        let name = palette.name.clone();
        self.commit(palette);
        name
    }

    /// Start a new draft from `palette` and switch to it.
    pub fn save_as_new_wip(&self, mut palette: Palette) {
        self.commit_drag();
        palette.name = storage::unique_wip_name(&palette.name);
        self.commit(palette);
        self.store_draft(true);
    }

    /// The name a save would use, or why it cannot.
    fn save_target(&self, name: &str) -> Result<String, String> {
        let target = storage::plain_name(name);
        if target.is_empty() {
            return Err("give the palette a name first".into());
        }
        if preset(target).is_some() {
            return Err(format!(
                "{target} is a built-in preset; choose another name"
            ));
        }
        Ok(target.to_string())
    }

    /// Whether saving under `name` would replace a saved palette.
    pub fn replaces_saved(&self, name: &str) -> bool {
        let target = storage::plain_name(name);
        self.saved.with(|saved| saved.iter().any(|s| s == target))
    }

    /// Save the active palette. A draft stays open as a draft; anything else
    /// becomes the saved palette, so its name shows where it is stored.
    pub fn save_active(&self, name: &str) -> Result<(), String> {
        let target = self.save_target(name)?;
        self.commit_drag();
        let mut palette = self.palette_untracked();
        if !storage::save(&target, &palette) {
            return Err("browser storage refused the save; the palette is unsaved".into());
        }
        if !self.drafts.get_untracked().contains(&palette.name) {
            palette.name.clone_from(&target);
            self.commit(palette);
        }
        self.refresh_lists();
        self.say(format!("saved {target}"));
        Ok(())
    }

    /// The saved name a draft goes back to when none is typed.
    pub fn promote_target(&self, draft: &str) -> String {
        let name = storage::plain_name(draft);
        if preset(name).is_some() {
            storage::unique_name(&format!("{name} Custom"))
        } else {
            name.to_string()
        }
    }

    /// Turn the active draft into the saved palette `target`.
    pub fn promote_active(&self, target: &str) -> Result<(), String> {
        let target = self.save_target(target)?;
        self.commit_drag();
        let mut palette = self.palette_untracked();
        let draft = palette.name.clone();
        if !storage::save(&target, &palette) {
            return Err("browser storage refused the save".into());
        }
        storage::delete_draft(&draft);
        palette.name.clone_from(&target);
        self.commit(palette);
        self.forget_last_wip(&draft);
        self.refresh_lists();
        self.say(format!("promoted {draft} → {target}"));
        Ok(())
    }

    fn forget_last_wip(&self, name: &str) {
        if self.last_wip.get_untracked().as_deref() == Some(name) {
            storage::set_last_wip(storage::draft_names().first().map(String::as_str));
        }
    }

    pub fn delete_wip(&self, name: &str) {
        let palette = storage::load_draft(name);
        if !storage::delete_draft(name) {
            self.say("browser storage refused the delete");
            return;
        }
        self.forget_last_wip(name);
        self.finish_delete(name, true, palette);
    }

    pub fn delete_saved(&self, name: &str) {
        let palette = storage::load(name);
        if !storage::delete(name) {
            self.say("browser storage refused the delete");
            return;
        }
        self.finish_delete(name, false, palette);
    }

    fn finish_delete(&self, name: &str, draft: bool, palette: Option<Palette>) {
        self.refresh_lists();
        match palette {
            Some(palette) => self.say_removed(Removed { draft, palette }),
            None => self.say(format!("deleted {name}")),
        }
    }

    /// Put the palette that was just deleted back, beside anything that has
    /// taken its name since.
    pub fn restore_removed(&self) {
        let Some(Removed { draft, palette }) = self.removed.get_untracked() else {
            return;
        };
        let (name, stored) = if draft {
            let name = storage::unique_wip_name(&palette.name);
            let stored = storage::save_draft(&name, &palette);
            (name, stored)
        } else {
            let name = storage::unique_name(&palette.name);
            let stored = storage::save(&name, &palette);
            (name, stored)
        };
        self.refresh_lists();
        self.say(if stored {
            format!("restored {name}")
        } else {
            "browser storage refused the restore".to_string()
        });
    }

    /// A file with every stored palette and how many it holds. The palette on
    /// screen is in it too, even when nothing has stored it yet.
    pub fn backup(&self) -> (String, usize) {
        self.commit_drag();
        let mut lists = storage::lists();
        let active = self.palette_untracked();
        if !storage::resolve_any(&active.name).is_some_and(|known| same_content(&known, &active)) {
            backup::add_draft(&mut lists, active);
        }
        let count = lists.saved.len() + lists.drafts.len();
        (backup::write(&lists), count)
    }

    /// Add the palettes of a backup to the ones here. It replaces nothing, and
    /// the palette on screen stays.
    pub fn restore(&self, text: &str) -> Result<Restored, String> {
        self.commit_drag();
        let mut lists = storage::lists();
        let restored = backup::merge(&mut lists, text)?;
        if restored.added > 0 && !storage::store_lists(&lists) {
            return Err("browser storage refused the restore; nothing was changed".into());
        }
        self.refresh_lists();
        self.say(restored.summary());
        Ok(restored)
    }

    /// Ignores a list with nothing in it that this browser can show.
    pub fn set_compare_names(&self, names: Vec<String>) {
        let known: Vec<String> = names
            .into_iter()
            .filter(|n| storage::resolve_any(n).is_some())
            .take(5)
            .collect();
        if !known.is_empty() {
            storage::set_compare_list(&known);
            self.compare_names.set(known);
        }
    }

    pub fn do_undo(&self) {
        self.travel(undo);
    }

    pub fn do_redo(&self) {
        self.travel(redo);
    }

    /// Move through history. The stored draft follows what is on screen, but a
    /// draft that was deleted or promoted since is not brought back.
    fn travel(&self, step: fn(History<Palette>) -> History<Palette>) {
        self.commit_drag();
        self.history.set(step(self.history.get_untracked()));
        self.last_slide.set_value(None);
        let name = self.palette_untracked().name;
        if self.drafts.get_untracked().contains(&name) {
            self.store_draft(false);
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn now_ms() -> f64 {
    js_sys::Date::now()
}

#[cfg(not(target_arch = "wasm32"))]
fn now_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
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

#[cfg(test)]
mod tests {
    use super::*;
    use themr_engine::NeutralKey;

    const RED: PrimitiveKey = PrimitiveKey::Hue(HueKey::Red);
    const BLUE: PrimitiveKey = PrimitiveKey::Hue(HueKey::Blue);

    /// Storage is per thread on the host and every test has its own thread.
    fn studio(name: &str) -> (Owner, Studio) {
        let owner = Owner::new();
        owner.set();
        (owner, Studio::new(preset(name).unwrap()))
    }

    fn grey(l: f64) -> Oklch {
        Oklch::new(l, 0.0, 0.0)
    }

    #[test]
    fn editing_a_preset_or_a_saved_palette_forks_a_stored_draft() {
        let (_owner, s) = studio("Nord");
        s.set_primitive_commit(RED, grey(0.5));
        assert_eq!(s.palette_untracked().name, "Nord (WIP)");
        assert_eq!(
            storage::load_draft("Nord (WIP)").unwrap(),
            s.palette_untracked()
        );

        s.promote_active("Mine").unwrap();
        assert!(s.drafts.get_untracked().is_empty());
        s.set_primitive_commit(RED, grey(0.6));
        assert_eq!(s.palette_untracked().name, "Mine (WIP)");
        assert_eq!(storage::load("Mine").unwrap().hues.red, grey(0.5));
        assert_eq!(s.promote_target("Mine (WIP)"), "Mine");
        assert_eq!(s.promote_target("Nord (WIP)"), "Nord Custom");
    }

    #[test]
    fn undo_and_redo_keep_the_stored_draft_in_step() {
        let (_owner, s) = studio("Nord");
        s.set_primitive_commit(RED, grey(0.5));
        s.set_primitive_commit(RED, grey(0.6));
        s.do_undo();
        assert_eq!(
            storage::load_draft("Nord (WIP)").unwrap().hues.red,
            grey(0.5)
        );
        s.do_redo();
        assert_eq!(
            storage::load_draft("Nord (WIP)").unwrap().hues.red,
            grey(0.6)
        );
        s.do_undo();
        s.do_undo();
        assert_eq!(s.palette_untracked(), preset("Nord").unwrap());
    }

    #[test]
    fn undo_does_not_bring_back_a_deleted_draft() {
        let (_owner, s) = studio("Nord");
        s.set_primitive_commit(RED, grey(0.5));
        s.set_primitive_commit(RED, grey(0.6));
        s.delete_wip("Nord (WIP)");
        s.do_undo();
        assert!(storage::draft_names().is_empty());
        s.set_primitive_commit(BLUE, grey(0.4));
        assert_eq!(storage::draft_names(), ["Nord (WIP)"]);
    }

    #[test]
    fn a_deleted_palette_can_be_restored() {
        let (_owner, s) = studio("Nord");
        s.save_active("Mine").unwrap();
        s.delete_saved("Mine");
        assert!(storage::saved_names().is_empty());
        s.restore_removed();
        assert_eq!(storage::saved_names(), ["Mine"]);

        s.set_primitive_commit(RED, grey(0.5));
        s.delete_wip("Mine (WIP)");
        s.restore_removed();
        assert_eq!(storage::draft_names(), ["Mine (WIP)"]);
        assert!(s.removed.get_untracked().is_none());
    }

    #[test]
    fn a_palette_from_outside_never_takes_over_a_name() {
        let (_owner, s) = studio("Nord");
        s.set_primitive_commit(RED, grey(0.5));
        let draft = s.palette_untracked();

        let mut shared = preset("Nord").unwrap();
        shared.name = "Nord (WIP)".into();
        shared.hues.red = grey(0.9);
        assert_eq!(s.open(shared), "Nord 2");
        s.set_primitive_commit(BLUE, grey(0.4));
        assert_eq!(s.palette_untracked().name, "Nord 2 (WIP)");
        assert_eq!(storage::load_draft("Nord (WIP)").unwrap(), draft);
        assert_eq!(
            s.open(preset("Nord").unwrap()),
            "Nord",
            "the same palette keeps it"
        );
    }

    #[test]
    fn one_gesture_is_one_entry_and_another_slider_starts_a_new_one() {
        let (_owner, s) = studio("Nord");
        for l in [0.50, 0.51, 0.52] {
            s.set_primitive(RED, grey(l));
            s.commit_drag();
        }
        assert_eq!(s.history.get_untracked().past.len(), 1);
        s.set_primitive(BLUE, grey(0.4));
        s.set_primitive(RED, grey(0.6));
        assert_eq!(s.history.get_untracked().past.len(), 2);
        s.commit_drag();
        assert_eq!(s.history.get_untracked().past.len(), 3);
        s.do_undo();
        s.do_undo();
        assert_eq!(s.palette_untracked().hues.red, grey(0.52));
        s.do_undo();
        assert_eq!(s.palette_untracked().name, "Nord");
    }

    #[test]
    fn undo_in_the_middle_of_a_drag_returns_to_before_it() {
        let (_owner, s) = studio("Nord");
        s.set_primitive(RED, grey(0.5));
        s.do_undo();
        assert_eq!(s.palette_untracked(), preset("Nord").unwrap());
        s.do_redo();
        assert_eq!(s.palette_untracked().hues.red, grey(0.5));
    }

    #[test]
    fn a_drag_that_ends_where_it_began_changes_nothing() {
        let (_owner, s) = studio("Nord");
        let bg = PrimitiveKey::Neutral(NeutralKey::Bg);
        let start = s.palette_untracked().primitive(bg);
        s.set_primitive(bg, grey(0.9));
        s.set_primitive(bg, start);
        s.commit_drag();
        assert_eq!(s.palette_untracked(), preset("Nord").unwrap());
        assert!(s.history.get_untracked().past.is_empty());
        assert!(storage::draft_names().is_empty());
    }

    #[test]
    fn a_refused_write_is_reported_and_loses_no_edit() {
        let (_owner, s) = studio("Nord");
        storage::raw::refuse_writes(true);
        s.set_primitive_commit(RED, grey(0.5));
        assert!(s.toast.get_untracked().contains("refused"));
        s.set_primitive_commit(RED, grey(0.6));
        assert_eq!(s.palette_untracked().name, "Nord (WIP)");
        assert_eq!(s.palette_untracked().hues.red, grey(0.6));
        assert!(s.save_active("Mine").is_err());
    }

    #[test]
    fn a_damaged_list_is_kept_when_the_next_save_replaces_it() {
        let key = "themr.studio.palettes.v1";
        storage::raw::set(key, "{\"Mine\": tru");
        let (_owner, s) = studio("Nord");
        assert!(s.toast.get_untracked().contains("could not be read"));
        s.save_active("Mine").unwrap();
        assert_eq!(
            storage::raw::get(&format!("{key}.damaged")).as_deref(),
            Some("{\"Mine\": tru")
        );
    }

    #[test]
    fn a_preset_name_cannot_be_saved_over() {
        let (_owner, s) = studio("Nord");
        assert!(s.save_active("Nord (WIP)").is_err());
        assert!(s.save_active("  ").is_err());
        s.save_active("Mine").unwrap();
        assert!(s.replaces_saved(" Mine "));
        assert_eq!(s.palette_untracked().name, "Mine");
    }

    #[test]
    fn a_deleted_fusion_source_leaves_the_others_in_place() {
        let (_owner, s) = studio("Nord");
        s.save_active("Mine").unwrap();
        s.fusion_sources
            .set(vec!["Mine".into(), "Dracula".into(), ACTIVE_SOURCE.into()]);
        s.delete_saved("Mine");
        assert_eq!(
            s.fusion_sources.get_untracked(),
            ["Nord", "Dracula", ACTIVE_SOURCE]
        );
    }

    #[test]
    fn a_compare_list_with_nothing_known_is_ignored() {
        let (_owner, s) = studio("Nord");
        let before = s.compare_names.get_untracked();
        s.set_compare_names(vec!["Nobody".into()]);
        assert_eq!(s.compare_names.get_untracked(), before);
        s.set_compare_names(vec!["Nobody".into(), "Dracula".into()]);
        assert_eq!(s.compare_names.get_untracked(), ["Dracula"]);
    }

    /// Local storage as v0.7.0 left it, recorded from that build. See
    /// `docs/STABILITY.md`: it is never regenerated.
    fn open_v0_7_storage() -> (Owner, Studio) {
        let text = include_str!("../fixtures/local-storage-v0.7.0.json");
        let items: std::collections::BTreeMap<String, String> = serde_json::from_str(text).unwrap();
        for (key, value) in &items {
            storage::raw::set(key, value);
        }
        let owner = Owner::new();
        owner.set();
        (
            owner,
            Studio::new(storage::restore_current().expect("the working palette")),
        )
    }

    #[test]
    fn local_storage_from_v0_7_still_opens() {
        let (_owner, s) = open_v0_7_storage();
        assert_eq!(s.toast.get_untracked(), "", "nothing to complain about");
        assert_eq!(s.palette_untracked().name, "Wana Dark (WIP)");
        assert_eq!(s.drafts.get_untracked(), ["Nord (WIP)", "Wana Dark (WIP)"]);
        assert_eq!(
            s.saved.get_untracked(),
            ["Mine é \"quoted\"", "Slot Mapped"]
        );
        assert_eq!(
            s.last_wip.get_untracked().as_deref(),
            Some("Wana Dark (WIP)")
        );
        assert_eq!(s.compare_names.get_untracked(), ["Slot Mapped"]);
        let mine = storage::load("Mine é \"quoted\"").unwrap();
        assert_eq!(mine.hues.red.l, 0.5);
        assert!(storage::load("Slot Mapped").unwrap().slot_map.len() > 4);
        assert!(!storage::chrome_enabled());
        assert!(storage::onboarded());
        assert!(storage::lessons_done().contains("colour"));
    }

    #[test]
    fn a_backup_fills_an_empty_browser_with_the_same_palettes() {
        let (_owner, s) = open_v0_7_storage();
        let before = storage::lists();
        let (file, count) = s.backup();
        assert_eq!(count, 4);
        assert_eq!(file, include_str!("../fixtures/backup-1.json"));
        assert_eq!(s.backup().0, file, "the same palettes give the same bytes");

        for name in s.drafts.get_untracked() {
            s.delete_wip(&name);
        }
        for name in s.saved.get_untracked() {
            s.delete_saved(&name);
        }
        let restored = s.restore(&file).unwrap();
        assert_eq!((restored.added, restored.already_here), (4, 0));
        assert_eq!(restored.renamed, []);
        assert_eq!(storage::lists(), before);
        assert_eq!(s.saved.get_untracked().len(), 2);

        let again = s.restore(&file).unwrap();
        assert_eq!((again.added, again.already_here), (0, 4));
        assert_eq!(storage::lists(), before);
    }

    #[test]
    fn a_restore_never_replaces_a_palette() {
        let (_owner, s) = studio("Nord");
        s.set_primitive_commit(RED, grey(0.5));
        s.save_active("Mine").unwrap();
        let (file, _) = s.backup();
        s.set_primitive_commit(RED, grey(0.6));
        s.save_active("Mine").unwrap();
        let on_screen = s.palette_untracked();

        let restored = s.restore(&file).unwrap();
        assert_eq!(
            restored.renamed,
            [
                ("Mine".to_string(), "Mine 2".to_string()),
                ("Nord (WIP)".to_string(), "Nord 2 (WIP)".to_string()),
            ]
        );
        assert!(restored.details().contains("Mine is now Mine 2"));
        assert_eq!(storage::load("Mine").unwrap().hues.red, grey(0.6));
        assert_eq!(storage::load("Mine 2").unwrap().hues.red, grey(0.5));
        assert_eq!(s.palette_untracked(), on_screen);
        assert_eq!(s.restore(&file).unwrap().added, 0, "twice adds nothing");
    }

    #[test]
    fn a_backup_holds_the_unsaved_palette_on_screen() {
        let (_owner, s) = studio("Nord");
        assert_eq!(s.backup().1, 0, "a preset needs no backup");
        let mut imported = preset("Nord").unwrap();
        imported.name = "Imported".into();
        imported.hues.red = grey(0.5);
        s.open(imported);
        let (file, count) = s.backup();
        assert_eq!(count, 1);
        assert!(storage::draft_names().is_empty(), "a backup stores nothing");
        s.restore(&file).unwrap();
        assert_eq!(storage::draft_names(), ["Imported (WIP)"]);
    }

    #[test]
    fn a_damaged_backup_entry_is_named_and_the_rest_restored() {
        let (_owner, s) = studio("Nord");
        s.save_active("Mine").unwrap();
        storage::raw::set(
            "themr.studio.drafts.v1",
            r#"{"Broken (WIP)":"{oops","Newer (WIP)":"{\"schema\":\"themr.palette/2\"}"}"#,
        );
        let (file, count) = s.backup();
        assert_eq!(count, 3, "what cannot be read is still carried");
        s.delete_saved("Mine");
        let restored = s.restore(&file).unwrap();
        assert_eq!(restored.added, 1);
        assert_eq!(restored.unreadable, ["Broken (WIP)", "Newer (WIP)"]);
        assert!(restored.details().contains("Broken (WIP)"));
        assert_eq!(storage::saved_names(), ["Mine"]);
    }

    #[test]
    fn a_restore_that_does_not_fit_changes_nothing() {
        let (_owner, s) = open_v0_7_storage();
        let (file, _) = s.backup();
        s.delete_saved("Slot Mapped");
        s.delete_wip("Nord (WIP)");
        let before = storage::lists();
        storage::raw::refuse_key("themr.studio.drafts.v1");
        assert!(s.restore(&file).unwrap_err().contains("nothing"));
        assert_eq!(storage::lists(), before);
    }

    #[test]
    fn other_files_are_refused_with_a_reason() {
        let (_owner, s) = studio("Nord");
        let native = themr_engine::to_native_json(&s.palette_untracked());
        assert!(s.restore(&native).unwrap_err().contains("Import"));
        assert!(s.restore("base00: \"282828\"").is_err());
        let newer = r#"{"schema":"themr.backup/2","saved":{}}"#;
        assert!(s.restore(newer).unwrap_err().contains("themr.backup/2"));
    }
}
