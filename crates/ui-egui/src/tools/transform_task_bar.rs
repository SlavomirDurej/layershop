//! Free Transform's contextual task bar, using the framework's shared `TaskBar`.
//! Presets edit the open box; Cancel and Done use the existing session actions.
//! Crop, Warp, Transform Selection, Content-Aware Scale and Frame keep their controls.

use craft::behavior::IconId;
use craft::draw::ui::transform::TransformPhase;
use craft::theme::Variant;
use craft::ui::buttons::{Button, IconButton, ToggleButton};
use craft::ui::canvas_controls::TaskBar;
use craft::ui::contract::{Bind, Entry, Props as _, Show as _, Trigger};
use craft::ui::display::Divider;
use craft::ui::menu::Menu;
use craft::ui::runtime::access::PopupKind;
use craft::ui::runtime::env::{Env, ShellEntry};
use serde_json::json;

use crate::PhotocraftApp;
use crate::state::{FreeTransform, TaskBarContext, Tool};

enum Action {
    Preset(&'static str),
    Cancel,
    Done,
    /// The AI toggle, turned on or off.
    Ai(bool),
    /// A row of the AI menu: a model, or Upscale Models….
    AiMenu(AiPick),
}

/// A row of the AI toggle's menu.
#[derive(Clone, Debug, PartialEq)]
enum AiPick {
    Model(&'static str),
    Settings,
}

#[derive(Clone, Copy)]
struct ShownRect {
    session: u64,
    rect: [f32; 4],
}

fn shown_id() -> egui::Id {
    egui::Id::unique("free-transform-task-bar-rect")
}

fn chrome_hides_bar(app: &PhotocraftApp) -> bool {
    let chrome = craft::ui::shell::chrome_state(app.ctx(), egui::ViewportId::ROOT);
    chrome.chrome_hidden || chrome.panels_hidden
}

fn open_box(app: &PhotocraftApp, chrome_hides_bar: bool) -> Option<&FreeTransform> {
    let active = app.session.active()?;
    let preview = app.transform_preview.as_ref()?;
    if !app.ui.panels.context_task_bar
        || app.ui.tool == Tool::Crop
        || app.dialog_open()
        // Tab hides the editor chrome and Shift+Tab hides the dock while keeping the tool controls.
        || chrome_hides_bar
        || preview.doc.id != active.doc.id
        || crate::transform_tool::committing(app).is_some()
    {
        return None;
    }
    app.ui.transform.as_ref().filter(|t| {
        t.session.phase() == TransformPhase::Box
            && !t.selection
            && t.content_aware.is_none()
            // Main's Frame tool has its own task bar and must keep it.
            && !crate::frame_tool::frame_transform(t)
    })
}

pub fn eligible(app: &PhotocraftApp) -> bool {
    open_box(app, chrome_hides_bar(app)).is_some()
}

pub(crate) fn shown_rect(app: &PhotocraftApp, ctx: &egui::Context) -> Option<[f32; 4]> {
    let session = open_box(app, chrome_hides_bar(app))?.id;
    let shown = ctx.data(|data| data.get_temp::<ShownRect>(shown_id()))?;
    (shown.session == session).then_some(shown.rect)
}

/// Called on the document's primary canvas, where the framework shows its transform.
pub fn show(app: &mut PhotocraftApp, ui: &mut egui::Ui, area: egui::Rect) -> bool {
    // The shell publishes its stored state after the body. While drawing, read the same pass as the dock.
    let shell = Env::of(ui).get::<ShellEntry>().0;
    let hidden = shell.map_or_else(|| chrome_hides_bar(app), |shell| shell.chrome_hidden() || shell.panels_hidden());
    // The canvas run that shows the bar records where; a replay of that run shows it there still.
    let Some(transform) = open_box(app, hidden).cloned() else {
        ui.ctx().data_mut(|data| data.remove::<ShownRect>(shown_id()));
        return false;
    };
    let (session, corners) = (transform.id, transform.session.quad());
    if let Some(doc) = app.session.active().map(|d| d.doc.id.0) {
        app.ui.enter_task_bar_context(TaskBarContext::Transform { doc, session });
    }
    let ctx = ui.ctx().clone();
    // AI upscaling: whether it can run on this box, and the models it can run.
    let ai = crate::ai_gen_ui::upscale::bar_ai(app, ui.input(|i| i.time), &transform);
    let ai_on = transform.ai_scale.is_some();
    let mut place = app.ui.panels.task_bar;
    let shown = TaskBar::new(tl!("Contextual Task Bar"), &corners, Bind::bound(&mut place)).show(ui, area, |ui, cx| {
        let mut action = None;
        // With AI on the box only scales: no turns or flips.
        let only_scales = tl!(crate::transform_tool::AI_ONLY_SCALES);
        for (icon, label, id) in [
            ("rotate_ccw", tl!("Rotate 90° Counter Clockwise"), "edit.transform.rotate90Ccw"),
            ("rotate_cw", tl!("Rotate 90° Clockwise"), "edit.transform.rotate90Cw"),
        ] {
            let mut button = IconButton::new(IconId::new(icon)).label(label).enabled(!ai_on);
            if ai_on {
                button = button.tooltip(only_scales);
            }
            if button.show(ui).clicked() {
                action = Some(Action::Preset(id));
            }
        }
        for (label, id) in [(tl!("Flip Horizontal"), "edit.transform.flipHorizontal"), (tl!("Flip Vertical"), "edit.transform.flipVertical")] {
            let mut button = Button::new(label).enabled(!ai_on);
            if ai_on {
                button = button.tooltip(only_scales);
            }
            if button.show(ui).clicked() {
                action = Some(Action::Preset(id));
            }
        }
        cx.more_menu(ui);
        // AI and its menu, set apart: Done upscales the layer onto the box with a model; the menu picks the model.
        Divider::vertical().show(ui);
        let tip = match &ai.why_not {
            Some(why) => why.clone(),
            None => tl!("AI upscaling: Done makes the layer larger with the model, then resizes it onto the box").to_string(),
        };
        let toggle = ToggleButton::new(tl!("AI"), Bind::given(ai_on)).enabled(ai.why_not.is_none()).tooltip(tip).show(ui);
        if let Some(on) = toggle.events.committed() {
            action = Some(Action::Ai(*on));
        }
        let menu_label = tl!("AI upscale model").to_string();
        let dots = IconButton::new(IconId::new("ellipsis")).label(menu_label.clone()).tooltip(menu_label.clone()).popup(PopupKind::Menu).show(ui);
        let mut entries: Vec<Entry<AiPick>> = ai.models.iter().map(|(id, name)| Entry::new(AiPick::Model(id), name.to_string()).checked(ai.model.as_deref() == Some(*id))).collect();
        if !entries.is_empty() {
            entries.push(Entry::separator());
        }
        entries.push(Entry::new(AiPick::Settings, tl!("Upscale Models…").to_string()));
        if let Some(pick) = Menu::new(menu_label).opened_by(&dots, Trigger::Press).pick(ui, &entries).picked {
            action = Some(Action::AiMenu(pick));
        }
        Divider::vertical().show(ui);
        if Button::new(tl!("Cancel")).show(ui).clicked() {
            action = Some(Action::Cancel);
        }
        if Button::new(tl!("Done")).variant(Variant::PRIMARY).show(ui).clicked() {
            action = Some(Action::Done);
        }
        action
    });
    app.ui.panels.task_bar = place;
    match shown.inner.flatten() {
        Some(Action::Ai(on)) => crate::ai_gen_ui::upscale::set_bar_ai(app, on),
        Some(Action::AiMenu(AiPick::Model(id))) => crate::ai_gen_ui::upscale::set_bar_model(app, id),
        Some(Action::AiMenu(AiPick::Settings)) => crate::ai_gen_ui::upscale::open_settings(app),
        Some(Action::Preset(id)) => {
            if let Err(error) = crate::menus::invoke(app, &ctx, id, json!({})) {
                app.ui.status = error;
                app.ui.status_error = true;
            }
        }
        Some(Action::Cancel) => crate::transform_tool::cancel(app),
        Some(Action::Done) => crate::transform_tool::commit(app),
        None => {}
    }
    if shown.output.hide {
        app.ui.panels.context_task_bar = false;
    }
    if open_box(app, hidden).is_some_and(|t| t.id == session) {
        let r = shown.output.rect;
        ctx.data_mut(|data| data.insert_temp(shown_id(), ShownRect { session, rect: [r.min.x, r.min.y, r.max.x, r.max.y] }));
    } else {
        ctx.data_mut(|data| data.remove::<ShownRect>(shown_id()));
    }
    true
}

#[cfg(test)]
#[path = "task_bar_shift_tab_hide_tests.rs"]
mod task_bar_shift_tab_hide_tests;
