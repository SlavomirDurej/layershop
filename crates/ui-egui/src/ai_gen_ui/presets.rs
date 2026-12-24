//! Presets of a model's settings: named sets ("Max Quality", "Max Speed", …) the user keeps of a
//! model's settings and switches between. They are made and managed under the model's settings
//! (Preferences › Generative AI › Manage Models: Save as Preset…, Load Preset) and picked in the
//! AI Gen panel with the Presets button beside Style. One model keeps them all, so the panel's
//! model list stays one entry per model.
//!
//! They live on the model ([`Model::presets`]); `ai.modelPreset` loads, saves and deletes them,
//! which the panel runs. The Preferences dialog works on its own unsaved copy of the models (its
//! Cancel undoes), so there the same [`Model`] methods change that copy.

use craft::ui::contract::Props as _;
use egui::{RichText, vec2};
use photocraft_aigen::Model;
use serde_json::{Map, Value, json};

use super::{STATUS, model_of, tr, widgets};
use crate::PhotocraftApp;
use crate::theme::Tokens;

/// Save as Preset…'s question, while it waits: `{"index": the model's, "name": as typed, "focused": bool}`.
pub(super) const SAVE: &str = "__aiPresetSave";

/// What presets are and how one is made: the empty Presets menu says it under its first line.
const EXPLAIN: &str = "A preset is a named set of a model's settings (its steps, sampling, size, quality and files) that you switch to with one choice, such as \u{201c}Max Quality\u{201d} or \u{201c}Max Speed\u{201d}. To make one, open the model's settings, set them as you like and press Save as Preset\u{2026}. Save as many as you like; the panel's model list keeps one entry for the model.";

/// Narrower than this, the panel's Presets button shows its icon alone.
pub(super) const WORDS: f32 = 380.0;

/// The widest the Presets button grows for a long preset name (cut short beyond).
const MAX_BUTTON: f32 = 128.0;

// ----------------------------------------------------------------------------- the AI Gen panel

/// The Presets button's label: the name of the preset the model's settings match, else "Presets".
fn label(current: &Model) -> String {
    current.matching_preset().map_or_else(|| tr("Presets").to_string(), |p| p.name.clone())
}

/// The Presets button beside Style, and the menu it opens: the model's presets to switch to, or
/// (with none) what presets are and where to make one. Without `words` it shows its icon alone.
/// With no presets it looks unavailable but still opens, to say so.
pub(super) fn button(app: &mut PhotocraftApp, ui: &mut egui::Ui, current: &Model, words: bool) {
    let t = Tokens::get(ui.ctx());
    let none = current.presets.is_empty();
    let matching = current.matching_preset().map(|p| p.name.clone());
    let text = label(current);
    let size = vec2(button_width(ui, current, words), ui.spacing().interact_size.y.max(24.0));
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let on = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, on, tr("Presets")));
    let lit = on && !none;
    let fill = if on && resp.hovered() { t.hover } else { t.field };
    ui.painter().rect_filled(rect, t.radius_sm, if lit { fill } else { fill.gamma_multiply(0.6) });
    let border = if matching.is_some() { t.accent } else { t.field_border };
    ui.painter().rect_stroke(rect, t.radius_sm, egui::Stroke::new(1.0, border), egui::StrokeKind::Inside);
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.expand(1.0), t.radius_sm, egui::Stroke::new(1.0, t.accent), egui::StrokeKind::Outside);
    }
    let color = if lit { t.text } else { t.text_faint };
    let icon_color = if lit && matching.is_some() { t.accent } else { color };
    let icon = if words { egui::Rect::from_min_size(rect.left_center() + vec2(8.0, -8.0), vec2(16.0, 16.0)) } else { egui::Rect::from_center_size(rect.center(), vec2(16.0, 16.0)) };
    widgets::paint_icon(ui, icon, "adjustments", 14.0, icon_color);
    if words {
        let room = rect.right() - 8.0 - (icon.right() + 6.0);
        let mut job = egui::text::LayoutJob::simple_singleline(text, egui::FontId::proportional(12.0), color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(room.max(0.0));
        let galley = ui.painter().layout_job(job);
        ui.painter_at(rect.shrink(1.0)).galley(egui::pos2(icon.right() + 6.0, rect.center().y - galley.size().y / 2.0), galley, color);
    }
    let tip = match (&matching, none) {
        (_, true) => tr("Presets: this model has none saved yet. Click to see how to make one").to_string(),
        (Some(name), false) => format!("{}: {name}. {}", tr("Presets"), tr("Switch this model to another set of its settings")),
        (None, false) => tr("Presets: switch this model to a set of its settings you saved, such as Max Quality or Max Speed").to_string(),
    };
    let resp = resp.on_hover_text(tip);

    let mut load = None;
    let mut settings = false;
    egui::Popup::menu(&resp).show(|ui| {
        ui.set_max_width(300.0);
        if none {
            ui.label(RichText::new(tr("You have no presets saved for this model.")).font(crate::theme::semibold(12.5)));
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(tr(EXPLAIN)).color(t.text_dim).size(11.5)).wrap());
            ui.add_space(6.0);
            if ui.button(tr("Open Model Settings…")).clicked() {
                settings = true;
                ui.close();
            }
            return;
        }
        widgets::menu_scroll(ui, |ui| {
            for preset in &current.presets {
                let chosen = matching.as_deref() == Some(preset.name.as_str());
                if ui.add(egui::Button::selectable(chosen, &preset.name)).on_hover_text(tr("Put this preset's settings on the model")).clicked() {
                    load = Some(preset.name.clone());
                    ui.close();
                }
            }
        });
        ui.separator();
        if ui.button(tr("Manage Presets…")).on_hover_text(tr("Open the model's settings, where presets are saved, loaded and deleted")).clicked() {
            settings = true;
            ui.close();
        }
    });
    if let Some(name) = load {
        match app.run("ai.modelPreset", json!({"model": current.id, "load": name})) {
            Ok(_) => {
                app.ui.status_error = false;
                app.ui.status = format!("{}: {} {name}", current.name, tr("loaded preset"));
            }
            Err(e) => {
                crate::dialogs::alerts::alert(app, e);
            }
        }
    }
    if settings {
        super::open_settings(app, &current.id);
    }
}

