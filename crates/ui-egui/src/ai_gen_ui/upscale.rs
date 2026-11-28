//! AI Gen › Edit › **Upscale**, Image › AI Upscale, and its page in Preferences › Generative AI.
//!
//! The tab says what to upscale (the active layer or the whole image), what grows for a layer
//! (the whole image, or the layer alone), by how much and with which model, and runs the engine's
//! `ai.upscale`. Image › AI Upscale opens it on the whole image. The page lists the models with
//! their licences and installs them, as Remove BG's does.

use egui::{Color32, RichText, Stroke, vec2};
use photocraft_aigen::upscale::{self, UpscaleModel};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::{ACTION, EditTask, Mode, OPEN_URL, PAGE as PAGE_FIELD, edit_label, tr};
use crate::PhotocraftApp;
use crate::ai_widgets as widgets;
use crate::theme::Tokens;

/// The engine's command.
pub(super) const CMD: &str = photocraft_engine::ai_upscale_cmds::CMD;
/// Image › AI Upscale…: the tab, on the whole image.
pub const MENU: &str = "window.panel.aiGen.upscale";
/// The page's key among the section's pages.
pub(super) const PAGE: &str = "upscale";
/// A model's download running (`{id, model, text, progress}`), and what the last one said.
const INSTALL_JOB: &str = "__aiUpscaleInstallJob";
const INSTALL_STATUS: &str = "__aiUpscaleInstallStatus";
/// The page's actions: download a model (`upscaleInstall:<id>`), stop that download.
const INSTALL: &str = "upscaleInstall:";
const STOP_INSTALL: &str = "upscaleStopInstall";
/// How often the panel looks at the disk for the models, in seconds.
const LOOK_EVERY: f64 = 2.0;

/// What is upscaled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Target {
    /// The active layer.
    #[default]
    Layer,
    /// Every pixel layer, the canvas growing.
    Image,
}

impl Target {
    const ALL: [Target; 2] = [Target::Layer, Target::Image];

    fn key(self) -> &'static str {
        match self {
            Target::Layer => "layer",
            Target::Image => "image",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Target::Layer => "This layer",
            Target::Image => "Whole image",
        }
    }
}

/// What grows when one layer is upscaled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Grow {
    /// The canvas and every layer, as Image Size makes them.
    #[default]
    Image,
    /// The layer alone, on the same canvas.
    Layer,
}

impl Grow {
    const ALL: [Grow; 2] = [Grow::Image, Grow::Layer];

    fn key(self) -> &'static str {
        match self {
            Grow::Image => "image",
            Grow::Layer => "layer",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Grow::Image => "Grow the image",
            Grow::Layer => "Layer only",
        }
    }
}

/// The tab's state (in `AiGenUi`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UpscaleUi {
    pub target: Target,
    pub grow: Grow,
    pub scale: u32,
    /// The model's id.
    pub model: String,
    /// Which models are installed, and when the disk was last looked at (UI time).
    #[serde(skip)]
    installed: Vec<(&'static str, bool)>,
    /// What each still has to download, in bytes.
    #[serde(skip)]
    to_fetch: Vec<(&'static str, u64)>,
    #[serde(skip)]
    looked: Option<f64>,
    /// The offscreen snapshot says what is installed: the disk is not looked at.
    #[serde(skip)]
    staged: bool,
}

impl Default for UpscaleUi {
    fn default() -> Self {
        Self {
            target: Target::default(),
            grow: Grow::default(),
            scale: 2,
            model: upscale::DEFAULT.to_string(),
            installed: Vec::new(),
            to_fetch: Vec::new(),
            looked: None,
            staged: false,
        }
    }
}

impl UpscaleUi {
    /// The model chosen; the default for one no longer offered.
    fn chosen(&self) -> &'static UpscaleModel {
        upscale::find(&self.model).unwrap_or(&upscale::MODELS[0])
    }
}

/// Is the Upscale tab in front?
pub fn tab_open(app: &PhotocraftApp) -> bool {
    let ui = &app.ui.ai_gen;
    ui.mode == Mode::Edit && ui.task == EditTask::Upscale
}

