//! Ideogram 4.6's Expand Prompt in Preferences › Generative AI › Manage Models: the row of its
//! Files that names Ideogram's prompt-expanding LoRA, and Install, which downloads that LoRA
//! (`ai.expandPromptInstall`) and names it in every Ideogram 4.6 model that names none. The AI Gen
//! panel's Expand Prompt box then turns it on or off for each generation.

use egui::RichText;
use photocraft_aigen::model::{IDEOGRAM_46_EXPAND_LORA, IDEOGRAM_46_EXPAND_LORA_SIZE, writes_prompts};
use photocraft_aigen::Family;
use serde_json::{Map, Value, json};

use super::{ACTION, field_width, file_row, label, tr};
use crate::PhotocraftApp;
use crate::ai_widgets as widgets;
use crate::theme::Tokens;

const CMD: &str = "ai.expandPromptInstall";
/// The dialog's action for Install, its running download (`{id, text, progress}`) and how the
/// last one ended (`{text, error}`).
const INSTALL: &str = "expandPromptInstall";
const JOB: &str = "__aiExpandJob";
const STATUS: &str = "__aiExpandStatus";

/// What the row shows of a download: the one that runs, or how the last ended.
#[derive(Default)]
pub(super) struct State {
    running: Option<(String, f32)>,
    ended: Option<(String, bool)>,
}

impl State {
    pub(super) fn of(f: &Map<String, Value>) -> Self {
        let text = |v: &Value| v.get("text").and_then(Value::as_str).unwrap_or("").to_string();
        Self {
            running: f.get(JOB).map(|j| (text(j), j.get("progress").and_then(Value::as_f64).unwrap_or(0.0) as f32)),
            ended: f.get(STATUS).map(|s| (text(s), s.get("error").and_then(Value::as_bool).unwrap_or(false))),
        }
    }
}

/// The Expand Prompt LoRA row of an Ideogram 4.6 model's Files (`m` its draft, `loras` the files
/// of `models/loras` the server or the folders have): the LoRA to use, offered among the
/// prompt-expanding ones only; Install while it isn't there. Returns whether Install was pressed.
pub(super) fn row(ui: &mut egui::Ui, m: &mut Map<String, Value>, loras: Option<&Vec<Value>>, state: &State) -> bool {
    let t = Tokens::get(ui.ctx());
    // Only prompt-expanding LoRAs: an image LoRA here would write nothing.
    let writers: Vec<Value> = loras.map(|files| files.iter().filter(|f| f.as_str().is_some_and(writes_prompts)).cloned().collect()).unwrap_or_default();
    let mut install = false;
    if writers.is_empty() {
        label(ui, "Expand Prompt LoRA");
        ui.vertical(|ui| {
            ui.set_max_width(field_width(ui) + 8.0);
            match &state.running {
                Some((text, progress)) => {
                    let width = field_width(ui);
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 6.0), egui::Sense::hover());
                    widgets::progress_bar(ui, rect, Some(*progress), &t);
                    ui.label(RichText::new(text).color(t.text_dim).size(11.0));
                }
                None => {
                    let size = photocraft_aisetup::human_bytes(IDEOGRAM_46_EXPAND_LORA_SIZE);
                    install = widgets::secondary_button(ui, &format!("{} ({size})", tr("Install")), 120.0)
                        .on_hover_text(tr(
                            "Download Ideogram's Magic Prompt LoRA into the engine's models folder. Ideogram's repository is gated: sign in to Hugging Face in the Local AI setup, and accept the licence on huggingface.co/ideogram-ai/Ideogram-4.6-dev-Comfy with that account first",
                        ))
                        .clicked();
                }
            }
        });
        ui.end_row();
    } else {
        file_row(ui, m, "enhancer", "Expand Prompt LoRA", Some(&writers), true);
    }
    if let Some((text, error)) = &state.ended {
        ui.label("");
        // Wrapped to the field's width: an error names where to sign in, and a grid cell
        // would otherwise run it past the dialog's edge.
        ui.vertical(|ui| {
            ui.set_max_width(field_width(ui) + 8.0);
            ui.add(egui::Label::new(RichText::new(text).color(if *error { t.warning } else { t.text_dim }).size(11.0)).wrap());
        });
        ui.end_row();
    }
    ui.label("");
    ui.vertical(|ui| {
        ui.set_max_width(field_width(ui) + 8.0);
        ui.label(
            RichText::new(tr(
                "Ideogram's Magic Prompt LoRA rewrites the prompt as the detailed caption the model was trained on, for creating and editing; it adds a few seconds. The AI Gen panel's Expand Prompt box turns it on or off for each generation. None: prompts always go in as typed.",
            ))
            .color(t.text_faint)
            .size(11.0),
        );
    });
    ui.end_row();
    install
}

