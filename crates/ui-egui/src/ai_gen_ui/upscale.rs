//! AI Gen › Edit › **Upscale**, Image › AI Upscale, and its page in Preferences › Generative AI.
//!
//! The tab says what to upscale (the active layer or the whole image), what grows for a layer
//! (the whole image, or the layer alone), by how much and with which model, and runs the engine's
//! `ai.upscale`. Image › AI Upscale opens it on the whole image. The page lists the models with
//! their licences and installs them, as Remove BG's does.
//!
//! **Free scale** (a layer alone) puts a scale-only box on the layer: drag it to any size, and
//! Enter runs `ai.upscale` onto it. The model runs at the smallest of its scales that reaches the
//! box, and resampling takes it the rest of the way, to another aspect ratio too.

use craft::behavior::kurbo::{Point, Rect};
use egui::{Color32, RichText, Stroke, vec2};
use photocraft_aigen::upscale::{self, UpscaleModel};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::{ACTION, EditTask, Mode, OPEN_URL, PAGE as PAGE_FIELD, edit_label, tr};
use crate::PhotocraftApp;
use crate::ai_widgets as widgets;
use crate::state::{AiScale, FreeTransform};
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
/// Which models the engine has all it runs with (`{id: bool}`), for the page: the folders it
/// lists don't show a node pack.
const READY: &str = "__aiUpscaleReady";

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
    Image,
    /// The layer alone, on the same canvas: the default.
    #[default]
    Layer,
    /// The layer alone, onto a box dragged on the canvas.
    Free,
}

impl Grow {
    const ALL: [Grow; 3] = [Grow::Image, Grow::Layer, Grow::Free];

    fn key(self) -> &'static str {
        match self {
            Grow::Image => "image",
            Grow::Layer => "layer",
            Grow::Free => "free",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Grow::Image => "Grow the image",
            Grow::Layer => "Layer only",
            Grow::Free => "Free scale",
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
    /// Kandinsky ImageSR's creativity: 0 faithful to 8 creative.
    pub creativity: u8,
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
    /// When the page last asked which models have all they run with.
    #[serde(skip)]
    ready_looked: Option<web_time::Instant>,
    /// The offscreen snapshot's Free scale: the box opens once the active layer has pixels.
    #[serde(skip)]
    box_pending: bool,
}

impl Default for UpscaleUi {
    fn default() -> Self {
        Self {
            target: Target::default(),
            grow: Grow::default(),
            scale: 2,
            model: upscale::DEFAULT.to_string(),
            creativity: upscale::DEFAULT_CREATIVITY,
            installed: Vec::new(),
            to_fetch: Vec::new(),
            looked: None,
            staged: false,
            ready_looked: None,
            box_pending: false,
        }
    }
}

impl UpscaleUi {
    /// The model chosen; the default for one no longer offered.
    fn chosen(&self) -> &'static UpscaleModel {
        upscale::find(&self.model).unwrap_or(&upscale::MODELS[0])
    }

    /// A free scale: the layer alone onto a box.
    fn free(&self) -> bool {
        self.target == Target::Layer && self.grow == Grow::Free
    }