/// Image › AI Upscale…: the panel shown on this tab, upscaling the whole image.
pub fn open_for_image(app: &mut PhotocraftApp) -> Result<Value, String> {
    let st = &mut app.ui.ai_gen;
    (st.mode, st.task, st.upscale.target) = (Mode::Edit, EditTask::Upscale, Target::Image);
    crate::panel_docking::show_panel(app, super::ID, Some(true))?;
    Ok(json!({"target": "image"}))
}

/// `ai.upscale`'s params for the tab as it stands.
fn params(st: &UpscaleUi) -> Value {
    let mut p = json!({"target": st.target.key(), "scale": st.scale, "model": st.chosen().id});
    if st.target == Target::Layer {
        p["result"] = json!(st.grow.key());
    }
    p
}

/// Look at the disk for the models, now and then.
fn look(app: &mut PhotocraftApp, now: f64) {
    if app.ui.ai_gen.upscale.staged {
        return;
    }
    if app.ui.ai_gen.upscale.looked.is_none_or(|t| now - t >= LOOK_EVERY || now < t) {
        let found = photocraft_engine::ai_upscale_cmds::installed(&app.session);
        let to_fetch = photocraft_engine::ai_upscale_cmds::to_download(&app.session);
        let st = &mut app.ui.ai_gen.upscale;
        st.installed = found;
        st.to_fetch = to_fetch;
        st.looked = Some(now);
    }
}

fn has(st: &UpscaleUi, model: &UpscaleModel) -> bool {
    st.installed.iter().any(|(id, on)| *id == model.id && *on)
}

/// What `model` still has to download.
fn fetch_size(st: &UpscaleUi, model: &UpscaleModel) -> u64 {
    st.to_fetch.iter().find(|(id, _)| *id == model.id).map_or(model.size, |(_, n)| *n)
}

/// The size the result has: the document's for the image, the layer's alone for a layer, now
/// and after. `None` without a document or a layer.
fn sizes(app: &PhotocraftApp, st: &UpscaleUi) -> Option<((u32, u32), (u32, u32))> {
    let d = app.session.active()?;
    let now = if st.target == Target::Layer && st.grow == Grow::Layer {
        let b = d.active_layer.and_then(|id| d.doc.layer(id)).and_then(|l| l.surface()).map(|s| s.content_bounds())?;
        (b.width(), b.height())
    } else {
        (d.doc.size.width, d.doc.size.height)
    };
    Some((now, (now.0.saturating_mul(st.scale), now.1.saturating_mul(st.scale))))
}

/// Why Upscale can't run now, or `None`.
fn blocked(app: &PhotocraftApp) -> Option<String> {
    let d = app.session.active();
    if d.is_none() {
        return Some(tr("Open a document first.").to_string());
    }
    if let Err(why) = photocraft_engine::ai_upscale_cmds::can_upscale(&app.session) {
        return Some(why);
    }
    let st = &app.ui.ai_gen.upscale;
    let model = st.chosen();
    if !has(st, model) {
        return Some(format!("{}: {}", tr("Not installed yet"), model.name));
    }
    if st.target == Target::Layer {
        let layer = d.and_then(|d| d.active_layer.and_then(|id| d.doc.layer(id)));
        match layer.map(|l| &l.content) {
            None => return Some(tr("Select the layer to upscale.").to_string()),
            Some(photocraft_doc::LayerContent::Raster(_)) => {}
            Some(_) => return Some(tr("Choose a pixel layer, or upscale the whole image.").to_string()),
        }
    }
    if let Some(job) = d.and_then(|d| app.session.job_on(d.doc.id)) {
        return Some(format!("{} ({})", tr("The document is busy"), job.label));
    }
    None
}

/// Open Preferences on Generative AI › Upscale.
pub fn open_settings(app: &mut PhotocraftApp) {
    super::open_generative_ai(app, |f| {
        f.insert(PAGE_FIELD.into(), json!(PAGE));
    });
}