/// The width [`button`] takes: its icon, and with `words` its label.
fn button_width(ui: &egui::Ui, current: &Model, words: bool) -> f32 {
    if !words {
        return 26.0;
    }
    let w = ui.painter().layout_no_wrap(label(current), egui::FontId::proportional(12.0), egui::Color32::WHITE).size().x;
    (8.0 + 16.0 + 6.0 + w + 8.0).min(MAX_BUTTON)
}

// ----------------------------------------------------------------------------- the model's settings

/// Under the model's settings (`m`, the model at `index` of the dialog's copy): Reset to
/// Defaults… on the left, Load Preset and Save as Preset… on the right. Returns whether Reset was
/// pressed. Loading and deleting change `m` at once (the dialog's Cancel undoes them); Save as
/// Preset… asks for a name ([`save_question`]).
pub(super) fn settings_row(ui: &mut egui::Ui, m: &mut Map<String, Value>, index: usize, f: &mut Map<String, Value>) -> bool {
    let mut reset = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        reset = widgets::secondary_icon_button(ui, "reset", tr("Reset to Defaults…"), 0.0, false)
            .on_hover_text(tr("Put every setting of this model back as PhotoCraft sets it up, and remove its LoRAs. Its presets stay. It asks first"))
            .clicked();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let save = widgets::secondary_icon_button(ui, "save_to_preset", tr("Save as Preset…"), 0.0, false).on_hover_text(tr(
                "Keep this model's settings as they are now under a name, such as Max Quality or Max Speed: load it again here, or pick it in the AI Gen panel with Presets, beside Style",
            ));
            if save.clicked()
                && let Some(model) = model_of(&Value::Object(m.clone()))
            {
                f.insert(SAVE.into(), json!({"index": index, "name": suggested_name(&model), "focused": false}));
            }
            load_menu(ui, m, f);
        });
    });
    reset
}

/// The name Save as Preset… offers: the preset the settings match (to save it again), else
/// "Preset N", the first N not taken.
fn suggested_name(model: &Model) -> String {
    if let Some(p) = model.matching_preset() {
        return p.name.clone();
    }
    (1..).map(|n| format!("{} {n}", tr("Preset"))).find(|name| model.preset(name).is_none()).unwrap_or_default()
}

/// Load Preset: a menu of the model's presets, each with a button that deletes it. With none it
/// looks unavailable and its menu says how to make one.
fn load_menu(ui: &mut egui::Ui, m: &mut Map<String, Value>, f: &mut Map<String, Value>) {
    let Some(mut model) = model_of(&Value::Object(m.clone())) else { return };
    let t = Tokens::get(ui.ctx());
    let none = model.presets.is_empty();
    let resp = widgets::secondary_icon_button(ui, "folder_open", tr("Load Preset"), 0.0, none);
    let resp = if none {
        resp.on_hover_text(tr("This model has no presets yet: Save as Preset… keeps its settings as one"))
    } else {
        resp.on_hover_text(tr("Put the settings of one of this model's presets on it, or delete a preset"))
    };
    let matching = model.matching_preset().map(|p| p.name.clone());
    let (mut load, mut delete) = (None, None);
    egui::Popup::menu(&resp).show(|ui| {
        ui.set_max_width(300.0);
        if none {
            ui.label(RichText::new(tr("You have no presets saved for this model.")).font(crate::theme::semibold(12.5)));
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(tr(EXPLAIN)).color(t.text_dim).size(11.5)).wrap());
            return;
        }
        widgets::menu_scroll(ui, |ui| {
            for preset in &model.presets {
                ui.horizontal(|ui| {
                    let chosen = matching.as_deref() == Some(preset.name.as_str());
                    if ui.add(egui::Button::selectable(chosen, &preset.name).min_size(vec2(200.0, 0.0))).clicked() {
                        load = Some(preset.name.clone());
                        ui.close();
                    }
                    if widgets::icon_button(ui, "trash", 20.0, false, tr("Delete this preset")).clicked() {
                        delete = Some(preset.name.clone());
                    }
                });
            }
        });
    });
    let status = if let Some(name) = load {
        let Some(preset) = model.preset(&name).cloned() else { return };
        model = model.with_preset(&preset);
        format!("{}: {} {name}", model.name, tr("loaded preset"))
    } else if let Some(name) = delete {
        model.delete_preset(&name);
        format!("{}: {} {name}", model.name, tr("deleted preset"))
    } else {
        return;
    };
    if let Ok(Value::Object(map)) = serde_json::to_value(&model) {
        *m = map;
    }
    f.insert(STATUS.into(), json!({"error": false, "text": status}));
}