    /// The model and creativity a free scale's box runs with.
    fn ai_scale(&self) -> AiScale {
        AiScale { model: self.chosen().id.to_string(), creativity: self.creativity, panel: true }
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

/// `ai.upscale`'s params for the tab as it stands (a free scale takes its box's too, [`box_params`]).
fn params(st: &UpscaleUi) -> Value {
    let model = st.chosen();
    let mut p = json!({"target": st.target.key(), "scale": st.scale, "model": model.id});
    if st.target == Target::Layer {
        p["result"] = json!(st.grow.key());
    }
    if model.has_creativity() {
        p["creativity"] = json!(st.creativity);
    }
    p
}

/// Has the active layer pixels to put a box around?
fn active_has_pixels(app: &PhotocraftApp) -> bool {
    app.session.active().and_then(|d| d.active_layer.and_then(|id| d.doc.layer(id))).and_then(|l| l.surface()).is_some_and(|s| !photocraft_engine::ai_upscale_cmds::shown_area(s).is_empty())
}

/// Is the panel's Free scale box open on the canvas?
fn box_open(app: &PhotocraftApp) -> bool {
    app.ui.transform.as_ref().is_some_and(|t| t.ai_scale.as_ref().is_some_and(|a| a.panel))
}

/// The box `t`'s bounds in document px: x0, y0, x1, y1 (it only scales and moves).
fn box_bounds(t: &FreeTransform) -> (f64, f64, f64, f64) {
    t.session.quad().iter().fold((f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY), |(x0, y0, x1, y1), q| (x0.min(q.x), y0.min(q.y), x1.max(q.x), y1.max(q.y)))
}

/// How many times larger the box makes the layer, along the side it grows most.
fn box_need(t: &FreeTransform) -> f64 {
    let (x0, y0, x1, y1) = box_bounds(t);
    let r = t.session.rect();
    ((x1 - x0) / r.width().max(1.0)).max((y1 - y0) / r.height().max(1.0))
}

/// `ai.upscale`'s params for a box with AI on: the frame `rect` mapped onto the box `quad` of
/// layer `layer`, with `ai`'s model. `Ok(None)` for a box no larger than the frame (an ordinary
/// transform makes it smaller); `Err` for a box that turns, skews or flips, which AI can't.
pub(crate) fn free_params(layer: u64, rect: Rect, quad: [Point; 4], ai: &AiScale) -> Result<Option<Value>, String> {
    let near = |a: f64, b: f64| (a - b).abs() < 0.01;
    let [a, b, c, d] = quad;
    let upright = near(a.y, b.y) && near(d.y, c.y) && near(a.x, d.x) && near(b.x, c.x) && b.x > a.x && d.y > a.y;
    if !upright {
        return Err(tr(crate::transform_tool::AI_ONLY_SCALES).to_string());
    }
    let (w, h) = (c.x - a.x, c.y - a.y);
    if (w / rect.width().max(1.0)).max(h / rect.height().max(1.0)) <= 1.0 + 1e-3 {
        return Ok(None);
    }
    let mut p = json!({
        "target": "layer", "layer": layer, "result": "free", "model": ai.model,
        "from": [rect.x0.round(), rect.y0.round(), rect.x1.round(), rect.y1.round()],
        "x": a.x.round(), "y": a.y.round(), "width": w.round().max(1.0), "height": h.round().max(1.0),
    });
    if upscale::find(&ai.model).is_some_and(|m| m.has_creativity()) {
        p["creativity"] = json!(ai.creativity);
    }
    Ok(Some(p))
}

/// [`free_params`] for the open box `t`.
pub(crate) fn box_params(t: &FreeTransform, ai: &AiScale) -> Result<Option<Value>, String> {
    free_params(t.layer, t.session.rect(), t.session.quad(), ai)
}

/// Run `ai.upscale` with a box's params, as one background job and History step: its result
/// (`{"job", "pending"}` while it runs), or why it didn't start.
pub(crate) fn run_free(app: &mut PhotocraftApp, p: Value) -> Result<Value, String> {
    crate::jobs_ui::run(app, CMD, p).map_err(|e| format!("{}: {e}", tr("AI Upscale")))
}

// ---------- Free Transform's AI toggle ----------

/// What the task bar's AI toggle shows for a box.
pub(crate) struct BarAi {
    /// Why AI can't run on this box, or `None`.
    pub why_not: Option<String>,
    /// The installed models: (id, name).
    pub models: Vec<(&'static str, &'static str)>,
    /// The model the toggle runs: the box's, else the preferences'.
    pub model: Option<String>,
}

/// The installed models, looking at the disk now and then.
fn installed_models(app: &mut PhotocraftApp, now: f64) -> Vec<&'static UpscaleModel> {
    look(app, now);
    upscale::MODELS.iter().filter(|m| has(&app.ui.ai_gen.upscale, m)).collect()
}

/// The model Free Transform's AI runs: the preferences' choice when it is installed, else the
/// first installed.
fn transform_model(app: &PhotocraftApp, installed: &[&'static UpscaleModel]) -> Option<&'static str> {
    let chosen = app.session.prefs().integrations.ai.upscale.transform_model.clone();
    installed.iter().find(|m| m.id == chosen).or(installed.first()).map(|m| m.id)
}

/// Can AI upscaling run on a box over `layer`: one pixel layer, whole (no selection)?
fn box_can_ai(app: &PhotocraftApp, t: &FreeTransform) -> Result<(), String> {
    photocraft_engine::ai_upscale_cmds::can_upscale(&app.session)?;
    let d = app.session.active().ok_or("no document open")?;
    let raster = d.doc.layer(photocraft_doc::LayerId(t.layer)).is_some_and(|l| matches!(l.content, photocraft_doc::LayerContent::Raster(_)) && l.video.is_none() && l.frame.is_none());
    if !raster || !t.layers.is_empty() || t.selection || t.target.is_some() || t.path.is_some() || t.content_aware.is_some() || d.doc.selection.is_some() {
        return Err(tr("AI upscaling works on one whole pixel layer, without a selection").to_string());
    }
    Ok(())
}

/// The task bar's AI for the box `t`.
pub(crate) fn bar_ai(app: &mut PhotocraftApp, now: f64, t: &FreeTransform) -> BarAi {
    let installed = installed_models(app, now);
    let models = installed.iter().map(|m| (m.id, m.name)).collect();
    let model = t.ai_scale.as_ref().map(|a| a.model.clone()).or_else(|| transform_model(app, &installed).map(str::to_string));
    let why_not = if installed.is_empty() {
        Some(tr("Install an upscale model to upscale with AI: Preferences › Generative AI › Upscale").to_string())
    } else {
        box_can_ai(app, t).err()
    };
    BarAi { why_not, models, model }
}

/// AI as Free Transform opens on the active layer: on when the toggle was left on and AI can run.
pub(crate) fn opening_ai(app: &mut PhotocraftApp) -> Option<AiScale> {
    if !app.session.prefs().integrations.ai.upscale.transform_ai {
        return None;
    }
    let t = app.ui.transform.clone()?;
    let installed = installed_models(app, 0.0);
    let model = transform_model(app, &installed)?;
    box_can_ai(app, &t).ok()?;
    Some(AiScale { model: model.to_string(), creativity: app.ui.ai_gen.upscale.creativity, panel: false })
}

/// The task bar's AI toggle: on or off for the open box, and kept for the next.
pub(crate) fn set_bar_ai(app: &mut PhotocraftApp, on: bool) {
    app.session.edit_prefs(|p| p.integrations.ai.upscale.transform_ai = on);
    let installed: Vec<&'static UpscaleModel> = upscale::MODELS.iter().filter(|m| has(&app.ui.ai_gen.upscale, m)).collect();
    let model = transform_model(app, &installed).map(str::to_string);
    let creativity = app.ui.ai_gen.upscale.creativity;
    if let Some(t) = app.ui.transform.as_mut() {
        t.ai_scale = match (on, model) {
            (true, Some(model)) => Some(AiScale { model, creativity, panel: false }),
            _ => None,
        };
    }
}

/// The AI menu's model: the one the open box runs, and Free Transform's from now on.
pub(crate) fn set_bar_model(app: &mut PhotocraftApp, id: &str) {
    app.session.edit_prefs(|p| p.integrations.ai.upscale.transform_model = id.to_string());
    if let Some(ai) = app.ui.transform.as_mut().and_then(|t| t.ai_scale.as_mut()) {
        ai.model = id.to_string();
    }
}

/// What the box's Enter runs, in the options bar beside its size fields.
pub(crate) fn box_note(ui: &mut egui::Ui, t: &FreeTransform, ai: &AiScale) {
    let colours = Tokens::get(ui.ctx());
    let Some(model) = upscale::find(&ai.model) else { return };
    let need = box_need(t);
    ui.separator();
    let text = if need <= 1.0 + 1e-3 {
        tr("AI Upscale: drag the box larger than the layer").to_string()
    } else if box_params(t, ai).is_err() {
        tr(crate::transform_tool::AI_ONLY_SCALES).to_string()
    } else {
        let line = format!("{} {}\u{00d7} \u{00b7} {}", model.name, model.scale_for(need), tr("Enter upscales"));
        let frame = t.session.rect();
        if model.too_small((frame.width().max(0.0) as u32, frame.height().max(0.0) as u32)) {
            format!("{line} \u{00b7} {}", crate::i18n::fmt(tl!("under {min} px: faces may distort"), &[("min", &model.min_side().unwrap_or_default().to_string())]))
        } else {
            line
        }
    };
    ui.label(RichText::new(text).color(colours.text_dim).size(11.5));
}

/// Open the box on the active layer, or say why not.
fn show_box(app: &mut PhotocraftApp, ctx: &egui::Context) {
    let ai = app.ui.ai_gen.upscale.ai_scale();
    match crate::transform_tool::begin_ai_scale(app, ctx, ai) {
        Ok(()) => {
            app.ui.status = crate::i18n::fmt(tl!("Drag the box's handles to any size, then press {key}"), &[("key", &crate::shortcuts::pretty("Enter"))]);
            app.ui.status_error = false;
        }
        Err(e) => crate::notices::error(app, format!("{}: {}", tr("AI Upscale"), tr(&e))),
    }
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
    if st.free() {
        // The box says how large: see `free_line`.
        return None;
    }
    let d = app.session.active()?;
    let now = if st.target == Target::Layer && st.grow == Grow::Layer {
        let b = d.active_layer.and_then(|id| d.doc.layer(id)).and_then(|l| l.surface()).map(photocraft_engine::ai_upscale_cmds::shown_area)?;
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
    if st.free()
        && let Some(t) = app.ui.transform.as_ref().filter(|t| t.ai_scale.is_some())
        && box_need(t) <= 1.0 + 1e-3
    {
        return Some(tr("Drag the box larger than the layer.").to_string());
    }
    None
}

/// Open Preferences on Generative AI › Upscale.
pub fn open_settings(app: &mut PhotocraftApp) {
    super::open_generative_ai(app, |f| {
        f.insert(PAGE_FIELD.into(), json!(PAGE));
    });
}

/// Start the upscale (a free scale runs its box).
fn start(app: &mut PhotocraftApp) {
    if app.ui.ai_gen.upscale.free() {
        crate::transform_tool::commit(app);
        return;
    }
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

/// The warning when what would be upscaled is under the model's smallest side
/// ([`UpscaleModel::min_side`]): the active layer as it shows, or the whole image.
fn small_warning(app: &PhotocraftApp, ui: &egui::Ui, model: &UpscaleModel) -> Option<String> {
    let min = model.min_side()?;
    let d = app.session.active()?;
    let layer_target = app.ui.ai_gen.upscale.target == Target::Layer;
    let (w, h) = if layer_target {
        let layer = d.active_layer.and_then(|id| d.doc.layer(id))?;
        let pixels = layer.surface()?;
        // What the layer shows is read pixel by pixel: once for each state of the document.
        let id = egui::Id::unique("ai-upscale-shown");
        let key = (d.path.clone(), d.revision, layer.id.0);
        let seen = ui.data(|data| data.get_temp::<((Option<String>, u64, u64), (u32, u32))>(id));
        match seen {
            Some((k, size)) if k == key => size,
            _ => {
                let area = photocraft_engine::ai_upscale_cmds::shown_area(pixels);
                let size = (area.width(), area.height());
                ui.data_mut(|data| data.insert_temp(id, (key, size)));
                size
            }
        }
    } else {
        (d.doc.size.width, d.doc.size.height)
    };
    if w == 0 || h == 0 || !model.too_small((w, h)) {
        return None;
    }
    let template = if layer_target {
        tl!("This layer is {w} \u{d7} {h} px. Under {min} px {model} can distort faces: SeedVR2 handles small pictures.")
    } else {
        tl!("This image is {w} \u{d7} {h} px. Under {min} px {model} can distort faces: SeedVR2 handles small pictures.")
    };
    Some(crate::i18n::fmt(template, &[("w", &w.to_string()), ("h", &h.to_string()), ("min", &min.to_string()), ("model", model.name)]))
}

/// What the chosen model is for, in a card with an info mark; a model only for non-commercial use
/// adds a warning line with its licence, and `small` one about the picture's size. Below, a link to the guide that compares the models;
/// returns its click.
fn model_note(ui: &mut egui::Ui, model: &UpscaleModel, small: Option<&str>) -> bool {
    let t = Tokens::get(ui.ctx());
    ui.add_space(8.0);
    let stroke = Stroke::new(1.0, if model.non_commercial || small.is_some() { t.warning } else { t.card_border });
    let mut guide = false;
    egui::Frame::new().fill(t.card).stroke(stroke).corner_radius(t.radius).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        note_line(ui, "info", t.accent_text, tr(model.role), t.text_dim);
        if model.non_commercial {
            ui.add_space(6.0);
            note_line(ui, "triangle-alert", t.warning, &format!("{} ({})", tr("Non-commercial use only"), model.licence), t.warning);
        }
        if let Some(small) = small {
            ui.add_space(6.0);
            note_line(ui, "triangle-alert", t.warning, small, t.warning);
        }
        ui.add_space(6.0);
        // Under the role's text, past the info mark.
        guide = guide_link(ui, 23.0);
    });
    ui.add_space(12.0);
    guide
}

/// "Compare the models" with an outward arrow: a link to the guide on the website, which shows
/// every model's results side by side with their speed. Short, to fit the panel at its narrowest;
/// the name and the tooltip say more. Returns its click.
fn guide_link(ui: &mut egui::Ui, indent: f32) -> bool {
    let t = Tokens::get(ui.ctx());
    let text = tr("Compare the models");
    let r = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add_space(indent);
            let r = ui.add(egui::Label::new(RichText::new(text).color(t.accent_text).size(11.5).underline()).sense(egui::Sense::click()));
            widgets::icon(ui, "external-link", 12.0, t.accent_text);
            r
        })
        .inner;
    if r.has_focus() {
        ui.painter().rect_stroke(r.rect.expand(2.0), t.radius_sm, Stroke::new(1.0, t.accent), egui::StrokeKind::Outside);
    }
    let more = tr("Every model's results side by side, with its speed and licence, on the website");
    let name = format!("{text}: {more}");
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &name));
    let r = r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(more);
    r.clicked()
}