/// Start the upscale.
fn start(app: &mut PhotocraftApp) {
    let p = params(&app.ui.ai_gen.upscale);
    if let Err(e) = crate::jobs_ui::run(app, CMD, p) {
        crate::notices::error(app, format!("{}: {e}", tr("AI Upscale")));
    }
}

/// A labelled dropdown row of the tab.
fn choice<T: PartialEq + Clone>(ui: &mut egui::Ui, id: &str, label: &str, value: &mut T, options: &[(T, &str)], tip: &str) {
    ui.horizontal(|ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
        edit_label(ui, label);
        let left = (ui.available_width() - 2.0).max(80.0);
        widgets::dropdown(ui, id, label, value, options, left);
    })
    .response
    .on_hover_text(tip);
    ui.add_space(6.0);
}

/// Each model's line in the menu: its name, and whether it is there.
fn model_labels(st: &UpscaleUi) -> Vec<(String, String)> {
    upscale::MODELS
        .iter()
        .map(|m| {
            let label = if has(st, m) { m.name.to_string() } else { format!("{} \u{2014} {}", m.name, tr("not installed")) };
            (m.id.to_string(), label)
        })
        .collect()
}

/// The menu's headings: (the first model under it, heading).
fn headings() -> Vec<(usize, &'static str)> {
    let mut out = Vec::new();
    let mut last = None;
    for (i, m) in upscale::MODELS.iter().enumerate() {
        let heading = match (m.non_commercial, m.restores()) {
            (true, _) => "Non-commercial use only",
            (false, true) => "Restore detail",
            (false, false) => "Fast",
        };
        if last != Some(heading) {
            out.push((i, heading));
            last = Some(heading);
        }
    }
    out
}

/// The model row at the top, as on the other tasks: the menu, and the gear to its settings.
fn model_row(app: &mut PhotocraftApp, ui: &mut egui::Ui, busy: bool) {
    let labels = model_labels(&app.ui.ai_gen.upscale);
    let options: Vec<(String, &str)> = labels.iter().map(|(id, label)| (id.clone(), label.as_str())).collect();
    let heads: Vec<(usize, &str)> = headings().into_iter().map(|(i, h)| (i, tr(h))).collect();
    let mut chosen = app.ui.ai_gen.upscale.chosen().id.to_string();
    let mut settings = false;
    ui.add_enabled_ui(!busy, |ui| {
        ui.horizontal(|ui| {
            let width = (ui.available_width() - 24.0 - ui.spacing().item_spacing.x).max(80.0);
            widgets::dropdown_sectioned_search(ui, "ai-upscale-model", tr("Model"), &mut chosen, &options, &heads, width);
            settings = crate::ai_widgets::icon_button(ui, "settings", 24.0, false, tr("Upscale models…")).clicked();
        });
    });
    app.ui.ai_gen.upscale.model = chosen;
    if settings {
        open_settings(app);
    }
}

/// What is missing, in the middle of the `room` it has, as the panel's other empty states: why,
/// and the button to the page that installs it.
fn install_prompt(app: &mut PhotocraftApp, ui: &mut egui::Ui, title: &str, hint: &str, wanted: &UpscaleModel, room: Option<f32>) {
    let t = Tokens::get(ui.ctx());
    let label = format!("{} ({})\u{2026}", tr("Install"), photocraft_aisetup::human_bytes(fetch_size(&app.ui.ai_gen.upscale, wanted)));
    let height_id = ui.scope_id().with("ai-upscale-install-height");
    let height = ui.ctx().data(|d| d.get_temp::<f32>(height_id)).unwrap_or(0.0);
    ui.add_space(room.map_or(16.0, |room| ((room - height) * 0.45).max(16.0)));
    let full = ui.available_rect_before_wrap();
    let width = (full.width() - 40.0).clamp(120.0, 340.0);
    let column = egui::Rect::from_min_size(egui::pos2(full.center().x - width / 2.0, full.top()), vec2(width, f32::INFINITY));
    let mut open = false;
    let block = ui.scope_builder(egui::UiBuilder::new().max_rect(column).layout(egui::Layout::top_down(egui::Align::Center)), |ui| {
        ui.label(RichText::new(title).font(crate::theme::medium(14.0)).color(t.text));
        ui.add_space(6.0);
        ui.add(egui::Label::new(RichText::new(hint).color(t.text_dim).size(12.0)).wrap());
        ui.add_space(18.0);
        let button = widgets::button_width(ui, &[label.as_str()]).max(150.0).min(width);
        open = widgets::primary_button(ui, &label, button).on_hover_text(tr("Opens Preferences › Generative AI › Upscale, with each model's licence")).clicked();
    });
    let drawn = block.response.rect.height();
    if (drawn - height).abs() > 0.5 {
        ui.ctx().data_mut(|d| d.insert_temp(height_id, drawn));
        ui.ctx().request_repaint();
    }
    if open {
        open_settings(app);
    }
}