/// The row's Install. Returns whether `action` was it.
pub(super) fn page_action(app: &mut PhotocraftApp, f: &mut Map<String, Value>, action: &str) -> bool {
    if action != INSTALL {
        return false;
    }
    let started = if app.background_jobs {
        app.session.start(CMD, json!({})).map_err(|e| e.to_string())
    } else {
        app.session.execute(CMD, json!({})).map(photocraft_engine::jobs::Started::Done).map_err(|e| e.to_string())
    };
    match started {
        Ok(photocraft_engine::jobs::Started::Job(job)) => {
            f.insert(JOB.into(), json!({"id": job.0, "text": tr("Downloading…"), "progress": 0.0}));
            f.remove(STATUS);
        }
        Ok(photocraft_engine::jobs::Started::Done(_)) => done(app, f),
        Err(e) => {
            f.insert(STATUS.into(), json!({"text": e, "error": true}));
        }
    }
    true
}

/// Ask for Install (the models page, when [`row`] says it was pressed).
pub(super) fn request(f: &mut Map<String, Value>) {
    f.insert(ACTION.into(), json!(INSTALL));
}

/// The LoRA arrived: the folders are read again so the row offers it, and every Ideogram 4.6
/// model of the draft that names none uses it.
fn done(app: &mut PhotocraftApp, f: &mut Map<String, Value>) {
    super::folders::list(app, f);
    if let Some(models) = f.get_mut("values").and_then(|v| v.pointer_mut("/integrations/ai/models")).and_then(Value::as_array_mut) {
        for m in models.iter_mut().filter_map(Value::as_object_mut) {
            let ideogram = m.get("family").and_then(Value::as_str) == Some(Family::Ideogram46.key());
            if ideogram && m.get("enhancer").and_then(Value::as_str).is_none_or(|e| e.trim().is_empty()) {
                m.insert("enhancer".into(), json!(IDEOGRAM_46_EXPAND_LORA));
            }
        }
    }
    f.insert(STATUS.into(), json!({"text": tr("Installed. Press OK to keep it: the AI Gen panel's Expand Prompt box turns it on or off."), "error": false}));
}

/// Follow the download that runs, from the dialog's frame.
pub(super) fn follow(app: &mut PhotocraftApp, f: &mut Map<String, Value>) {
    let Some(id) = f.get(JOB).and_then(|j| j.get("id")).and_then(Value::as_u64) else { return };
    match app.session.jobs_with_recent().into_iter().rev().find(|j| j.id.0 == id) {
        Some(j) if j.state == "running" => {
            f.insert(JOB.into(), json!({"id": id, "text": j.message, "progress": j.progress}));
        }
        Some(j) => {
            f.remove(JOB);
            match j.state {
                "done" => done(app, f),
                "cancelled" => {
                    f.insert(STATUS.into(), json!({"text": tr("Download stopped: Install goes on from where it stopped"), "error": false}));
                }
                _ => {
                    f.insert(STATUS.into(), json!({"text": j.error.unwrap_or_default(), "error": true}));
                }
            }
        }
        None => {
            f.remove(JOB);
        }
    }
}
