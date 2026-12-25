//! Shared UI state. One place owns every mutation so undo behaves the same for
//! a slider drag, a preset load, an import, and a gamut fix.

use leptos::prelude::*;
use themr_engine::{
    Foundations, History, Oklch, Palette, PrimitiveKey, SemanticKey, SyntaxKey, SyntaxTarget,
    Typography, commit, create_history, preset, redo, undo,
};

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

/// What the main pane shows: the preview scenes or one foundation workspace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Workspace {
    Preview,
    Type,
    Map,
    Ramp,
}

#[derive(Clone, Copy)]
pub struct Studio {
    pub history: RwSignal<History<Palette>>,
    pub drag: RwSignal<Option<Palette>>,
    pub toast: RwSignal<String>,
    pub toast_seq: RwSignal<u32>,
}

impl Studio {
    pub fn new(initial: Palette) -> Self {
        Self {
            history: RwSignal::new(create_history(initial)),
            drag: RwSignal::new(None),
            toast: RwSignal::new(String::new()),
            toast_seq: RwSignal::new(0),
        }
    }

    pub fn palette_untracked(&self) -> Palette {
        self.history.get_untracked().present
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

    pub fn commit(&self, next: Palette) {
        let old = self.history.get_untracked();
        self.history.set(commit(old, next));
        self.drag.set(None);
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

    /// Close a drag into exactly one history entry.
    pub fn commit_drag(&self) {
        let Some(base) = self.drag.get_untracked() else {
            return;
        };
        let current = self.palette_untracked();
        if base == current {
            self.drag.set(None);
            return;
        }
        let old = self.history.get_untracked();
        let merged = commit(
            History {
                past: old.past,
                present: base,
                future: old.future,
            },
            current,
        );
        self.history.set(merged);
        self.drag.set(None);
    }

    /// A typed value is its own action: close any open drag first so the two
    /// never merge, and skip the entry when nothing actually changed.
    pub fn set_primitive_commit(&self, key: PrimitiveKey, value: Oklch) {
        self.commit_drag();
        let before = self.palette_untracked();
        let mut next = before.clone();
        next.set_primitive(key, value);
        if next != before {
            self.commit(next);
        }
    }

    pub fn set_semantic(&self, key: SemanticKey, hue: themr_engine::HueKey) {
        let mut draft = self.palette_untracked();
        draft.semantic.set(key, hue);
        self.commit(draft);
    }

    pub fn set_syntax(&self, key: SyntaxKey, target: SyntaxTarget) {
        let mut draft = self.palette_untracked();
        draft.syntax.set(key, target);
        self.commit(draft);
    }

    /// Typography is part of the palette, so it uses the same drag/commit path
    /// as a colour slider: `input` mutates the draft, `change` lands one entry.
    pub fn set_typography(&self, typography: Typography, commit: bool) {
        if self.drag.get_untracked().is_none() {
            self.drag.set(Some(self.palette_untracked()));
        }
        let mut draft = self.palette_untracked();
        draft.foundations.typography = typography;
        self.history.update(|h| h.present = draft);
        if commit {
            self.commit_drag();
        }
    }

    pub fn edit_foundations(&self, edit: impl FnOnce(&mut Foundations)) {
        self.commit_drag();
        let mut next = self.palette_untracked();
        let before = next.foundations.clone();
        edit(&mut next.foundations);
        if next.foundations != before {
            self.commit(next);
        }
    }

    pub fn load_preset(&self, name: &str) {
        if let Some(p) = preset(name) {
            self.commit(p);
            self.say(format!("loaded {name}"));
        }
    }

    pub fn do_undo(&self) {
        let old = self.history.get_untracked();
        self.history.set(undo(old));
        self.drag.set(None);
    }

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