/// The tab's body, under the task row. `job`: the upscale running. `room`: the height it has to
/// fill, when it fills one.
pub(super) fn body(app: &mut PhotocraftApp, ui: &mut egui::Ui, job: Option<&photocraft_engine::jobs::JobInfo>, room: Option<f32>) {
    let t = Tokens::get(ui.ctx());
    let busy = job.is_some();
    let top = ui.cursor().top();
    look(app, ui.input(|i| i.time));
    if !busy && upscale::MODELS.iter().all(|m| !has(&app.ui.ai_gen.upscale, m)) {
        let wanted = app.ui.ai_gen.upscale.chosen();
        let hint = format!("{} {}. {}", tr("Install"), wanted.name, tr("It runs on this computer, and nothing is uploaded."));
        install_prompt(app, ui, tr("No upscale model yet."), &hint, wanted, room);
        return;
    }
    model_row(app, ui, busy);
    let model = app.ui.ai_gen.upscale.chosen();
    ui.add(egui::Label::new(RichText::new(tr(model.role)).color(if model.non_commercial { t.warning } else { t.text_faint }).size(11.5)).wrap());
    ui.add_space(8.0);
    let mut st = app.ui.ai_gen.upscale.clone();
    ui.add_enabled_ui(!busy, |ui| {
        let targets: Vec<(Target, &str)> = Target::ALL.iter().map(|k| (*k, tr(k.label()))).collect();
        choice(ui, "ai-upscale-target", tr("Upscale"), &mut st.target, &targets, tr("The active layer, or every pixel layer of the image. Type, shapes and smart objects grow with the image without losing detail"));
        if st.target == Target::Layer {
            let layer = app.session.active().and_then(|d| d.active_layer.and_then(|id| d.doc.layer(id))).map(|l| l.name.clone());
            ui.horizontal(|ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                edit_label(ui, tr("Layer"));
                let name = layer.unwrap_or_else(|| tr("No layer").to_string());
                ui.add(egui::Label::new(RichText::new(&name).color(t.text)).truncate()).on_hover_text(name);
            });
            ui.add_space(6.0);
            let grows: Vec<(Grow, &str)> = Grow::ALL.iter().map(|k| (*k, tr(k.label()))).collect();
            choice(ui, "ai-upscale-grow", tr("Result"), &mut st.grow, &grows, tr("Grow the image makes the canvas and every layer larger, as Image Size does, with this layer's detail from the model. Layer only makes this layer larger on the same canvas, around its centre"));
        }
        let scales: Vec<(u32, String)> = upscale::SCALES.iter().map(|k| (*k, format!("{k}\u{00d7}"))).collect();
        let options: Vec<(u32, &str)> = scales.iter().map(|(k, l)| (*k, l.as_str())).collect();
        ui.horizontal(|ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            edit_label(ui, tr("Scale"));
            let left = (ui.available_width() - 2.0).max(80.0);
            widgets::dropdown_literal(ui, "ai-upscale-scale", tr("Scale"), &mut st.scale, &options, left);
        });
        ui.add_space(6.0);
    });
    {
        let keep = &mut app.ui.ai_gen.upscale;
        (keep.target, keep.grow, keep.scale) = (st.target, st.grow, st.scale);
    }
    if let Some(((w, h), (nw, nh))) = sizes(app, &app.ui.ai_gen.upscale) {
        ui.label(RichText::new(format!("{w} \u{00d7} {h} px \u{2192} {nw} \u{00d7} {nh} px")).color(t.text_dim).size(11.5));
        ui.add_space(6.0);
    }

    let why = blocked(app);
    let (mut clicked, mut cancel) = (false, None);
    ui.horizontal(|ui| {
        if let Some(job) = job {
            ui.add(egui::ProgressBar::new(job.progress.clamp(0.0, 1.0)).desired_width((ui.available_width() - 84.0).max(40.0)).desired_height(6.0).fill(t.accent));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::secondary_button(ui, tr("Cancel"), 70.0).clicked() {
                    cancel = Some(job.id);
                }
            });
            return;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            clicked = ui.add_enabled_ui(why.is_none(), |ui| widgets::primary_button(ui, tr("Upscale"), 160.0)).inner.clicked();
        });
    });
    if let Some(id) = cancel {
        crate::jobs_ui::cancel(app, id);
    }
    ui.add_space(3.0);
    widgets::hairline(ui);
    ui.add_space(4.0);
    let missing = !has(&app.ui.ai_gen.upscale, model);
    let line = match (job, &why) {
        (Some(job), _) => if job.message.is_empty() { job.label.clone() } else { job.message.clone() },
        (None, Some(why)) => why.clone(),
        (None, None) => tr("Runs on this computer, a tile at a time. One undo takes it away.").to_string(),
    };
    if busy || !missing {
        ui.add(egui::Label::new(RichText::new(line).color(if why.is_some() && !busy { t.text_dim } else { t.text_faint }).size(11.5)).wrap());
    }
    if !busy && why.is_none() && clicked {
        start(app);
    }
    if !busy && missing {
        let title = format!("{} {}", model.name, tr("isn't installed yet."));
        let left = room.map(|r| r - (ui.cursor().top() - top));
        install_prompt(app, ui, &title, tr("It runs on this computer, and nothing is uploaded."), model, left);
    }
}