/// An icon and the text beside it, wrapped under itself.
fn note_line(ui: &mut egui::Ui, icon: &str, tint: Color32, text: &str, color: Color32) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        widgets::icon(ui, icon, 15.0, tint);
        ui.add(egui::Label::new(RichText::new(text).color(color).size(11.5)).wrap());
    });
}

/// Kandinsky's creativity: a slider from Faithful to Creative over its calibrated levels.
fn creativity_row(ui: &mut egui::Ui, value: &mut u8) {
    let t = Tokens::get(ui.ctx());
    let tip = tr("Faithful keeps the picture as it is: faces, fine detail and lettering. Creative lets the model add texture and detail of its own, for surfaces, foliage and renders. The middle is what the model was calibrated for");
    let mut left = 0.0;
    ui.horizontal(|ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
        edit_label(ui, tr("Creativity"));
        left = ui.cursor().left();
        ui.spacing_mut().slider_width = (ui.available_width() - 2.0).max(48.0);
        let mut v = f32::from(*value);
        let range = f32::from(*upscale::CREATIVITY.start())..=f32::from(*upscale::CREATIVITY.end());
        let r = ui.add(egui::Slider::new(&mut v, range).step_by(1.0).show_value(false)).on_hover_text(tip);
        r.widget_info(|| egui::WidgetInfo::slider(true, f64::from(v), tr("Creativity")));
        *value = (v.round() as u8).min(*upscale::CREATIVITY.end());
    });
    // Its ends, close under the slider.
    ui.add_space(-4.0);
    let end = |text: &str| RichText::new(tr(text).to_string()).color(t.text_dim).size(11.0);
    ui.horizontal(|ui| {
        ui.add_space((left - ui.cursor().left()).max(0.0));
        ui.label(end("Faithful"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(2.0);
            ui.label(end("Creative"));
        });
    });
    ui.add_space(6.0);
}

