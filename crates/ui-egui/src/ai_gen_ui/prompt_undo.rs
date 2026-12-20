//! Ctrl+Z in the prompt box after the prompt was replaced whole: by Load from layer, Enhance or Restore prompt (#34).
//!
//! The framework's text field undoes what was typed in it. A prompt the app puts in is not typed: the field's own
//! history starts again at it, and an Undo it has no step for goes on to the app, which undid the document. So the
//! prompts replaced are kept here, and while the box has the keyboard focus its Undo and Redo end here ([`takes`]).

use super::{AiGenUi, tr};
use crate::PhotocraftApp;
use craft::ui::runtime::focus;

/// How many replaced prompts are kept.
const MAX_STEPS: usize = 50;

/// The prompt, with what the panel says about the enhancement that wrote it.
#[derive(Clone, Debug, PartialEq)]
struct Kept {
    prompt: String,
    before_enhance: Option<String>,
    enhanced_by: String,
    enhanced_style: String,
}

impl Kept {
    fn of(ui: &AiGenUi) -> Self {
        Self {
            prompt: ui.prompt.clone(),
            before_enhance: ui.before_enhance.clone(),
            enhanced_by: ui.enhanced_by.clone(),
            enhanced_style: ui.enhanced_style.clone(),
        }
    }

    fn put(self, ui: &mut AiGenUi) {
        (ui.prompt, ui.before_enhance, ui.enhanced_by, ui.enhanced_style) = (self.prompt, self.before_enhance, self.enhanced_by, self.enhanced_style);
    }
}

/// The prompts the box held before the app replaced them, and the box itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PromptUndo {
    undo: Vec<Kept>,
    redo: Vec<Kept>,
    /// The prompt box, as last drawn.
    field: Option<egui::Id>,
    /// A button of the panel replaces the prompt: the box takes the focus once it can.
    focus: bool,
}

impl PromptUndo {
    /// The prompt box was drawn as `field`.
    pub(super) fn drawn(&mut self, field: egui::Id) {
        self.field = Some(field);
    }
}

/// Run `replace`, which may put another prompt in the box; the one it replaces can be undone to.
pub(super) fn replacing<R>(app: &mut PhotocraftApp, replace: impl FnOnce(&mut PhotocraftApp) -> R) -> R {
    let before = Kept::of(&app.ui.ai_gen);
    let out = replace(app);
    if before.prompt != app.ui.ai_gen.prompt {
        let steps = &mut app.ui.ai_prompt;
        steps.redo.clear();
        steps.undo.push(before);
        if steps.undo.len() > MAX_STEPS {
            steps.undo.remove(0);
        }
    }
    out
}

/// The prompt was typed in: what was undone is not redone over it.
pub(super) fn typed(app: &mut PhotocraftApp) {
    app.ui.ai_prompt.redo.clear();
}

/// The user pressed a button that replaces the prompt, now or when its job ends: the box takes the focus then, so
/// Ctrl+Z is the prompt's.
pub(super) fn focus_after(app: &mut PhotocraftApp) {
    app.ui.ai_prompt.focus = true;
}

/// Once a frame, before the panel's buttons: the user went on to something else (a press or a key) while the prompt
/// was being enhanced, so the box doesn't take the focus from it.
pub(super) fn follow(app: &mut PhotocraftApp, ui: &egui::Ui) {
    if app.ui.ai_prompt.focus && ui.input(|i| i.pointer.any_pressed() || i.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))) {
        app.ui.ai_prompt.focus = false;
    }
}

/// Whether the box, drawn now and `enabled`, takes the focus.
pub(super) fn take_focus(app: &mut PhotocraftApp, enabled: bool) -> bool {
    enabled && std::mem::take(&mut app.ui.ai_prompt.focus)
}

/// The prompt to put back for `id` (`edit.undo`, `edit.redo`): the last one kept that isn't the one in the box.
fn kept_at(app: &PhotocraftApp, id: &str) -> Option<usize> {
    let steps = match id {
        "edit.undo" => &app.ui.ai_prompt.undo,
        "edit.redo" => &app.ui.ai_prompt.redo,
        _ => return None,
    };
    steps.iter().rposition(|kept| kept.prompt != app.ui.ai_gen.prompt)
}

fn focused(app: &PhotocraftApp) -> bool {
    app.ui.ai_prompt.field.is_some_and(|field| focus::is_focused(app.ctx(), field))
}

/// Whether `id` puts back a prompt now: the box has the focus and there is one to put back.
pub(crate) fn has_step(app: &PhotocraftApp, id: &str) -> bool {
    kept_at(app, id).is_some() && focused(app)
}

/// Undo or Redo (`id`) the focused field had no step for. With the focus in the prompt box it puts back the prompt last
/// replaced (or the one undone). Returns whether the command ends here: a key always does, so Ctrl+Z in the box never
/// undoes the document; a menu's goes on to the document when there is no prompt to put back.
pub(crate) fn takes(app: &mut PhotocraftApp, id: &str, by_key: bool) -> bool {
    let redo = id == "edit.redo";
    if !(redo || id == "edit.undo") || !focused(app) {
        return false;
    }
    let at = kept_at(app, id);
    let PromptUndo { undo, redo: undone, .. } = &mut app.ui.ai_prompt;
    let (from, to) = if redo { (undone, undo) } else { (undo, undone) };
    if let Some(at) = at {
        to.push(Kept::of(&app.ui.ai_gen));
        from.truncate(at + 1);
        if let Some(kept) = from.pop() {
            kept.put(&mut app.ui.ai_gen);
        }
        return true;
    }
    if by_key {
        app.ui.status = tr(if redo { "Nothing to redo in the prompt" } else { "Nothing to undo in the prompt" }).to_string();
        app.ui.status_error = false;
    }
    by_key
}