/// The offscreen snapshot's Upscale (`--ai-setup-demo upscale…`): the tab, with no model
/// (`-none`), on the whole image (`-image`), or the page (`-prefs`). False for anything else.
pub fn demo(app: &mut PhotocraftApp, what: &str) -> bool {
    (app.ui.ai_gen.mode, app.ui.ai_gen.task) = (Mode::Edit, EditTask::Upscale);
    let st = &mut app.ui.ai_gen.upscale;
    if what != "-prefs" {
        st.installed = upscale::MODELS.iter().map(|m| (m.id, what != "-none" && !m.non_commercial)).collect();
        st.staged = true;
    }
    match what {
        "" | "-prefs" | "-none" => {}
        "-image" => st.target = Target::Image,
        _ => return false,
    }
    if what == "-prefs" {
        open_settings(app);
    }
    true
}

// ---------- Preferences › Generative AI › Upscale ----------

/// A link-styled label; returns its click.
fn link(ui: &mut egui::Ui, text: &str) -> bool {
    let t = Tokens::get(ui.ctx());
    let r = ui.add(egui::Label::new(RichText::new(text).color(t.accent_text).size(11.5).underline()).sense(egui::Sense::click()));
    r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Is this file among those the dialog lists, under its folder or the folder's older name?
fn file_listed(files: &std::collections::BTreeMap<String, Vec<String>>, folder: &str, file: &str) -> bool {
    let older = photocraft_aisetup::manifest::LEGACY_FOLDERS.iter().filter(|(now, _)| *now == folder).map(|(_, old)| *old);
    std::iter::once(folder).chain(older).any(|name| files.get(name).is_some_and(|names| names.iter().any(|n| n == file)))
}

/// Is `model` there, with the files it runs with?
fn listed(f: &Map<String, Value>, model: &UpscaleModel) -> bool {
    let files = super::folders::files_of(f);
    file_listed(&files, model.folder, model.file) && model.shared.iter().all(|s| file_listed(&files, s.folder, s.file))
}

/// What installing `model` would download, by what the dialog lists.
fn listed_fetch(f: &Map<String, Value>, model: &UpscaleModel) -> u64 {
    let files = super::folders::files_of(f);
    let own = if file_listed(&files, model.folder, model.file) { 0 } else { model.size };
    own + model.shared.iter().filter(|s| !file_listed(&files, s.folder, s.file)).map(|s| s.size).sum::<u64>()
}

/// One model's card: its name, what it is for, its licence, its size, and Installed or Install.
fn model_card(ui: &mut egui::Ui, f: &mut Map<String, Value>, m: &UpscaleModel, width: f32, set_up: bool, action: &mut Option<String>) {
    let t = Tokens::get(ui.ctx());
    let installed = listed(f, m);
    let size = if installed { m.size } else { listed_fetch(f, m) };
    let job = f.get(INSTALL_JOB).cloned();
    let downloading = job.as_ref().and_then(|j| j.get("model")).and_then(Value::as_str).map(str::to_string);
    let mut open = None;
    egui::Frame::new().fill(t.card).stroke(Stroke::new(1.0, t.card_border)).corner_radius(t.radius).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
        ui.set_width(width - 22.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.vertical(|ui| {
                ui.set_max_width((width - 240.0).max(160.0));
                ui.label(RichText::new(m.name).font(crate::theme::medium(13.0)).color(t.text));
                ui.add(egui::Label::new(RichText::new(tr(m.role)).color(t.text_dim).size(11.5)).wrap());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if link(ui, m.licence) {
                        open = Some(m.licence_url);
                    }
                    if link(ui, tr("Model page")) {
                        open = Some(m.page);
                    }
                });
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if installed {
                    ui.label(RichText::new(tr("Installed")).color(t.success).size(12.0));
                    let (tick, _) = ui.allocate_exact_size(vec2(16.0, 16.0), egui::Sense::hover());
                    crate::ai_widgets::paint_icon(ui, tick, "check", 14.0, t.success);
                } else if downloading.as_deref() == Some(m.id) {
                    if ui.add(egui::Button::new(tr("Stop")).small()).on_hover_text(tr("Stop the download: what arrived is kept, and Install goes on from there")).clicked() {
                        *action = Some(STOP_INSTALL.to_string());
                    }
                    ui.add_sized(vec2(18.0, 18.0), egui::Spinner::new().size(14.0));
                } else {
                    let tip = if set_up {
                        format!("{} {} ({})", tr("Download"), m.name, photocraft_aisetup::human_bytes(size))
                    } else {
                        tr("Set up Local AI first: it installs the engine that runs the model").to_string()
                    };
                    let free = set_up && downloading.is_none();
                    if ui.add_enabled_ui(free, |ui| widgets::secondary_button(ui, tr("Install"), 90.0)).inner.on_hover_text(tip).clicked() {
                        *action = Some(format!("{INSTALL}{}", m.id));
                    }
                }
                ui.label(RichText::new(photocraft_aisetup::human_bytes(size)).color(t.text_faint).size(11.5));
            });
        });
        let line = match (&job, f.get(INSTALL_STATUS)) {
            (Some(j), _) if downloading.as_deref() == Some(m.id) => {
                Some((j.get("text").and_then(Value::as_str).unwrap_or("").to_string(), false, j.get("progress").and_then(Value::as_f64)))
            }
            (_, Some(st)) if st.get("model").and_then(Value::as_str) == Some(m.id) => {
                Some((st.get("text").and_then(Value::as_str).unwrap_or("").to_string(), st.get("error").and_then(Value::as_bool).unwrap_or(false), None))
            }
            _ => None,
        };
        if let Some((text, error, progress)) = line.filter(|(text, _, _)| !text.is_empty()) {
            if let Some(p) = progress {
                ui.add(egui::ProgressBar::new(p.clamp(0.0, 1.0) as f32).desired_height(4.0).desired_width(ui.available_width()));
            }
            ui.add(egui::Label::new(RichText::new(text).color(if error { t.danger } else { t.text_faint }).size(11.0)).wrap().selectable(true));
        }
    });
    if let Some(url) = open {
        f.insert(OPEN_URL.into(), json!(url));
    }
    ui.add_space(6.0);
}