/// `model`'s scales in words: "2 or 4", "2, 3 or 4".
fn scales_in_words(model: &UpscaleModel) -> String {
    let all: Vec<String> = model.scales().iter().map(u32::to_string).collect();
    match all.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} {} {last}", rest.join(", "), tr("or")),
        _ => all.join(""),
    }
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
    let was = app.ui.ai_gen.upscale.model.clone();
    model_row(app, ui, busy);
    let picked = app.ui.ai_gen.upscale.model != was;
    let model = app.ui.ai_gen.upscale.chosen();
    let small = small_warning(app, ui, model);
    if model_note(ui, model, small.as_deref()) {
        crate::links::open(app, &ui.ctx().clone(), crate::links::UPSCALE_GUIDE);
    }
    let before = app.ui.ai_gen.upscale.clone();
    let mut st = before.clone();
    // A model with other scales takes the nearest of its own at or above.
    if !model.scales().contains(&st.scale) {
        st.scale = model.scale_for(f64::from(st.scale));
    }
    // Free scale's box: closed (Esc, another tool) it comes back with the button under Result. A
    // box this pass opens itself (Free scale just chosen, the snapshot's) shows no button first.
    let boxed = box_open(app);
    // (The snapshot's script makes its layer first: a command run under the box commits it.)
    let pending = before.box_pending
        && active_has_pixels(app)
        && app.session.active().is_some_and(|d| d.doc.selection.is_none() && d.active_layer.is_some_and(|id| !d.doc.is_background(id)));
    let can_show = blocked(app).is_none();
    let mut show = false;
    ui.add_enabled_ui(!busy, |ui| {
        // What is upscaled, the active layer named in it: no row of its own for the name.
        let layer = app.session.active().and_then(|d| d.active_layer.and_then(|id| d.doc.layer(id))).map(|l| l.name.clone());
        let this_layer = match &layer {
            Some(name) => crate::i18n::fmt(tl!("Layer: {name}"), &[("name", name)]),
            None => tr("Layer: none selected").to_string(),
        };
        let targets: Vec<(Target, &str)> = Target::ALL.iter().map(|k| (*k, if *k == Target::Layer { this_layer.as_str() } else { tr(k.label()) })).collect();
        ui.horizontal(|ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            edit_label(ui, tr("Upscale"));
            let left = (ui.available_width() - 2.0).max(80.0);
            widgets::dropdown_literal(ui, "ai-upscale-target", tr("Upscale"), &mut st.target, &targets, left);
        })
        .response
        .on_hover_text(tr("The active layer, or every pixel layer of the image. Type, shapes and smart objects grow with the image without losing detail"));
        ui.add_space(6.0);
        if st.target == Target::Layer {
            let grows: Vec<(Grow, &str)> = Grow::ALL.iter().map(|k| (*k, tr(k.label()))).collect();
            choice(ui, "ai-upscale-grow", tr("Result"), &mut st.grow, &grows, tr("Grow the image makes the canvas and every layer larger, as Image Size does, with this layer's detail from the model. Layer only makes this layer larger on the same canvas, around its centre. Free scale puts a box on the layer to drag to any size: the model makes it 2, 3 or 4 times larger, whichever reaches the box, and resampling takes it onto the box"));
            if st.free() && before.free() && !boxed && !pending {
                ui.horizontal(|ui| {
                    edit_label(ui, "");
                    let width = (ui.available_width() - 2.0).max(80.0);
                    show = ui
                        .add_enabled_ui(can_show, |ui| widgets::secondary_button(ui, tr("Show Scale Transform"), width))
                        .inner
                        .on_hover_text(tr("Put the scale transform on the layer again, to drag to the size you want"))
                        .clicked();
                });
                ui.add_space(6.0);
            }
        }
        if !st.free() {
            let scales: Vec<(u32, String)> = model.scales().iter().map(|k| (*k, format!("{k}\u{00d7}"))).collect();
            let options: Vec<(u32, &str)> = scales.iter().map(|(k, l)| (*k, l.as_str())).collect();
            ui.horizontal(|ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                edit_label(ui, tr("Scale"));
                let left = (ui.available_width() - 2.0).max(80.0);
                widgets::dropdown_literal(ui, "ai-upscale-scale", tr("Scale"), &mut st.scale, &options, left);
            });
            ui.add_space(6.0);
        }
        if model.has_creativity() {
            creativity_row(ui, &mut st.creativity);
        }
    });
    {
        let keep = &mut app.ui.ai_gen.upscale;
        (keep.target, keep.grow, keep.scale, keep.creativity) = (st.target, st.grow, st.scale, st.creativity);
    }
    share_free_model(app, picked || !before.free());
    let model = app.ui.ai_gen.upscale.chosen();
    let st = UpscaleUi { model: model.id.to_string(), ..st };
    // Free scale's box: shown when it is chosen, gone when it isn't, and given the model as it changes.
    if !busy && ((st.free() && (!before.free() || pending) && !boxed && can_show) || (show && can_show)) {
        app.ui.ai_gen.upscale.box_pending = false;
        show_box(app, ui.ctx());
    } else if boxed && !st.free() {
        crate::transform_tool::cancel(app);
    } else if st.free()
        && let Some(t) = app.ui.transform.as_mut().filter(|t| t.ai_scale.is_some())
    {
        // Any box with AI on: one opened from Free Transform runs the panel's model too, once it
        // is installed.
        let panel = t.ai_scale.as_ref().is_some_and(|a| a.panel);
        if panel || has(&st, model) {
            t.ai_scale = Some(AiScale { panel, ..st.ai_scale() });
        }
    }
    let boxed = box_open(app);
    if let Some(((w, h), (nw, nh))) = sizes(app, &app.ui.ai_gen.upscale) {
        ui.label(RichText::new(format!("{w} \u{00d7} {h} px \u{2192} {nw} \u{00d7} {nh} px")).color(t.text_dim).size(11.5));
        ui.add_space(6.0);
    } else if st.free()
        && let Some(line) = free_line(app, model)
    {
        ui.add(egui::Label::new(RichText::new(line).color(t.text_dim).size(11.5)).wrap());
        ui.add_space(6.0);
    }

    let why = blocked(app).or_else(|| (st.free() && !boxed).then(|| tr("The scale transform is closed: Show Scale Transform brings it back.").to_string()));
    let missing = !has(&app.ui.ai_gen.upscale, model);
    // The model chosen isn't installed: the way to it, in the room above the foot.
    if !busy && missing {
        let title = format!("{} {}", model.name, tr("isn't installed yet."));
        let left = room.map(|r| r - (ui.cursor().top() - top) - super::tab_foot_height(ui));
        install_prompt(app, ui, &title, tr("It runs on this computer, and nothing is uploaded."), model, left);
    }
    let line = match (job, &why) {
        (Some(job), _) => if job.message.is_empty() { job.label.clone() } else { job.message.clone() },
        (None, Some(why)) => why.clone(),
        (None, None) if boxed => format!("{} {}", crate::i18n::fmt(tl!("Press {key} or Upscale."), &[("key", &crate::shortcuts::pretty("Enter"))]), tr("One undo takes it away.")),
        (None, None) => tr("Runs on this computer, a tile at a time. One undo takes it away.").to_string(),
    };
    let text = (busy || !missing).then(|| (line, why.is_some() && !busy));
    let (mut clicked, mut cancel, mut close) = (false, None, false);
    let left = room.map(|r| r - (ui.cursor().top() - top));
    super::tab_foot(ui, left, text, |ui| {
        if let Some(job) = job {
            widgets::job_bar(ui, job, (ui.available_width() - 84.0).max(40.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::secondary_button(ui, tr("Cancel"), 70.0).clicked() {
                    cancel = Some(job.id);
                }
            });
            return;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            clicked = ui.add_enabled_ui(why.is_none(), |ui| widgets::primary_button(ui, tr("Upscale"), 160.0)).inner.clicked();
            if boxed && widgets::secondary_button(ui, tr("Cancel"), 70.0).on_hover_text(tr("Close the box without upscaling (Esc)")).clicked() {
                close = true;
            }
        });
    });
    if let Some(id) = cancel {
        crate::jobs_ui::cancel(app, id);
    }
    if close {
        crate::transform_tool::cancel(app);
    }
    if !busy && why.is_none() && clicked {
        start(app);
    }
}