/// Save as Preset…'s question for the model [`SAVE`] names: the preset's name, then Save or
/// Cancel. A name a preset has already says that preset is replaced.
pub(super) fn save_question(ctx: &egui::Context, models: &mut [Value], f: &mut Map<String, Value>) {
    use widgets::{ButtonRole, DialogButton};
    let Some(pending) = f.get(SAVE).cloned() else { return };
    let index = pending.get("index").and_then(Value::as_u64).and_then(|i| usize::try_from(i).ok());
    let Some((index, mut model)) = index.and_then(|i| models.get(i).and_then(model_of).map(|m| (i, m))) else {
        f.remove(SAVE);
        return;
    };
    let mut name = pending.get("name").and_then(Value::as_str).unwrap_or("").to_string();
    let focused = pending.get("focused").and_then(Value::as_bool).unwrap_or(false);
    let mut answer = None;
    let mut submitted = false;
    let ok = !name.trim().is_empty() && name.trim().chars().count() <= photocraft_aigen::PRESET_NAME_MAX;
    let buttons = [DialogButton::new(ButtonRole::Default, tr("Save"), 100.0).enabled(ok), DialogButton::new(ButtonRole::Cancel, tr("Cancel"), 84.0)];
    let title = if model.name.trim().is_empty() { model.family.label().to_string() } else { model.name.clone() };
    let modal = egui::Modal::new(egui::Id::unique("ai-model-preset-save")).show(ctx, |ui| {
        let t = Tokens::get(ui.ctx());
        ui.set_max_width(440.0);
        ui.label(RichText::new(format!("{} \u{2014} {title}", tr("Save as Preset"))).font(crate::theme::semibold(15.0)));
        ui.add_space(4.0);
        widgets::hairline(ui);
        ui.add_space(8.0);
        ui.add(egui::Label::new(tr("Keeps this model's settings as they are now under a name. Load it again here, or pick it in the AI Gen panel with Presets, beside Style.")).wrap());
        ui.add_space(8.0);
        let mut field = widgets::plain("Preset name", &mut name).placeholder(tr("Max Quality, Max Speed, …")).submits();
        if !focused {
            field = field.request_focus(craft::ui::runtime::focus::FocusRequest::Take);
        }
        submitted = widgets::show_text(ui, "ai-preset-name", 0.0, field).submitted;
        ui.add_space(6.0);
        let note = if name.trim().chars().count() > photocraft_aigen::PRESET_NAME_MAX {
            Some((format!("{} {} {}", tr("A name of"), photocraft_aigen::PRESET_NAME_MAX, tr("characters at most")), t.warning))
        } else if model.preset(&name).is_some() {
            Some((tr("This model has a preset of that name: saving replaces it.").to_string(), t.warning))
        } else {
            None
        };
        if let Some((text, color)) = note {
            ui.add(egui::Label::new(RichText::new(text).color(color).size(11.5)).wrap());
        }
        ui.add_space(12.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            answer = widgets::dialog_buttons(ui, &buttons);
        });
    });
    if submitted && ok {
        answer = Some(ButtonRole::Default);
    }
    if modal.should_close() {
        answer = answer.or(Some(ButtonRole::Cancel));
    }
    match answer {
        Some(ButtonRole::Default) => {
            f.remove(SAVE);
            let text = match model.save_preset(&name) {
                Ok(()) => {
                    if let (Some(slot), Ok(saved)) = (models.get_mut(index), serde_json::to_value(&model)) {
                        *slot = saved;
                    }
                    json!({"error": false, "text": format!("{}: {} {}", model.name, tr("saved preset"), name.trim())})
                }
                Err(e) => json!({"error": true, "text": e}),
            };
            f.insert(STATUS.into(), text);
        }
        Some(_) => {
            f.remove(SAVE);
        }
        None => {
            f.insert(SAVE.into(), json!({"index": index, "name": name, "focused": true}));
        }
    }
}