/// A section of the page: its title, what it says, and which models it lists.
type PageGroup = (&'static str, &'static str, fn(&UpscaleModel) -> bool);

/// The page: the models that restore detail, the fast ones, and the non-commercial ones.
pub(super) fn page(ui: &mut egui::Ui, f: &mut Map<String, Value>) {
    let t = Tokens::get(ui.ctx());
    let width = ui.available_width();
    let wrapped = |ui: &mut egui::Ui, text: &str, color: Color32, size: f32| super::enhance::wrapped(ui, text, color, size, width);
    wrapped(ui, tr("AI Gen › Edit › Upscale and Image › AI Upscale make pictures 2, 3 or 4 times larger on this computer, with detail a model adds instead of the blur of resampling. Nothing is uploaded."), t.text_dim, 13.0);
    ui.add_space(10.0);
    let set_up = f.get(super::SETUP).and_then(|st| st.get("route")).and_then(Value::as_str).is_some_and(|r| !r.is_empty());
    let mut action = None;
    let groups: [PageGroup; 3] = [
        ("Restore detail", "SeedVR2 restores as it enlarges: real detail, faces kept as they are. Slower than the fast models, and it needs a graphics card with 8 GB or more (12 GB for 7B).", |m| m.restores() && !m.non_commercial),
        ("Fast", "Upscaling networks: seconds rather than minutes, on any card. They sharpen edges and texture and never invent a face.", |m| !m.restores() && !m.non_commercial),
        (
            "Non-commercial use only",
            "Optional. Their licences allow only non-commercial use: read them before you install. SUPIR also downloads Stability AI's SDXL base model (CreativeML Open RAIL++-M), and paints new texture, which can change faces.",
            |m| m.non_commercial,
        ),
    ];
    for (title, hint, of) in groups {
        ui.label(RichText::new(tr(title)).font(crate::theme::medium(12.5)).color(t.text));
        wrapped(ui, tr(hint), t.text_faint, 11.5);
        ui.add_space(6.0);
        for m in upscale::MODELS.iter().filter(|m| of(m)) {
            model_card(ui, f, m, width, set_up, &mut action);
        }
        ui.add_space(6.0);
    }
    if !set_up {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("Local AI isn't set up yet: its setup installs the engine that runs these models.")).color(t.warning).size(11.5));
            if widgets::secondary_button(ui, tr("Set Up Local AI…"), 130.0).clicked() {
                action = Some("setup".to_string());
            }
        });
    }
    if let Some(a) = action {
        f.insert(ACTION.into(), json!(a));
    }
}