/// Free scale's model is Free Transform's too (its AI toggle and menu, Preferences › Upscale): one
/// choice, whichever box runs it. `here`: the panel's model was just picked, or Free scale just
/// chosen: an installed one becomes the preferences'. Else one picked there (installed) becomes
/// the panel's.
fn share_free_model(app: &mut PhotocraftApp, here: bool) {
    let st = &app.ui.ai_gen.upscale;
    let model = st.chosen();
    let preferred = app.session.prefs().integrations.ai.upscale.transform_model.clone();
    if !st.free() || preferred == model.id {
        return;
    }
    if here {
        if has(st, model) {
            app.session.edit_prefs(|p| p.integrations.ai.upscale.transform_model = model.id.to_string());
        }
    } else if let Some(m) = upscale::find(&preferred).filter(|m| has(st, m) && has(st, model)) {
        app.ui.ai_gen.upscale.model = m.id.to_string();
    }
}

/// What a free scale will make: the box's size, and the model's scale on the way, or what to do.
fn free_line(app: &PhotocraftApp, model: &UpscaleModel) -> Option<String> {
    let Some(t) = app.ui.transform.as_ref().filter(|t| t.ai_scale.is_some()) else {
        return Some(crate::i18n::fmt(
            tl!("Drag the scale transform on the canvas to the size you want: the model makes the layer {scales} times larger, whichever reaches it, and it is resized onto it."),
            &[("scales", &scales_in_words(model))],
        ));
    };
    let r = t.session.rect();
    let (x0, y0, x1, y1) = box_bounds(t);
    let need = box_need(t);
    let size = format!("{} \u{00d7} {} px \u{2192} {} \u{00d7} {} px", r.width().round(), r.height().round(), (x1 - x0).round(), (y1 - y0).round());
    if need <= 1.0 + 1e-3 {
        return Some(size);
    }
    Some(format!("{size} \u{00b7} {} {}\u{00d7}", model.name, model.scale_for(need)))
}

