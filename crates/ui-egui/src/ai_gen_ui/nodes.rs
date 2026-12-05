//! The Edit tab with a model whose edits run on a node pack the engine doesn't have yet
//! (Ideogram 4.6's, [`photocraft_aigen::Family::nodes`]): why, and Install, which runs
//! `ai.modelNodesInstall`. Shown only for the engine File › Set Up Local AI installed; a ComfyUI
//! of the user's own is theirs to add nodes to, and the edit says so when it is refused.

use egui::{Rect, RichText, vec2};
use photocraft_aigen::Model;
use serde_json::json;

use super::tr;
use crate::PhotocraftApp;
use crate::ai_widgets as widgets;
use crate::theme::Tokens;

/// How often the disk is looked at for the pack, in seconds.
const LOOK_EVERY: f64 = 2.0;

#[derive(Clone, Debug, Default)]
struct NodesUi {
    /// The model looked for, and when.
    model: String,
    looked: Option<f64>,
    /// `None`: a ComfyUI of the user's own, or no model with a pack.
    installed: Option<bool>,
    /// The download that runs, and what it says.
    job: Option<u64>,
    progress: Option<(String, f32)>,
    /// The last download's failure.
    error: Option<String>,
}

fn state_id() -> egui::Id {
    egui::Id::unique("ai-gen-model-nodes")
}

/// The card, in the middle of the `room` under the model's row, when `model`'s edits need nodes
/// the engine lacks (or they are downloading). Returns whether it was shown: the tab has nothing
/// else to show then.
pub(super) fn card(app: &mut PhotocraftApp, ui: &mut egui::Ui, model: &Model, room: Option<f32>) -> bool {
    let Some(pack) = model.family.nodes().filter(|_| model.provider.is_local()) else { return false };
    let now = ui.ctx().input(|i| i.time);
    let mut st: NodesUi = ui.ctx().data(|d| d.get_temp(state_id())).unwrap_or_default();
    follow(app, &mut st);
    if st.model != model.id || st.looked.is_none_or(|t| now - t >= LOOK_EVERY || now < t) {
        st.installed = photocraft_engine::ai_nodes::pack_installed(&app.session, pack);
        (st.model, st.looked) = (model.id.clone(), Some(now));
    }
    let shown = st.job.is_some() || st.installed == Some(false);
    if shown {
        draw(app, ui, model, pack, &mut st, room);
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
    }
    ui.ctx().data_mut(|d| d.insert_temp(state_id(), st));
    shown
}

/// Follow the download that runs.
fn follow(app: &PhotocraftApp, st: &mut NodesUi) {
    let Some(id) = st.job else { return };
    match app.session.jobs_with_recent().into_iter().rev().find(|j| j.id.0 == id) {
        Some(j) if j.state == "running" => st.progress = Some((j.message, j.progress)),
        Some(j) => {
            (st.job, st.progress, st.looked) = (None, None, None);
            if j.state == "failed" {
                st.error = j.error;
            }
        }
        None => (st.job, st.progress, st.looked) = (None, None, None),
    }
}

fn draw(app: &mut PhotocraftApp, ui: &mut egui::Ui, model: &Model, pack: &photocraft_aigen::nodes::NodePack, st: &mut NodesUi, room: Option<f32>) {
    let t = Tokens::get(ui.ctx());
    let name = if model.name.trim().is_empty() { model.family.label() } else { model.name.as_str() };
    let title = format!("{name} {}", tr("needs nodes to edit."));
    let hint = format!(
        "{} {} ({}) {}",
        tr("ComfyUI has no nodes of its own for its edits yet. LayerShop adds the community"),
        pack.name,
        pack.licence,
        tr("nodes to its engine and restarts it. Creating from a prompt works without them.")
    );
    let button = match &st.progress {
        Some(_) => tr("Stop").to_string(),
        None => format!("{} ({})\u{2026}", tr("Install Nodes"), photocraft_aisetup::human_bytes(pack.size())),
    };
    // As tall as it was last frame, so the space above it is known before it is drawn.
    let height_id = ui.scope_id().with("ai-nodes-card-height");
    let height = ui.ctx().data(|d| d.get_temp::<f32>(height_id)).unwrap_or(0.0);
    ui.add_space(room.map_or(16.0, |room| ((room - height) * 0.45).max(16.0)));
    let full = ui.available_rect_before_wrap();
    let width = (full.width() - 40.0).clamp(120.0, 340.0);
    let column = Rect::from_min_size(egui::pos2(full.center().x - width / 2.0, full.top()), vec2(width, f32::INFINITY));
    let mut clicked = false;
    let block = ui.scope_builder(egui::UiBuilder::new().max_rect(column).layout(egui::Layout::top_down(egui::Align::Center)), |ui| {
        ui.label(RichText::new(&title).font(crate::theme::medium(14.0)).color(t.text));
        ui.add_space(6.0);
        ui.add(egui::Label::new(RichText::new(&hint).color(t.text_dim).size(12.0)).wrap());
        if let Some((words, fraction)) = &st.progress {
            ui.add_space(10.0);
            ui.label(RichText::new(words).color(t.text_dim).size(12.0));
            let (rect, _) = ui.allocate_exact_size(vec2(width, 4.0), egui::Sense::hover());
            widgets::progress_bar(ui, rect, Some(*fraction), &t);
        }
        if let Some(error) = &st.error {
            ui.add_space(10.0);
            ui.add(egui::Label::new(RichText::new(error).color(t.danger).size(12.0)).wrap());
        }
        ui.add_space(18.0);
        let w = widgets::button_width(ui, &[button.as_str()]).max(150.0).min(width);
        clicked = if st.progress.is_some() { widgets::secondary_button(ui, &button, w) } else { widgets::primary_button(ui, &button, w) }.clicked();
    });
    let drawn = block.response.rect.height();
    if (drawn - height).abs() > 0.5 {
        ui.ctx().data_mut(|d| d.insert_temp(height_id, drawn));
        ui.ctx().request_repaint();
    }
    if !clicked {
        return;
    }
    if let Some(id) = st.job {
        app.session.cancel_job(photocraft_engine::jobs::JobId(id));
        return;
    }
    install(app, model, st);
}

/// Download the model's nodes, in the background where there are jobs.
fn install(app: &mut PhotocraftApp, model: &Model, st: &mut NodesUi) {
    let params = json!({"model": model.id});
    let started = if app.background_jobs {
        app.session.start("ai.modelNodesInstall", params).map_err(|e| e.to_string())
    } else {
        app.session.execute("ai.modelNodesInstall", params).map(photocraft_engine::jobs::Started::Done).map_err(|e| e.to_string())
    };
    st.error = None;
    match started {
        Ok(photocraft_engine::jobs::Started::Job(job)) => {
            (st.job, st.progress) = (Some(job.0), Some((tr("Downloading").to_string(), 0.0)));
        }
        Ok(photocraft_engine::jobs::Started::Done(_)) => st.looked = None,
        Err(e) => st.error = Some(e),
    }
}