/// The page's Install and Stop. Returns whether `action` was one of them.
pub(super) fn page_action(app: &mut PhotocraftApp, f: &mut Map<String, Value>, action: &str) -> bool {
    if let Some(id) = action.strip_prefix(INSTALL) {
        install(app, f, id);
        return true;
    }
    if action == STOP_INSTALL {
        if let Some(id) = f.get(INSTALL_JOB).and_then(|j| j.get("id")).and_then(Value::as_u64) {
            app.session.cancel_job(photocraft_engine::jobs::JobId(id));
        }
        return true;
    }
    false
}

/// Download model `id`, in the background where there are jobs.
fn install(app: &mut PhotocraftApp, f: &mut Map<String, Value>, id: &str) {
    let Some(model) = upscale::find(id) else { return };
    let params = json!({"model": model.id});
    let started = if app.background_jobs {
        app.session.start("ai.upscaleInstall", params).map_err(|e| e.to_string())
    } else {
        app.session.execute("ai.upscaleInstall", params).map(photocraft_engine::jobs::Started::Done).map_err(|e| e.to_string())
    };
    match started {
        Ok(photocraft_engine::jobs::Started::Job(job)) => {
            f.insert(INSTALL_JOB.into(), json!({"id": job.0, "model": model.id, "text": format!("{} {}…", tr("Downloading"), model.name), "progress": 0.0}));
            f.remove(INSTALL_STATUS);
        }
        Ok(photocraft_engine::jobs::Started::Done(_)) => done(app, f, model),
        Err(e) => {
            f.insert(INSTALL_STATUS.into(), json!({"model": model.id, "text": e, "error": true}));
        }
    }
}