/// The offscreen snapshot's Upscale (`--ai-setup-demo upscale…`): the tab, with no model
/// (`-none`), on the whole image (`-image`), with Kandinsky (`-kandinsky`) or Steppe (`-steppe`), with a
/// non-commercial model (`-nc`), on Free scale (`-free`), or the page (`-prefs`, with an install
/// error: `-prefs-error`). False for anything else.
pub fn demo(app: &mut PhotocraftApp, what: &str) -> bool {
    (app.ui.ai_gen.mode, app.ui.ai_gen.task) = (Mode::Edit, EditTask::Upscale);
    let st = &mut app.ui.ai_gen.upscale;
    if !what.starts_with("-prefs") {
        st.installed = upscale::MODELS.iter().map(|m| (m.id, what != "-none" && (!m.non_commercial || what == "-nc"))).collect();
        st.staged = true;
    }
    match what {
        "" | "-prefs" | "-none" => {}
        "-prefs-error" => {
            super::open_generative_ai(app, |f| {
                f.insert(PAGE_FIELD.into(), json!(PAGE));
                let text = "the download was sent to `https://example.com/nodes.py`, which is not a host model files or ComfyUI are served from";
                f.insert(INSTALL_STATUS.into(), json!({"model": "kandinsky", "text": text, "error": true}));
            });
            return true;
        }
        "-image" => st.target = Target::Image,
        "-kandinsky" => st.model = "kandinsky".into(),
        "-steppe" => st.model = "steppe".into(),
        "-nc" => st.model = "ultrasharp-v2".into(),
        "-free" => (st.model, st.grow, st.box_pending) = ("kandinsky".into(), Grow::Free, true),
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

/// Is `model` there, with the files it runs with (and its node pack, which the folders don't
/// show: [`READY`] says)?
fn listed(f: &Map<String, Value>, model: &UpscaleModel) -> bool {
    let files = super::folders::files_of(f);
    let nodes = model.nodes.is_none() || f.get(READY).and_then(|r| r.get(model.id)).and_then(Value::as_bool).unwrap_or(true);
    nodes && file_listed(&files, model.folder, model.file) && model.shared.iter().all(|s| file_listed(&files, s.folder, s.file))
}

/// What installing `model` would download, by what the dialog lists.
fn listed_fetch(f: &Map<String, Value>, model: &UpscaleModel) -> u64 {
    let files = super::folders::files_of(f);
    let own = if file_listed(&files, model.folder, model.file) { 0 } else { model.size };
    own + model.shared.iter().filter(|s| !file_listed(&files, s.folder, s.file)).map(|s| s.size).sum::<u64>()
}

/// One model's card: its name (installed, a radio button choosing it for Free Transform's AI),
/// what it is for, its licence, its size, and Installed or Install.
fn model_card(ui: &mut egui::Ui, f: &mut Map<String, Value>, m: &UpscaleModel, width: f32, set_up: bool, action: &mut Option<String>, transform: &mut String) {
    let t = Tokens::get(ui.ctx());
    let installed = listed(f, m);
    let size = if installed { m.size } else { listed_fetch(f, m) };
    let job = f.get(INSTALL_JOB).cloned();
    let downloading = job.as_ref().and_then(|j| j.get("model")).and_then(Value::as_str).map(str::to_string);
    let mut open = None;
    let mut pack_page = None;
    egui::Frame::new().fill(t.card).stroke(Stroke::new(1.0, t.card_border)).corner_radius(t.radius).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
        ui.set_width(width - 22.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.vertical(|ui| {
                ui.set_max_width((width - 240.0).max(160.0));
                if installed {
                    let on = transform.as_str() == m.id;
                    if super::enhance::radio(ui, on, m.name).on_hover_text(tr("Free Transform's AI upscales with this model")).clicked() {
                        *transform = m.id.to_string();
                    }
                } else {
                    ui.label(RichText::new(m.name).font(crate::theme::medium(13.0)).color(t.text));
                }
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
                if let Some(pack) = m.nodes {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.label(RichText::new(tr("Runs on the community nodes")).color(t.text_faint).size(11.0));
                        if link(ui, pack.name) {
                            pack_page = Some(pack.page());
                        }
                        ui.label(RichText::new(format!("({}), {}", pack.licence, tr("installed into the engine with it"))).color(t.text_faint).size(11.0));
                    });
                }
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
            if error {
                crate::ai_widgets::error_card(ui, &text);
            } else {
                ui.add(egui::Label::new(RichText::new(text).color(t.text_faint).size(11.0)).wrap().selectable(true));
            }
        }
    });
    if let Some(url) = open.map(str::to_string).or(pack_page) {
        f.insert(OPEN_URL.into(), json!(url));
    }
    ui.add_space(6.0);
}

/// A section of the page: its title, what it says, and which models it lists.
type PageGroup = (&'static str, &'static str, fn(&UpscaleModel) -> bool);

/// The page: the models that restore detail, the fast ones, and the non-commercial ones.
pub(super) fn page(ui: &mut egui::Ui, ai: &mut Map<String, Value>, f: &mut Map<String, Value>) {
    let t = Tokens::get(ui.ctx());
    let width = ui.available_width();
    let wrapped = |ui: &mut egui::Ui, text: &str, color: Color32, size: f32| super::enhance::wrapped(ui, text, color, size, width);
    wrapped(ui, tr("AI Gen › Edit › Upscale and Image › AI Upscale make pictures 2, 3 or 4 times larger on this computer, with detail a model adds instead of the blur of resampling. Nothing is uploaded."), t.text_dim, 13.0);
    ui.add_space(4.0);
    wrapped(ui, tr("Free Transform's AI toggle upscales with the installed model whose button is filled."), t.text_faint, 11.5);
    ui.add_space(4.0);
    if guide_link(ui, 0.0) {
        f.insert(OPEN_URL.into(), json!(crate::links::UPSCALE_GUIDE));
    }
    ui.add_space(10.0);
    let mut s: upscale::UpscaleSettings = ai.get("upscale").cloned().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    // The chosen model, else the first installed: what the toggle runs.
    let installed: Vec<&'static str> = upscale::MODELS.iter().filter(|m| listed(f, m)).map(|m| m.id).collect();
    let before = s.transform_model.clone();
    if !installed.contains(&s.transform_model.as_str()) {
        s.transform_model = installed.first().map_or(before.clone(), |id| id.to_string());
    }
    let shown = s.transform_model.clone();
    let set_up = f.get(super::SETUP).and_then(|st| st.get("route")).and_then(Value::as_str).is_some_and(|r| !r.is_empty());
    let mut action = None;
    let groups: [PageGroup; 3] = [
        ("Restore detail", "SeedVR2, Kandinsky and Steppe rebuild detail as they enlarge, rather than only sharpening. SeedVR2 and Kandinsky are slower than the fast models and need a graphics card with 8 GB or more (12 GB for SeedVR2 7B and Kandinsky); Steppe is small and quick.", |m| m.restores() && !m.non_commercial),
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
            model_card(ui, f, m, width, set_up, &mut action, &mut s.transform_model);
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
    // Only a click is kept: the fallback to the first installed model is what is shown, not a choice.
    if s.transform_model != shown {
        ai.insert("upscale".into(), serde_json::to_value(&s).unwrap_or_else(|_| json!({})));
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
    (app.ui.ai_gen.upscale.looked, app.ui.ai_gen.upscale.ready_looked) = (None, None);
    f.insert(INSTALL_STATUS.into(), json!({"model": model.id, "text": format!("{} {}", model.name, tr("is installed.")), "error": false}));
}

/// Follow the download that runs, from the dialog's frame; and now and then, which models with a
/// node pack have it, for the page.
pub(super) fn follow_install(app: &mut PhotocraftApp, f: &mut Map<String, Value>) {
    let st = &mut app.ui.ai_gen.upscale;
    if st.ready_looked.is_none_or(|t| t.elapsed().as_secs_f64() >= LOOK_EVERY) {
        st.ready_looked = Some(web_time::Instant::now());
        let ready: Map<String, Value> =
            photocraft_engine::ai_upscale_cmds::installed(&app.session).into_iter().filter(|(id, _)| upscale::find(id).is_some_and(|m| m.nodes.is_some())).map(|(id, on)| (id.to_string(), json!(on))).collect();
        f.insert(READY.into(), Value::Object(ready));
    }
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
        // Kandinsky is told its creativity; the others have none.
        st.model = "kandinsky".into();
        st.creativity = 2;
        assert_eq!(params(&st)["creativity"], json!(2));
    }

    #[test]
    fn free_scale_puts_a_scale_only_box_on_the_layer_and_runs_onto_it() {
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        let ctx = app.ctx().clone();
        app.run("file.new", json!({"width": 64, "height": 48})).unwrap();
        app.run("layer.new.layer", json!({})).unwrap();
        app.run("select.rect", json!({"x": 8, "y": 8, "width": 20, "height": 10})).unwrap();
        app.run("edit.fill", json!({"color": "#c03020"})).unwrap();
        app.run("select.deselect", json!({})).unwrap();
        app.ui.ai_gen.upscale = UpscaleUi { grow: Grow::Free, model: "kandinsky".into(), creativity: 6, ..Default::default() };
        show_box(&mut app, &ctx);
        let t = app.ui.transform.clone().expect("the box is open");
        assert_eq!(t.session.rect(), Rect::new(8.0, 8.0, 28.0, 18.0), "around the layer's pixels");
        assert!(t.scale_only() && !t.session.allows().warp);
        // While it is open, the other transforms are refused.
        assert!(crate::menus::invoke(&mut app, &ctx, "edit.transform.rotate", json!({})).is_err());
        // A box no larger than the layer runs nothing.
        assert_eq!(box_params(&t, t.ai_scale.as_ref().unwrap()), Ok(None));
        let p = |x: f64, y: f64| Point::new(x, y);
        app.ui.transform.as_mut().unwrap().edit_box(|b| b.quad = [p(4.0, 2.0), p(54.0, 2.0), p(54.0, 32.0), p(4.0, 32.0)]);
        let t = app.ui.transform.clone().unwrap();
        let params = box_params(&t, t.ai_scale.as_ref().unwrap()).unwrap().unwrap();
        assert_eq!(
            params,
            json!({"target": "layer", "layer": t.layer, "result": "free", "model": "kandinsky", "from": [8.0, 8.0, 28.0, 18.0], "x": 4.0, "y": 2.0, "width": 50.0, "height": 30.0, "creativity": 6})
        );
        // A turned box can't be upscaled: AI only scales.
        let turned = [p(10.0, 0.0), p(60.0, 10.0), p(50.0, 40.0), p(0.0, 30.0)];
        assert!(free_params(t.layer, t.session.rect(), turned, t.ai_scale.as_ref().unwrap()).is_err());
        // Esc leaves the layer as it was.
        crate::transform_tool::cancel(&mut app);
        assert!(app.ui.transform.is_none());
        let st = app.session.active().unwrap();
        let b = st.doc.layer(st.active_layer.unwrap()).unwrap().surface().unwrap().content_bounds();
        assert_eq!([b.x0, b.y0, b.x1, b.y1], [8, 8, 28, 18]);
    }

    #[test]
    fn free_transforms_ai_toggle_turns_upscaling_on_and_keeps_the_choice() {
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        let ctx = app.ctx().clone();
        app.run("file.new", json!({"width": 64, "height": 48})).unwrap();
        app.run("layer.new.layer", json!({})).unwrap();
        app.run("select.rect", json!({"x": 8, "y": 8, "width": 20, "height": 10})).unwrap();
        app.run("edit.fill", json!({"color": "#c03020"})).unwrap();
        app.run("select.deselect", json!({})).unwrap();
        let st = &mut app.ui.ai_gen.upscale;
        st.installed = upscale::MODELS.iter().map(|m| (m.id, m.id == "realesrgan" || m.id == "kandinsky")).collect();
        st.staged = true;
        crate::menus::invoke(&mut app, &ctx, "edit.freeTransform", json!({})).unwrap();
        assert!(app.ui.transform.as_ref().is_some_and(|t| t.ai_scale.is_none()), "Free Transform opens with AI off");
        set_bar_ai(&mut app, true);
        // The preferences' model isn't installed: the first installed one runs.
        assert_eq!(app.ui.transform.as_ref().and_then(|t| t.ai_scale.as_ref()).map(|a| a.model.as_str()), Some("kandinsky"));
        assert!(app.session.prefs().integrations.ai.upscale.transform_ai, "kept for the next box");
        // With AI on the box only scales.
        assert!(crate::menus::invoke(&mut app, &ctx, "edit.transform.rotate", json!({})).is_err());
        set_bar_model(&mut app, "realesrgan");
        assert_eq!(app.ui.transform.as_ref().and_then(|t| t.ai_scale.as_ref()).map(|a| a.model.as_str()), Some("realesrgan"));
        assert_eq!(app.session.prefs().integrations.ai.upscale.transform_model, "realesrgan");
        set_bar_ai(&mut app, false);
        assert!(app.ui.transform.as_ref().is_some_and(|t| t.ai_scale.is_none()) && !app.session.prefs().integrations.ai.upscale.transform_ai);
        crate::transform_tool::cancel(&mut app);
    }

    #[test]
    fn free_scale_and_free_transform_run_the_same_model() {
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        let st = &mut app.ui.ai_gen.upscale;
        st.installed = upscale::MODELS.iter().map(|m| (m.id, m.id == "realesrgan" || m.id == "kandinsky")).collect();
        (st.staged, st.grow, st.model) = (true, Grow::Free, "kandinsky".into());
        app.session.edit_prefs(|p| p.integrations.ai.upscale.transform_model = "realesrgan".into());
        // Picked in the panel: the preferences follow, so a box from Free Transform runs it too.
        share_free_model(&mut app, true);
        assert_eq!(app.session.prefs().integrations.ai.upscale.transform_model, "kandinsky");
        // Picked in the preferences (or the task bar's menu): the panel follows.
        app.session.edit_prefs(|p| p.integrations.ai.upscale.transform_model = "realesrgan".into());
        share_free_model(&mut app, false);
        assert_eq!(app.ui.ai_gen.upscale.model, "realesrgan");
        // A model not installed yet stays the panel's, for its install prompt.
        app.ui.ai_gen.upscale.model = "seedvr2-3b".into();
        share_free_model(&mut app, true);
        share_free_model(&mut app, false);
        assert_eq!((app.ui.ai_gen.upscale.model.as_str(), app.session.prefs().integrations.ai.upscale.transform_model.as_str()), ("seedvr2-3b", "realesrgan"));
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