/// `model` arrived: the folders are read again so the page shows it, and the panel looks again.
fn done(app: &mut PhotocraftApp, f: &mut Map<String, Value>, model: &UpscaleModel) {
    super::folders::list(app, f);
    app.ui.ai_gen.upscale.looked = None;
    f.insert(INSTALL_STATUS.into(), json!({"model": model.id, "text": format!("{} {}", model.name, tr("is installed.")), "error": false}));
}

/// Follow the download that runs, from the dialog's frame.
pub(super) fn follow_install(app: &mut PhotocraftApp, f: &mut Map<String, Value>) {
    let Some(job) = f.get(INSTALL_JOB).cloned() else { return };
    let id = job.get("id").and_then(Value::as_u64).unwrap_or(0);
    let Some(model) = job.get("model").and_then(Value::as_str).and_then(upscale::find) else {
        f.remove(INSTALL_JOB);
        return;
    };
    match app.session.jobs_with_recent().into_iter().rev().find(|j| j.id.0 == id) {
        Some(j) if j.state == "running" => {
            f.insert(INSTALL_JOB.into(), json!({"id": id, "model": model.id, "text": j.message, "progress": j.progress}));
        }
        Some(j) => {
            f.remove(INSTALL_JOB);
            match j.state {
                "done" => done(app, f, model),
                "cancelled" => {
                    f.insert(INSTALL_STATUS.into(), json!({"model": model.id, "text": tr("Download stopped: Install goes on from where it stopped"), "error": false}));
                }
                _ => {
                    f.insert(INSTALL_STATUS.into(), json!({"model": model.id, "text": j.error.unwrap_or_default(), "error": true}));
                }
            }
        }
        None => {
            f.remove(INSTALL_JOB);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tab_asks_the_engine_for_what_it_shows() {
        let mut st = UpscaleUi::default();
        assert_eq!(params(&st), json!({"target": "layer", "scale": 2, "model": "seedvr2-3b", "result": "image"}));
        st.grow = Grow::Layer;
        st.scale = 4;
        st.model = "nomos-hat".into();
        assert_eq!(params(&st), json!({"target": "layer", "scale": 4, "model": "nomos-hat", "result": "layer"}));
        // The whole image always grows: it has no result to choose.
        st.target = Target::Image;
        assert_eq!(params(&st), json!({"target": "image", "scale": 4, "model": "nomos-hat"}));
    }

    #[test]
    fn a_model_no_longer_offered_falls_back_to_the_default() {
        let st = UpscaleUi { model: "gone".into(), ..Default::default() };
        assert_eq!(st.chosen().id, upscale::DEFAULT);
        assert!(!UpscaleUi::default().chosen().non_commercial);
    }

    #[test]
    fn the_menu_heads_each_kind_of_model_once() {
        let heads = headings();
        assert_eq!(heads.iter().map(|(_, h)| *h).collect::<Vec<_>>(), ["Restore detail", "Fast", "Non-commercial use only"]);
        assert!(heads.windows(2).all(|w| w[0].0 < w[1].0));
    }

    #[test]
    fn the_state_saves_without_what_belongs_to_this_session() {
        let st = UpscaleUi { target: Target::Image, installed: vec![("supir", true)], ..Default::default() };
        let v = serde_json::to_value(&st).unwrap();
        assert_eq!((v["target"].as_str(), v["scale"].as_u64()), (Some("image"), Some(2)));
        assert!(v.get("installed").is_none());
        let back: UpscaleUi = serde_json::from_value(json!({"grow": "layer"})).unwrap();
        assert_eq!((back.target, back.grow, back.scale, back.model.as_str()), (Target::Layer, Grow::Layer, 2, upscale::DEFAULT));
    }
}
