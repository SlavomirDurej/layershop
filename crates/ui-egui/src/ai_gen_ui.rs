//! Generative AI in the shell: the Window › AI Gen panel (a tab of the Properties dock group)
//! and the model settings in Edit › Preferences › Generative AI.
//!
//! The panel picks a model, takes a prompt and runs the engine's `ai.generate` as a background
//! job: the result lands on a new layer over the selection. Its two tabs say what the user is
//! there to do ([`Mode`]): **Create** a new image from the prompt alone, or **Edit** a picture
//! that is there. Edit has a task row ([`EditTask`]): **Change** the picture, or the selected
//! part of it, as the prompt says, **Restyle** it (redraw it, keeping its composition), or
//! **Remove BG** ([`remove_bg`], which runs models of its own and takes no prompt). Which
//! of the engine's techniques that is (`ai.generate`'s `mode`: txt2img, inpaint, img2img,
//! imgEdit) follows from the task and from what the chosen model can do ([`technique`]); the
//! settings few people change sit in a section that opens (Advanced). The settings page edits
//! `integrations.ai` (the ComfyUI server, local and cloud models and their rendering parameters)
//! in the Preferences dialog's draft, like every other section; API keys are saved apart from
//! the preferences through [`crate::Services::save_ai_keys`].
//!
//! The strings here go through [`tr`] rather than `tl!`: they fall back to English until the
//! catalogs gain them (the `tl!` scan requires every complete language to have each literal).

use egui::{RichText, vec2};
use photocraft_aigen::{Family, Model, Provider, Settings, TextProvider};
use photocraft_doc::{GenerationMode, GenerationQuality};
use photocraft_engine::ai_cmds::SourceRef;
use photocraft_engine::jobs::JobInfo;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::PhotocraftApp;
use crate::theme::Tokens;
use crate::ai_widgets as widgets;
use craft::ui::contract::Props as _;

/// The panel's id in the panel registry and the workspace.
pub const ID: &str = "aiGen";
/// Window › AI Gen.
pub const PANEL: &str = "window.panel.aiGen";
/// Put the prompt a generated layer was made with into the prompt box: `{"layer": id?}` (the
/// active layer without it). What the panel's Load Prompt button does.
pub const LOAD_PROMPT: &str = "window.panel.aiGen.loadPrompt";
/// How many images Generate makes: `{"count": 1..10}`, the batch menu beside it.
pub const BATCH_MENU: &str = "window.panel.aiGen.batch";
/// The engine command the panel runs.
const GENERATE: &str = "ai.generate";

/// What the user is there to do: the panel's two tabs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    /// A new image from the prompt alone.
    #[default]
    #[serde(alias = "txt2img")]
    Create,
    /// A picture that is there is changed ([`EditTask`]). The aliases are the tabs an earlier
    /// build had, one per technique: a state saved then still loads.
    #[serde(alias = "inpaint", alias = "img2img", alias = "imgEdit")]
    Edit,
}

impl Mode {
    pub const ALL: [Mode; 2] = [Mode::Create, Mode::Edit];

    pub fn label(self) -> &'static str {
        match self {
            Mode::Create => "Create",
            Mode::Edit => "Edit",
        }
    }

    fn tip(self) -> &'static str {
        match self {
            Mode::Create => "Generate a new image from the prompt, into the selection or the whole canvas",
            Mode::Edit => "Change a picture that is there: repaint a selection, change it as you say, or restyle it. The result is a new layer",
        }
    }
}

/// What Edit does with the picture: the row under the tabs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EditTask {
    /// The picture, or with a selection the selected part of it, is changed as the prompt says.
    #[default]
    Change,
    /// The picture is redrawn following the prompt, as closely as the strength says.
    Restyle,
    /// The layer's background is taken away ([`remove_bg`]): no prompt, no image model.
    RemoveBg,
    /// The layer or the whole image is made larger by a model ([`upscale`]): no prompt.
    Upscale,
    /// The layer is taken apart into layers by Nano Banana 3 ([`split`]): no prompt.
    Split,
}

impl EditTask {
    pub const ALL: [EditTask; 5] = [EditTask::Change, EditTask::Restyle, EditTask::RemoveBg, EditTask::Upscale, EditTask::Split];

    pub fn label(self) -> &'static str {
        match self {
            EditTask::Change => "Change",
            EditTask::Restyle => "Restyle",
            EditTask::RemoveBg => "Remove BG",
            EditTask::Upscale => "Upscale",
            EditTask::Split => "Split",
        }
    }

    fn tip(self) -> &'static str {
        match self {
            EditTask::Change => {
                "Change the picture as the prompt says. With a selection (any selection tool, or the mask tools under the prompt) only that part changes, and the rest stays exactly as it was"
            }
            EditTask::Restyle => {
                "Redraw the picture following the prompt, keeping its composition: a layer of this document, or another open document. Strength is how far it may depart"
            }
            EditTask::RemoveBg => "Take the layer's background away on this computer: the main subject, what is selected, or what you describe or click",
            EditTask::Upscale => "Make the layer or the whole image 2, 3 or 4 times larger on this computer, with detail a model adds",
            EditTask::Split => "Take the layer apart into layers in the cloud with Nano Banana 3: a filled background and one layer for each object",
        }
    }
}

/// Create's two ways, under the tabs: the prompt alone, or the scene laid out in boxes
/// ([`regions`]), which only models trained on boxes take.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CreateTask {
    #[default]
    Prompt,
    Regions,
}

impl CreateTask {
    pub const ALL: [CreateTask; 2] = [CreateTask::Prompt, CreateTask::Regions];

    pub fn label(self) -> &'static str {
        match self {
            CreateTask::Prompt => "Prompt",
            CreateTask::Regions => "Regions",
        }
    }
}

/// How a change is asked of a model that can do it both ways (Advanced › Method). A model that
/// can do only one is asked that way, whatever this says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Method {
    /// The model is shown the picture and told what to change (`ai.generate`'s `imgEdit`).
    #[default]
    Instruct,
    /// The selection is the model's mask, and it paints what the prompt describes inside it
    /// (`ai.generate`'s `inpaint`).
    Fill,
}

/// The panel's state (in `UiState`, so `ui.inspect` reports it).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AiGenUi {
    /// The tab in front.
    pub mode: Mode,
    /// Edit: what to do with the picture.
    pub task: EditTask,
    /// Edit › Remove BG: what to keep, and where the result goes.
    pub remove_bg: remove_bg::RemoveBgUi,
    /// Edit › Upscale: what grows, how much, and with which model.
    pub upscale: upscale::UpscaleUi,
    /// Edit › Split: how many layers, or what they are.
    pub split: split::SplitUi,
    /// Create: the prompt alone, or the scene laid out in regions (a model that takes them).
    pub create_task: CreateTask,
    /// Create › Regions: the region selected in the list and on the canvas.
    pub region: Option<u32>,
    #[serde(skip)]
    pub(crate) regions: regions::RegionsUi,
    /// Change: how a model that both edits and inpaints is asked.
    pub method: Method,
    /// The model chosen for Create and for Restyle, which list the models that generate (empty:
    /// the first enabled one).
    pub model: String,
    /// Change: the mask is being painted with the panel's brush (see [`mask_bar`]); while it is,
    /// the Brush adds to the mask and the Eraser takes away, whatever the colours are.
    pub mask_brush: bool,
    /// Restyle: the picture to redraw (`None`: the active layer when it has pixels, else the
    /// first that is offered).
    pub img_source: Option<SourceRef>,
    /// Restyle: how far the result may depart from the picture, 0..=1.
    pub img_strength: f64,
    /// The model chosen for Change, which lists the models that edit or inpaint.
    pub edit_model: String,
    /// Change, by instruction: the picture to change (`None`: the active layer when it has
    /// pixels, else the first that is offered).
    pub edit_source: Option<SourceRef>,
    /// The reference chip whose name and picture are open under the chips (the references are
    /// the document's, see [`refs`]).
    #[serde(skip)]
    editing_ref: Option<usize>,
    /// Change, by instruction: how much of a local model's schedule to run.
    pub edit_quality: GenerationQuality,
    pub prompt: String,
    /// Ask for a transparent background (models that support it).
    pub alpha: bool,
    /// Magic Prompt (Advanced, Ideogram 4.6 with its Magic Prompt LoRA set up): the prompt
    /// is rewritten as the detailed caption the model was trained on (`ai.generate`'s
    /// `magicPrompt`). On until the user unticks it.
    pub magic_prompt: bool,
    /// The seed to render with (Advanced). `None`: the model's own setting, a new one each time
    /// unless it has a fixed seed.
    pub seed: Option<u64>,
    /// The Advanced section is open.
    pub advanced: bool,
    /// The LoRAs added to each local model's generations (Advanced › LoRAs), by model id.
    pub loras: std::collections::BTreeMap<String, Vec<loras::PanelLora>>,
    /// The seed the last generation was rendered with, to keep for the next (Advanced).
    pub last_seed: Option<u64>,
    /// What the last generation cost in US dollars, when the provider reported it (OpenAI).
    pub last_cost: Option<f64>,
    /// The floating panel is open. Only the themes that don't dock Properties (Studio, Classic)
    /// use it; in the Pro themes the panel is a tab of that dock group.
    pub floating: bool,
    /// The model files the ComfyUI in the settings listed when last asked (`ai.comfyModels`,
    /// without starting it): which local models can run. `None`: it has not answered in this
    /// session. And that look, running in the background.
    #[serde(skip)]
    pub(crate) server_files: Option<std::collections::BTreeMap<String, Vec<String>>>,
    #[serde(skip)]
    server_job: Option<u64>,
    /// When the server was last asked (UI time; never: −∞), the setup endings seen then, and
    /// whether the app had the focus last frame.
    #[serde(skip)]
    server_asked: f64,
    #[serde(skip)]
    server_seq: u64,
    #[serde(skip)]
    focused: bool,
    /// The prompt enhancement running (its job id): the prompt box is veiled until it answers.
    #[serde(skip)]
    pub(crate) enhance_job: Option<u64>,
    /// The prompt as it was before the last enhancement, to go back to; dropped once the prompt
    /// is typed in.
    pub before_enhance: Option<String>,
    /// Who wrote the enhanced prompt: "Claude (claude-haiku-5-5)".
    #[serde(skip)]
    enhanced_by: String,
    /// The style preset added to the prompt (an id of `photocraft_aigen::STYLES`; empty: none).
    pub style: String,
    /// The style preset the enhanced prompt was written for (empty: none), while
    /// [`Self::before_enhance`] is kept: a style chosen since may not suit it.
    pub enhanced_style: String,
    /// The style picker's tab: 0 All, then the groups in order.
    #[serde(skip)]
    style_tab: usize,
    /// Whether the style picker is open.
    #[serde(skip)]
    style_open: bool,
    /// Where the user moved or resized the style picker to, this session; `None` hangs it from the Style button.
    #[serde(skip)]
    style_rect: Option<egui::Rect>,
    /// How many images Generate makes, 1 to [`photocraft_engine::ai_cmds::MAX_BATCH`].
    pub batch: u32,
    /// Animate (GIF): make an animated GIF, on the timeline, with a model that can
    /// ([`Model::can_animate`]); its frames and how long each shows.
    pub animate: bool,
    pub frames: u32,
    pub frame_ms: u32,
    /// The selected layer is an animation and the document has no timeline (it was deleted):
    /// Advanced says so under Frames. Set as the panel is drawn.
    #[serde(skip)]
    untimed: bool,
}

impl Default for AiGenUi {
    fn default() -> Self {
        Self {
            mode: Mode::default(),
            task: EditTask::default(),
            remove_bg: remove_bg::RemoveBgUi::default(),
            upscale: upscale::UpscaleUi::default(),
            split: split::SplitUi::default(),
            create_task: CreateTask::default(),
            region: None,
            regions: regions::RegionsUi::default(),
            method: Method::default(),
            model: String::new(),
            mask_brush: false,
            img_source: None,
            img_strength: photocraft_engine::ai_cmds::DEFAULT_IMG2IMG_STRENGTH,
            edit_model: String::new(),
            edit_source: None,
            editing_ref: None,
            edit_quality: GenerationQuality::default(),
            prompt: String::new(),
            alpha: false,
            magic_prompt: true,
            seed: None,
            advanced: false,
            loras: Default::default(),
            last_seed: None,
            last_cost: None,
            floating: false,
            server_files: None,
            server_job: None,
            server_asked: f64::NEG_INFINITY,
            server_seq: 0,
            focused: true,
            enhance_job: None,
            before_enhance: None,
            enhanced_by: String::new(),
            style: String::new(),
            enhanced_style: String::new(),
            style_tab: 0,
            style_open: false,
            style_rect: None,
            batch: 1,
            animate: false,
            frames: 9,
            frame_ms: 200,
            untimed: false,
        }
    }
}

impl AiGenUi {
    /// Is the task in front Change?
    fn changing(&self) -> bool {
        self.mode == Mode::Edit && self.task == EditTask::Change
    }

    /// The model chosen for the task in front. Change has its own: it lists other models.
    fn chosen(&self) -> &str {
        if self.changing() { &self.edit_model } else { &self.model }
    }

    fn chosen_mut(&mut self) -> &mut String {
        if self.changing() { &mut self.edit_model } else { &mut self.model }
    }

    fn img_strength(&self) -> f64 {
        if self.img_strength.is_finite() { self.img_strength.clamp(0.0, 1.0) } else { photocraft_engine::ai_cmds::DEFAULT_IMG2IMG_STRENGTH }
    }

    /// The seed to ask for, within what `ai.generate` takes (48 bits).
    fn seed(&self) -> Option<u64> {
        self.seed.map(|s| s & SEED_MASK)
    }

    /// An animation is asked for: Animate (GIF) is ticked, the model can make one, and the task
    /// is a new picture or an edit.
    fn animating(&self, model: &Model, kind: GenerationMode) -> bool {
        self.animate && animates(model, kind)
    }

    /// The animation's frames and frame time, within what `ai.generate` takes.
    fn frames(&self) -> u32 {
        self.frames.clamp(photocraft_aigen::MIN_FRAMES, photocraft_aigen::MAX_FRAMES)
    }

    fn frame_ms(&self) -> u32 {
        self.frame_ms.clamp(photocraft_aigen::MIN_FRAME_MS, photocraft_aigen::MAX_FRAME_MS)
    }

    /// How many images to make, within what `ai.generate` takes.
    fn batch(&self) -> u32 {
        self.batch.clamp(1, photocraft_engine::ai_cmds::MAX_BATCH as u32)
    }
}

/// `model` offers Animate (GIF) for a generation of `kind`: a new picture, or an edit (which
/// animates the picture).
/// Does Advanced offer Magic Prompt for a generation of `kind` with `model`? Ideogram 4.6, for a
/// new picture or an edit: the generations its Magic Prompt LoRA rewrites.
fn magic_prompts(model: &Model, kind: GenerationMode) -> bool {
    model.family == Family::Ideogram46 && matches!(kind, GenerationMode::Txt2img | GenerationMode::ImgEdit)
}

fn animates(model: &Model, kind: GenerationMode) -> bool {
    model.can_animate() && matches!(kind, GenerationMode::Txt2img | GenerationMode::ImgEdit)
}

/// The seeds `ai.generate` renders with: 48 bits.
const SEED_MASK: u64 = 0xFFFF_FFFF_FFFF;

/// What `ai.generate` is asked for (its `mode`) with `model` chosen. The tab and the task say
/// what the user is doing; for a change, the model says how it can be done: an edit model is
/// shown the picture and told what to change, a model made for inpainting is given the selection
/// as its mask, and one that does both follows [`AiGenUi::method`]. With no model to ask
/// (`None`: none is set up for the task) a change is taken for an instruction.
fn technique(ui: &AiGenUi, model: Option<&Model>) -> GenerationMode {
    match (ui.mode, ui.task) {
        (Mode::Create, _) => GenerationMode::Txt2img,
        // Remove BG has no generation of its own: the panel never asks for one on that tab.
        (Mode::Edit, EditTask::Restyle | EditTask::RemoveBg | EditTask::Upscale | EditTask::Split) => GenerationMode::Img2img,
        (Mode::Edit, EditTask::Change) => {
            let fill = match model.map_or((true, false), |m| (m.can_edit(), m.can_inpaint())) {
                (true, true) => ui.method == Method::Fill,
                (edits, _) => !edits,
            };
            if fill { GenerationMode::Inpaint } else { GenerationMode::ImgEdit }
        }
    }
}

/// Can `model` change a picture both ways, so that [`AiGenUi::method`] is a choice?
fn both_ways(model: &Model) -> bool {
    model.can_edit() && model.can_inpaint()
}

fn tr(s: &str) -> &str {
    crate::i18n::t(s)
}

/// Menu ids handled here (live menu items): the panel's own commands. Window › AI Gen itself
/// ([`PANEL`]) is the panel registry's (`panels::registry`, the `aiGen` panel).
pub fn handles(id: &str) -> bool {
    matches!(id, LOAD_PROMPT | BATCH_MENU) || id == enhance::ENHANCE_MENU || id == enhance::RESTORE_MENU || id == styles::STYLE_MENU || id == upscale::MENU || id == split::MENU || id == remove_bg::MENU || id == fill::MENU
}

/// Whether the panel shows: in front in its group, or open in a flyout.
fn shown(app: &PhotocraftApp) -> bool {
    crate::panel_docking::is_front(app, ID)
}

/// Window › AI Gen: show the panel (its dock group, expanded, on its tab), or hide the group when
/// it is already showing. `{"show": bool}` sets it instead of toggling.
pub fn menu(app: &mut PhotocraftApp, id: &str, params: &Value) -> Option<Result<Value, String>> {
    if id == enhance::ENHANCE_MENU {
        let model = current_model(app).cloned();
        let kind = technique(&app.ui.ai_gen, model.as_ref());
        let again = params.get("again").and_then(Value::as_bool).unwrap_or(false);
        return Some(enhance::start(app, kind, model.as_ref().map(|m| m.id.as_str()), again));
    }
    if id == upscale::MENU {
        return Some(upscale::open_for_image(app));
    }
    if id == split::MENU {
        return Some(split::open(app));
    }
    if id == remove_bg::MENU {
        return Some(remove_bg::open(app));
    }
    if id == fill::MENU {
        return Some(fill::open(app));
    }
    if id == enhance::RESTORE_MENU {
        return Some(Ok(json!({"restored": enhance::restore(app)})));
    }
    if id == styles::STYLE_MENU {
        let style = params.get("style").map_or(Ok(""), |v| v.as_str().ok_or_else(|| "`style` must be a style id, or \"\" for none".to_string()));
        return Some(style.and_then(|id| styles::choose(app, id)).map(|s| json!({"style": s.map(|s| s.id)})));
    }
    if id == BATCH_MENU {
        let max = photocraft_engine::ai_cmds::MAX_BATCH as u64;
        let count = params.get("count").and_then(Value::as_u64).filter(|n| (1..=max).contains(n));
        return Some(count.ok_or_else(|| format!("`count` must be a whole number from 1 to {max}")).map(|n| {
            app.ui.ai_gen.batch = n as u32;
            json!({"count": n})
        }));
    }
    if id == LOAD_PROMPT {
        let layer = match params.get("layer") {
            Some(v) => v.as_u64().ok_or_else(|| "`layer` must be a layer id".to_string()),
            None => active_layer(app).ok_or_else(|| "no active layer".to_string()),
        };
        return Some(layer.map(|layer| json!({"loaded": load_prompt(app, layer)})));
    }
    None
}

/// Is `model` offered for a change (`changing`: the models that edit or inpaint), or for Create
/// and Restyle (those that generate from a prompt: all but the dedicated inpainting and edit
/// models)?
fn fits(model: &Model, changing: bool) -> bool {
    if changing { model.can_edit() || model.can_inpaint() } else { model.can_generate() }
}

/// The models offered for the task in front: the ticked ones of the kinds the settings show that
/// can run now ([`usable`]), cloud models first, each kind in the order the settings give it
/// ([`Settings::listed`]).
fn enabled_models(app: &PhotocraftApp) -> Vec<Model> {
    let changing = app.ui.ai_gen.changing();
    app.session.prefs().integrations.ai.listed().into_iter().filter(|m| fits(m, changing) && usable(app, m)).cloned().collect()
}

/// Where local models stand for the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Local {
    /// The Local AI setup is installing them now.
    Installing,
    /// Nothing says a ComfyUI is there: local AI is not set up, and none has answered.
    NotSetUp,
    Ready,
}

fn local_state(app: &PhotocraftApp) -> Local {
    if crate::ai_setup_ui::running(app) {
        Local::Installing
    } else if crate::ai_setup_ui::set_up(app) || app.ui.ai_gen.server_files.is_some() {
        Local::Ready
    } else {
        Local::NotSetUp
    }
}

/// Can `model` run now? A cloud model when its API key is there. A local one when local AI is
/// ready (not being installed; set up, or a ComfyUI answered) and its file is among the files
/// known to be there: the server's, once it has said, else those of the engine this app
/// installed (on disk, so known while it isn't running).
fn usable(app: &PhotocraftApp, model: &Model) -> bool {
    if app.session.ai.ready(model).is_err() {
        return false;
    }
    if !model.provider.is_local() {
        return true;
    }
    if local_state(app) != Local::Ready {
        return false;
    }
    match &app.ui.ai_gen.server_files {
        Some(files) => photocraft_aigen::detect::on_server(files, model),
        None => crate::ai_setup_ui::installed_files(app).is_none_or(|files| photocraft_aigen::detect::on_server(&files, model)),
    }
}

/// The server is asked again at most this often when the app gets the focus back (seconds).
const LOOK_AGAIN: f64 = 60.0;

/// Ask the ComfyUI in the settings which model files it has, without starting it: when the
/// panel is first shown, after a Local AI setup has ended, and when the app gets the focus back
/// (at most once a minute). In the background where the app has jobs; how it ends is
/// [`on_job_event`]'s, quietly (a ComfyUI that isn't running is not an error to report).
fn look_at_server(app: &mut PhotocraftApp, ctx: &egui::Context) {
    let now = ctx.input(|i| i.time);
    let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
    let regained = focused && !app.ui.ai_gen.focused;
    app.ui.ai_gen.focused = focused;
    let seq = app.session.ai_setup.seq();
    let s = &app.ui.ai_gen;
    let due = s.server_asked == f64::NEG_INFINITY || seq != s.server_seq || (regained && now - s.server_asked >= LOOK_AGAIN);
    if !due || s.server_job.is_some() || app.session.ai.transport.is_none() || crate::ai_setup_ui::running(app) {
        return;
    }
    (app.ui.ai_gen.server_asked, app.ui.ai_gen.server_seq) = (now, seq);
    let p = json!({"start": false});
    let started = if app.background_jobs {
        app.session.start("ai.comfyModels", p)
    } else {
        app.session.execute("ai.comfyModels", p).map(photocraft_engine::jobs::Started::Done)
    };
    match started {
        Ok(photocraft_engine::jobs::Started::Done(found)) => server_answered(app, &found),
        Ok(photocraft_engine::jobs::Started::Job(id)) => app.ui.ai_gen.server_job = Some(id.0),
        // Not running, or not there: what was learnt before stays (its files are still there).
        Err(_) => {}
    }
}

/// The models folders the engine reads changed: what the server listed before is out of date
/// (and the engine was stopped, so it can't be asked now). Until it answers again, the panel goes
/// by the files the setup knows are on disk, the new folders' among them, and asks the server
/// again the next time it looks.
pub(crate) fn server_files_changed(app: &mut PhotocraftApp) {
    app.ui.ai_gen.server_files = None;
    app.ui.ai_gen.server_asked = f64::NEG_INFINITY;
}

fn server_answered(app: &mut PhotocraftApp, found: &Value) {
    if let Some(files) = found.get("folders").and_then(|f| serde_json::from_value(f.clone()).ok()) {
        app.ui.ai_gen.server_files = Some(files);
    }
}

/// The end of a job: the panel's own look at the server is taken here, without a notice when it
/// failed. Returns whether it was that.
pub fn on_job_event(app: &mut PhotocraftApp, e: &photocraft_engine::jobs::JobEvent) -> bool {
    // The panel's prompt enhancement: its answer goes in the prompt box.
    if enhance::on_job_event(app, e) {
        return true;
    }
    // A Connect or Scan the Preferences dialog follows: the dialog says how it ended, on the page
    // (where a server that isn't running is not an error when nobody asked to connect).
    let followed = |f: &Map<String, Value>| f.get(JOB).and_then(|j| j.get("id")).and_then(Value::as_u64) == Some(e.id.0);
    if crate::prefs_ui::generative_ai_fields(app).is_some_and(|f| followed(&f.lock().unwrap_or_else(std::sync::PoisonError::into_inner))) {
        return true;
    }
    // ComfyUI started with the app: the status bar showed it starting, and says when it is ready.
    // A failure is told like any job's.
    if e.command == "ai.server.start"
        && let photocraft_engine::jobs::JobOutcome::Done(_) = &e.outcome
    {
        app.ui.status = tr("ComfyUI is ready").to_string();
        app.ui.status_error = false;
        return true;
    }
    if app.ui.ai_gen.server_job != Some(e.id.0) {
        return false;
    }
    app.ui.ai_gen.server_job = None;
    if let photocraft_engine::jobs::JobOutcome::Done(found) = &e.outcome {
        server_answered(app, found);
    }
    true
}

/// The headings of the panel's model list, each with the index of the model it stands above:
/// the cloud models, then the local ones (the order of [`Settings::listed`]). A kind with no
/// model offered has no heading.
fn model_headings(models: &[Model]) -> Vec<(usize, &'static str)> {
    let first = |local: bool| models.iter().position(|m| m.provider.is_local() == local);
    [(first(false), "Cloud API"), (first(true), "Local Models")].into_iter().filter_map(|(at, title)| Some((at?, tr_static(title)))).collect()
}

/// [`tr`] for a literal: the translation, or the literal itself.
fn tr_static(s: &'static str) -> &'static str {
    crate::i18n::t(s)
}

/// The model the panel would run: the one chosen for the task in front while it is still
/// offered, else [`fallback`].
fn current_model(app: &PhotocraftApp) -> Option<&Model> {
    // Create › Regions lists only the models that lay a scene out.
    if regions::in_front(app) {
        return regions::runnable(app);
    }
    let ui = &app.ui.ai_gen;
    let offered: Vec<&Model> = app.session.prefs().integrations.ai.listed().into_iter().filter(|m| fits(m, ui.changing()) && usable(app, m)).collect();
    offered.iter().copied().find(|m| m.id == ui.chosen()).or_else(|| fallback(offered, ui.changing()))
}

/// The model offered for the task in front when none chosen is: for Change Qwen Image 2.1, the
/// recommended edit model ([`photocraft_aigen::preferred_edit`]), else the first offered.
fn fallback<'a>(offered: impl IntoIterator<Item = &'a Model>, changing: bool) -> Option<&'a Model> {
    let mut offered = offered.into_iter();
    if changing { photocraft_aigen::preferred_edit(offered) } else { offered.next() }
}

/// The tabs across the top of the panel: equal shares of its width.
fn mode_tabs(ui: &mut egui::Ui, mode: &mut Mode, enabled: bool) {
    let t = Tokens::get(ui.ctx());
    let gap = 2.0;
    let count = Mode::ALL.len() as f32;
    let width = ((ui.available_width() - gap * (count - 1.0)) / count).max(40.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for m in Mode::ALL {
            let (rect, resp) = ui.allocate_exact_size(vec2(width, 24.0), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
            let on = *mode == m;
            if on {
                widgets::surface(ui, rect, t.hover, true);
                if !t.bevel {
                    ui.painter().rect_stroke(rect, t.radius_sm, egui::Stroke::new(1.0, t.field_border), egui::StrokeKind::Inside);
                }
            } else if enabled && resp.hovered() {
                ui.painter().rect_filled(rect, t.radius_sm, t.hover.gamma_multiply(0.6));
            }
            let color = if on { t.text } else { t.text_dim };
            let galley = ui.painter().layout_no_wrap(tr(m.label()).to_owned(), crate::theme::medium(11.5), color);
            ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
            if resp.on_hover_text(tr(m.tip())).clicked() {
                *mode = m;
            }
        }
    });
}

/// The size of the task names under Edit, and the smallest they shrink to in a narrow dock.
const TASK_TEXT: f32 = 11.5;
const TASK_TEXT_MIN: f32 = 9.5;

/// Edit's tasks, under the tabs: plain names, the one in front underlined, so the row reads as
/// part of the tab above it and not as a second set of tabs.
fn task_row(ui: &mut egui::Ui, task: &mut EditTask, enabled: bool) {
    let t = Tokens::get(ui.ctx());
    let layout = |size: f32| -> Vec<_> { EditTask::ALL.iter().map(|k| ui.painter().layout_no_wrap(tr(k.label()).to_owned(), crate::theme::medium(size), t.text)).collect() };
    let mut galleys = layout(TASK_TEXT);
    // The names' padding narrows to fit a narrow dock, then their size a little; past that the
    // row wraps.
    let gaps = 4.0 * (galleys.len().saturating_sub(1)) as f32;
    let width: f32 = galleys.iter().map(|g| g.size().x).sum();
    let fits = ui.available_width() - gaps - 2.0 * galleys.len() as f32;
    if width > fits && width > 0.0 {
        galleys = layout((TASK_TEXT * fits / width).floor().max(TASK_TEXT_MIN));
    }
    let text: f32 = galleys.iter().map(|g| g.size().x).sum();
    let pad = ((ui.available_width() - text - gaps - 1.0) / galleys.len().max(1) as f32).clamp(2.0, 16.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (k, galley) in EditTask::ALL.into_iter().zip(galleys) {
            let on = *task == k;
            let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + pad, 24.0), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
            let color = if on || (enabled && resp.hovered()) { t.text } else { t.text_dim };
            ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, color);
            if on {
                let (y, inset) = (rect.bottom() - 1.0, (pad / 2.0 - 2.0).max(1.0));
                ui.painter().line_segment([egui::pos2(rect.left() + inset, y), egui::pos2(rect.right() - inset, y)], egui::Stroke::new(2.0, t.accent));
            }
            if resp.on_hover_text(tr(k.tip())).clicked() {
                *task = k;
            }
        }
    });
}

/// Create's ways, under the tabs, as Edit's tasks are drawn. Regions lists only the models that
/// lay a scene out, so it is always there to choose. Returns whether Regions was clicked.
fn create_row(ui: &mut egui::Ui, task: &mut CreateTask, enabled: bool) -> bool {
    let t = Tokens::get(ui.ctx());
    let mut picked = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for k in CreateTask::ALL {
            let on = *task == k;
            let galley = ui.painter().layout_no_wrap(tr(k.label()).to_owned(), crate::theme::medium(11.5), t.text);
            let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 16.0, 24.0), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
            let color = if on || (enabled && resp.hovered()) { t.text } else { t.text_dim };
            ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, color);
            if on {
                let y = rect.bottom() - 1.0;
                ui.painter().line_segment([egui::pos2(rect.left() + 6.0, y), egui::pos2(rect.right() - 6.0, y)], egui::Stroke::new(2.0, t.accent));
            }
            let tip = match k {
                CreateTask::Prompt => tr("Generate the whole picture from one prompt"),
                CreateTask::Regions => tr("Lay the scene out in boxes: what goes where, and what is in front"),
            };
            if resp.on_hover_text(tip).clicked() && enabled {
                picked |= k == CreateTask::Regions;
                *task = k;
            }
        }
    });
    picked
}

/// The running generation, if any.
fn running(app: &PhotocraftApp) -> Option<JobInfo> {
    app.session.jobs().into_iter().find(|j| j.command == GENERATE || j.command == remove_bg::CMD || j.command == upscale::CMD || j.command == split::CMD)
}

/// Open Preferences on Generative AI › Manage Models with `model` selected for editing.
pub fn open_settings(app: &mut PhotocraftApp, model: &str) {
    let models = &app.session.prefs().integrations.ai.models;
    let index = models.iter().position(|m| m.id == model).unwrap_or(0);
    open_generative_ai(app, |f| {
        f.insert(SELECTED.into(), json!(index));
        f.insert(PAGE.into(), json!("models"));
        f.insert(FILTER.into(), json!(Filter::All.key()));
    });
}

/// Open Preferences on Generative AI, and `set` the page's own fields (the tab, the selection).
pub(crate) fn open_generative_ai(app: &mut PhotocraftApp, set: impl FnOnce(&mut Map<String, Value>)) {
    crate::prefs_ui::open_preferences(app, photocraft_engine::prefs::GENERATIVE_AI.0);
    if let Some(fields) = crate::prefs_ui::generative_ai_fields(app) {
        let mut fields = fields.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        // Which keys are saved, as of now (never the keys).
        prefs_opened(app, &mut fields);
        set(&mut fields);
    }
}

/// Open Preferences on Generative AI › API Keys: where the Local AI wizard's "Cloud models
/// only" leads.
pub fn open_api_keys(app: &mut PhotocraftApp) {
    open_generative_ai(app, |f| {
        f.insert(PAGE.into(), json!("keys"));
    });
}

/// Open Preferences on Generative AI › API Keys with `provider`'s key in front.
pub(crate) fn open_api_key(app: &mut PhotocraftApp, provider: Provider) {
    open_generative_ai(app, |f| {
        f.insert(PAGE.into(), json!("keys"));
        f.insert(KEY_FOCUS.into(), json!(provider.key()));
        f.insert(KEY_FOCUS_ONCE.into(), json!(true));
    });
}

/// Open Preferences on Generative AI › Prompt Enhancement.
pub fn open_prompt_enhancement(app: &mut PhotocraftApp) {
    open_generative_ai(app, |f| {
        f.insert(PAGE.into(), json!("enhance"));
    });
}

/// The line under Generate that leads to the Local AI wizard: the setup's progress while one
/// runs, else an offer until local AI is set up. `None` where there is nothing to set up (the
/// browser), or nothing left to.
fn setup_line(app: &PhotocraftApp) -> Option<String> {
    if let Some((_, line)) = crate::ai_setup_ui::progress_line(app) {
        return Some(format!("{line}. {}", tr("Local models appear here when it has finished.")));
    }
    (crate::ai_setup_ui::available(app) && !crate::ai_setup_ui::set_up(app)).then(|| tr("Local models need a one-time setup: Set Up Local AI…").to_string())
}

/// Where the panel's empty state leads.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lead {
    Progress,
    SetUp,
    Keys,
    Manage,
    Again,
    Myself,
}

/// The panel when no model can run for the task in front: why, and the way to one. While the
/// Local AI setup installs, that is what it says, with its progress. Centred in the `room` left
/// below the tabs (when the panel fills a height), with margins either side, and its buttons of
/// one width: side by side where they fit, else one above the other.
fn nothing_ready(app: &mut PhotocraftApp, ui: &mut egui::Ui, changing: bool, room: Option<f32>) {
    let t = Tokens::get(ui.ctx());
    let keys = Provider::ALL.into_iter().any(|p| !p.is_local() && !app.session.ai.key(p).is_empty());
    let local = local_state(app);
    let (title, hint) = match local {
        Local::Installing => {
            let progress = crate::ai_setup_ui::progress_line(app).map(|(_, line)| format!("{line}. ")).unwrap_or_default();
            let after = if keys {
                tr("Its models appear here when it has finished; none of the cloud models with a key does this task.")
            } else {
                tr("Its models appear here when it has finished. You can keep working meanwhile, or add an API key to use a cloud model now.")
            };
            (tr("Local AI is being set up.").to_string(), format!("{progress}{after}"))
        }
        Local::NotSetUp if !keys => (
            tr("No AI model is ready yet.").to_string(),
            tr("Set up local AI to run models on this PC, or add an API key to use cloud models.").to_string(),
        ),
        _ if changing => (
            tr("No model that changes a picture is ready.").to_string(),
            tr("A change needs a model that follows an instruction (Qwen Image 2.1, Ming Image, Qwen Image Edit, FLUX.2, or a cloud model with an API key) or one made for inpainting (FLUX.1 Fill, or Qwen Image with the InstantX ControlNet). Scan Server in the settings adds the ones your ComfyUI has.").to_string(),
        ),
        _ => (
            tr("No AI model is ready.").to_string(),
            tr("Local models need their files on your ComfyUI; cloud models need an API key. Tick the ones to offer here in Manage Models.").to_string(),
        ),
    };
    // The ways on, the first the one to take (drawn as the primary button where it is).
    let setup = crate::ai_setup_ui::available(app);
    let mut leads: Vec<(Lead, bool)> = match local {
        Local::Installing => [(Lead::Progress, true)].into_iter().chain((!keys).then_some((Lead::Keys, false))).collect(),
        Local::NotSetUp if !keys => setup.then_some((Lead::SetUp, true)).into_iter().chain([(Lead::Keys, !setup)]).collect(),
        _ => [(Lead::Manage, false)].into_iter().chain((setup && local == Local::NotSetUp).then_some((Lead::SetUp, false))).collect(),
    };
    // Last: the wizard from its first screen, whatever the last setup chose; or, before any
    // setup, the way to stop it being offered.
    if setup && local == Local::NotSetUp {
        leads.push((Lead::Myself, false));
    } else if setup && local != Local::Installing {
        leads.push((Lead::Again, false));
    }
    let label = |lead: Lead| match lead {
        Lead::Progress => tr("Show Progress"),
        Lead::SetUp => tr("Set Up Local AI…"),
        Lead::Keys => tr("Add an API Key…"),
        Lead::Manage => tr("Manage Models…"),
        Lead::Again => tr("Run Setup Wizard Again…"),
        Lead::Myself => tr("I'll Set It Up Myself"),
    };
    // Centred: as tall as it was last frame, so the space above it is known before it is drawn.
    let height_id = ui.scope_id().with("ai-gen-nothing-ready-height");
    let height = ui.ctx().data(|d| d.get_temp::<f32>(height_id)).unwrap_or(0.0);
    let above = room.map_or(16.0, |room| ((room - height) * 0.45).max(16.0));
    ui.add_space(above);
    let full = ui.available_rect_before_wrap();
    let width = (full.width() - 2.0 * NOTHING_READY_MARGIN).clamp(120.0, NOTHING_READY_WIDTH);
    let column = egui::Rect::from_min_size(egui::pos2(full.center().x - width / 2.0, full.top()), vec2(width, f32::INFINITY));
    let gap = 10.0;
    let mut clicked = None;
    let block = ui.scope_builder(egui::UiBuilder::new().max_rect(column).layout(egui::Layout::top_down(egui::Align::Center)), |ui| {
        ui.label(RichText::new(title).font(crate::theme::medium(14.0)).color(t.text));
        ui.add_space(6.0);
        ui.add(egui::Label::new(RichText::new(hint).color(t.text_dim).size(12.0)).wrap());
        ui.add_space(18.0);
        let labels: Vec<&str> = leads.iter().map(|(lead, _)| label(*lead)).collect();
        let button = widgets::button_width(ui, &labels).max(150.0).min(width);
        let row = leads.len() > 1 && button * leads.len() as f32 + gap * (leads.len() - 1) as f32 <= width;
        let mut draw = |ui: &mut egui::Ui, lead: Lead, primary: bool| {
            let r = if primary { widgets::primary_button(ui, label(lead), button) } else { widgets::secondary_button(ui, label(lead), button) };
            if r.clicked() {
                clicked = Some(lead);
            }
        };
        if row {
            let size = vec2(button * leads.len() as f32 + gap * (leads.len() - 1) as f32, 0.0);
            ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (lead, primary) in &leads {
                    draw(ui, *lead, *primary);
                }
            });
        } else {
            ui.spacing_mut().item_spacing.y = gap;
            for (lead, primary) in &leads {
                draw(ui, *lead, *primary);
            }
        }
    });
    let drawn = block.response.rect.height();
    if (drawn - height).abs() > 0.5 {
        ui.ctx().data_mut(|d| d.insert_temp(height_id, drawn));
        ui.ctx().request_repaint();
    }
    match clicked {
        Some(Lead::Progress) => crate::ai_setup_ui::show_progress(app),
        Some(Lead::SetUp) => crate::ai_setup_ui::open(app),
        Some(Lead::Again) => crate::ai_setup_ui::restart(app),
        Some(Lead::Myself) => crate::ai_setup_ui::set_up_myself(app),
        Some(Lead::Keys) => {
            open_api_keys(app);
        }
        Some(Lead::Manage) => {
            open_settings(app, "");
        }
        None => {}
    }
}

/// The empty state's widest text and buttons, and the least room either side of it.
const NOTHING_READY_WIDTH: f32 = 340.0;
const NOTHING_READY_MARGIN: f32 = 20.0;

/// Start a generation with the panel's model, prompt and options.
pub fn generate(app: &mut PhotocraftApp) -> Result<Value, String> {
    let Some(model) = current_model(app).cloned() else {
        if regions::in_front(app) {
            return Err(tr("The Regions model can't run yet: install it (or add its API key), or choose one that can.").to_string());
        }
        return Err(tr("No AI model is set up for this.").to_string());
    };
    let ui = &app.ui.ai_gen;
    let kind = technique(ui, Some(&model));
    let mut params = json!({"model": model.id, "prompt": ui.prompt, "mode": kind.key()});
    match kind {
        GenerationMode::Txt2img => {
            params["alpha"] = json!(ui.alpha);
            // The document's regions, laid out for the model.
            if regions::tab_open(app) {
                params["regions"] = json!(true);
            }
        }
        // A fill paints the selection afresh, at `ai.generate`'s default strength.
        GenerationMode::Inpaint => {}
        GenerationMode::Img2img => {
            params["strength"] = json!(ui.img_strength());
            // A source that is gone (its layer deleted, its document closed) is not asked for: the
            // engine then takes the one the panel shows instead.
            if let Some(source) = img_source(app) {
                params["source"] = json!(source);
            }
        }
        GenerationMode::ImgEdit => {
            params["quality"] = json!(ui.edit_quality.key());
            params["alpha"] = json!(ui.alpha);
            // The references are the document's own: `ai.generate` sends them when none are named.
            if let Some(source) = edit_source(app) {
                params["source"] = json!(source);
            }
        }
    }
    if let Some(seed) = ui.seed() {
        params["seed"] = json!(seed);
    }
    if let Some(list) = loras::param(app, &model) {
        params["loras"] = list;
    }
    if let Some(style) = styles::param(app) {
        params["style"] = json!(style);
    }
    // An animation is made one at a time: the batch menu is off for it.
    if ui.animating(&model, kind) {
        params["animate"] = json!(true);
        params["frames"] = json!(ui.frames());
        params["frameMs"] = json!(ui.frame_ms());
    } else if ui.batch() > 1 {
        params["count"] = json!(ui.batch());
    }
    // The prompt is the one Enhance wrote (typing in it makes it the user's again): the model's
    // own prompt writer leaves it as it is.
    if ui.before_enhance.is_some() {
        params["enhanced"] = json!(true);
    }
    if magic_prompts(&model, kind) {
        params["magicPrompt"] = json!(ui.magic_prompt);
    }
    let result = crate::jobs_ui::run(app, GENERATE, params)?;
    // Inline (no background jobs): the result is here already. A job reports through `finished`.
    if result.get("pending").is_none() {
        finished(app, &result);
    }
    Ok(result)
}

/// Preferences › Generative AI › Engine › "Also start it when PhotoCraft starts": start ComfyUI
/// in the background now (`ai.server.start`), its progress in the status bar, so the first local
/// generation doesn't wait for it. Only a ComfyUI this computer can start: one on another
/// computer, or one with no launch settings, is left alone.
pub fn start_engine_at_launch(app: &mut PhotocraftApp) {
    let ai = &app.session.prefs().integrations.ai;
    let launch = &ai.comfy_launch;
    let local = photocraft_aigen::comfy::base_url(&ai.comfy_url).is_ok_and(|base| photocraft_aigen::launch::port_of(&base).1);
    if !(ai.comfy_autostart && ai.comfy_start_with_app && local && !launch.python.trim().is_empty() && !launch.folder.trim().is_empty()) {
        return;
    }
    if let Err(e) = app.run("ai.server.start", json!({})) {
        log::warn!("couldn't start ComfyUI with the app: {e}");
    }
}

/// A background job that finished: [`finished`] when it is the panel's `ai.generate`.
pub(crate) fn landed(app: &mut PhotocraftApp, command: &str, result: &Value) {
    if command == "ai.generate" {
        finished(app, result);
    }
}

/// A generation ended with `result` (`ai.generate`'s): remember what it cost, and its seed.
pub fn finished(app: &mut PhotocraftApp, result: &Value) {
    app.ui.ai_gen.last_cost = result.get("cost").and_then(Value::as_f64).filter(|c| c.is_finite() && *c >= 0.0);
    app.ui.ai_gen.last_seed = result.get("seed").and_then(Value::as_u64).map(|s| s & SEED_MASK);
    // An animation is on the timeline: show it there, from its first frame.
    if result.get("frames").and_then(Value::as_u64).is_some_and(|n| n > 0) {
        let _ = crate::panel_docking::show_panel(app, "timeline", Some(true));
        crate::timeline_ui::stop(app);
        if let Err(e) = app.run("timeline.setFrame", json!({"frame": 0})) {
            crate::notices::error(app, format!("{}: {e}", tr("Timeline")));
        }
    }
    // A batch that ended early kept the images it made: say why the rest are missing.
    if let Some(why) = result.get("stopped").and_then(Value::as_str) {
        let made = result.get("layers").and_then(Value::as_array).map_or(0, Vec::len);
        crate::notices::error(app, format!("{}: {} {made} {}: {why}", tr("AI Generate"), tr("stopped after"), tr(if made == 1 { "image" } else { "images" })));
    }
    // A local model rendered: local AI works, and the offer to set it up has nothing to add.
    let model = result.get("model").and_then(Value::as_str).unwrap_or("");
    if app.session.prefs().integrations.ai.model(model).is_some_and(|m| !model.is_empty() && m.provider.is_local()) {
        app.ui.ai_setup.local_worked = true;
    }
}

/// The active layer of the document in front.
fn active_layer(app: &PhotocraftApp) -> Option<u64> {
    app.session.active().and_then(|d| d.active_layer).map(|id| id.0)
}

/// The prompt `layer` was generated with (`Layer::generation`), when it has one.
fn layer_prompt(app: &PhotocraftApp, layer: u64) -> Option<&str> {
    let d = app.session.active()?;
    let g = d.doc.layer(photocraft_doc::LayerId(layer))?.generation.as_ref()?;
    Some(g.prompt.as_str()).filter(|p| !p.trim().is_empty())
}

/// Put the prompt `layer` was generated with into the prompt box, in place of what is there,
/// and choose the model it was made with again (when it is still offered), with the LoRAs and
/// the style preset it was made with, and its seed ([`restore_seed`]). A layer laid out in regions brings them back
/// with the Regions tab; the other settings stay. `false`,
/// and nothing changes, for a layer that was not generated (or has no prompt) and while a
/// generation runs (the panel shows that one).
pub fn load_prompt(app: &mut PhotocraftApp, layer: u64) -> bool {
    if running(app).is_some() {
        return false;
    }
    let Some(prompt) = layer_prompt(app, layer).map(str::to_owned) else { return false };
    prompt_undo::replacing(app, |app| app.ui.ai_gen.prompt = prompt);
    // A layer laid out in regions brings them back, and the Regions tab with them.
    let laid_out = app
        .session
        .active()
        .and_then(|d| d.doc.layer(photocraft_doc::LayerId(layer)))
        .and_then(|l| l.generation.as_ref())
        .map(|g| g.regions.clone())
        .filter(|r| !r.is_empty());
    if let Some(laid_out) = laid_out {
        regions::restore(app, &laid_out);
    }
    // The model it was made with, when it is still offered: Change's own choice for a change
    // (a fill or an edit), the other one for a creation or a restyle.
    let made = app
        .session
        .active()
        .and_then(|d| d.doc.layer(photocraft_doc::LayerId(layer)))
        .and_then(|l| l.generation.as_ref())
        .map(|g| (g.mode, g.model.clone(), g.loras.clone(), g.style.clone()));
    if let Some((mode, model, lora_list, style)) = made {
        // Its style preset, as it was made: none, if it had none (or one this build doesn't know).
        app.ui.ai_gen.style = photocraft_aigen::style::find(&style).map(|s| s.id.to_string()).unwrap_or_default();
        let changing = matches!(mode, GenerationMode::Inpaint | GenerationMode::ImgEdit);
        let offered = app.session.prefs().integrations.ai.listed().into_iter().any(|m| m.id == model && fits(m, changing) && usable(app, m));
        if offered {
            // And the LoRAs it was made with, as it was made: none, if it had none.
            loras::restore(app, &model, &lora_list);
            *(if changing { &mut app.ui.ai_gen.edit_model } else { &mut app.ui.ai_gen.model }) = model;
        }
    }
    let seed = app.session.active().and_then(|d| d.doc.layer(photocraft_doc::LayerId(layer))).and_then(|l| l.generation.as_ref()).map(|g| g.seed & SEED_MASK);
    if let Some(seed) = seed {
        restore_seed(app, seed);
    }
    true
}

/// The seed a loaded layer was rendered with (discussion #42): it goes in the seed field when
/// Random is off (or the model fixes its seed), else it waits as the seed unticking Random starts
/// from, so an image first made with a random seed can still be made again.
fn restore_seed(app: &mut PhotocraftApp, seed: u64) {
    let fixed = current_model(app).is_some_and(|m| m.seed >= 0);
    let ui = &mut app.ui.ai_gen;
    ui.last_seed = Some(seed);
    if ui.seed.is_some() || fixed {
        ui.seed = Some(seed);
    }
}

/// The area a generation would fill, in pixels, and whether a selection (or a mask being
/// painted) scopes it: the selection's bounds, else the canvas. For a change: the selection's
/// bounds with the context around them, which is what the model renders.
fn target_size(app: &PhotocraftApp) -> Option<(u32, u32, bool)> {
    let d = app.session.active()?;
    let ui = &app.ui.ai_gen;
    match technique(ui, current_model(app)) {
        GenerationMode::Img2img => {
            // Where the redrawn picture lands: the selection, the layer's pixels, or the canvas.
            let plan = photocraft_engine::ai_cmds::img2img_plan(&app.session, img_source(app), None).ok()?;
            Some((plan.area.width(), plan.area.height(), d.doc.selection.is_some()))
        }
        GenerationMode::ImgEdit => {
            // What the model is sent: the selection with its context (asked for transparency: the
            // selection alone), the layer's pixels, or the canvas.
            let transparent = ui.alpha && current_model(app).is_some_and(Model::can_alpha);
            let context = if transparent { 0.0 } else { photocraft_engine::ai_cmds::change_context(&app.session) };
            let plan = photocraft_engine::ai_cmds::edit_plan(&app.session, edit_source(app), context, None).ok()?;
            Some((plan.area.width(), plan.area.height(), photocraft_engine::ai_cmds::inpaint_marked(&app.session)))
        }
        kind @ (GenerationMode::Txt2img | GenerationMode::Inpaint) => {
            let canvas = d.doc.bounds();
            Some(match d.doc.selection.as_ref() {
                Some(sel) => {
                    let mut b = sel.content_bounds().intersect(&canvas);
                    if kind == GenerationMode::Inpaint {
                        b = photocraft_engine::ai_cmds::inpaint_area(b, canvas, photocraft_engine::ai_cmds::auto_context(b));
                    }
                    (b.width(), b.height(), true)
                }
                None => (canvas.width(), canvas.height(), false),
            })
        }
    }
}

/// Load from layer's width: the icon, and `label` beside it when there is room.
fn load_button_width(ui: &egui::Ui, label: Option<&str>) -> f32 {
    match label {
        Some(l) => 8.0 + 16.0 + 6.0 + ui.painter().layout_no_wrap(l.to_string(), egui::FontId::proportional(12.0), egui::Color32::WHITE).size().x + 8.0,
        None => 26.0,
    }
}

/// The least the model menu keeps, beside the buttons of its row, before they lose their words.
const MODEL_MIN: f32 = 150.0;

/// Load from layer, beside the model: a button with a frame, the import icon and `label` (only
/// named, for screen readers and tests, without `words`: then the icon is centred).
fn load_button(ui: &mut egui::Ui, label: &str, words: bool) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let shown = words.then_some(label);
    let size = vec2(load_button_width(ui, shown), ui.spacing().interact_size.y.max(24.0));
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let on = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, on, label));
    let fill = if on && resp.hovered() { t.hover } else { t.field };
    ui.painter().rect_filled(rect, t.radius_sm, fill);
    ui.painter().rect_stroke(rect, t.radius_sm, egui::Stroke::new(1.0, t.field_border), egui::StrokeKind::Inside);
    let color = if on { t.text } else { t.text_faint };
    let icon = if shown.is_some() { egui::Rect::from_min_size(rect.left_center() + vec2(8.0, -8.0), vec2(16.0, 16.0)) } else { egui::Rect::from_center_size(rect.center(), vec2(16.0, 16.0)) };
    crate::ai_widgets::paint_icon(ui, icon, "import", 14.0, color);
    if let Some(label) = shown {
        ui.painter().text(icon.right_center() + vec2(6.0, 0.0), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(12.0), color);
    }
    resp
}
/// Height of the prompt box when the panel has no height of its own to fill.
const PROMPT_HEIGHT: f32 = 84.0;
/// Height of the scene box on the Regions tab: a few lines, the regions take the rest.
const SCENE_HEIGHT: f32 = 64.0;
/// The least the prompt box shrinks to in a short panel: two lines.
const MIN_PROMPT_HEIGHT: f32 = 40.0;
/// What the rows under the prompt need besides the notes: spacing and the action bar.
const BELOW_PROMPT: f32 = 6.0 + BAR_PAD + 32.0 + BAR_PAD + 3.0;
/// One of the panel's rows of controls (Edit's tasks, a picture to choose, the mask tools, the
/// Advanced heading and what it opens), with its spacing.
const ROW: f32 = 24.0 + 6.0;
/// The brush the mask tools start with when the session's is smaller: a mask is painted broadly.
const MASK_BRUSH_MIN: f32 = 40.0;
/// Size of the info line's text, and of the panel's other notes.
const NOTE_SIZE: f32 = 11.0;
/// The info line's icons, each in a square this wide.
const STATUS_ICON: f32 = 18.0;

/// The rows the Advanced section opens for a generation of `kind` with `model`: the seed (with,
/// for a new picture, the render size beside it), for a change by instruction also its quality,
/// the method when the model leaves that open, Magic Prompt for a model that offers it, and
/// Alpha Channel for a new picture or an edit.
fn advanced_rows(model: Option<&Model>, kind: GenerationMode) -> usize {
    let magic = usize::from(model.is_some_and(|m| magic_prompts(m, kind)));
    let workflow = usize::from(model.is_some_and(|m| m.provider.is_local()));
    magic
        + workflow
        + match kind {
            GenerationMode::Txt2img => 2,
            GenerationMode::Img2img => 1,
            GenerationMode::Inpaint => 1 + usize::from(model.is_some_and(both_ways)),
            GenerationMode::ImgEdit => 3 + usize::from(model.is_some_and(both_ways)),
        }
}

/// The rows Advanced gives Animate (GIF), for a model that makes animations: its box, and while
/// it is ticked the frames, interval and time.
fn animate_rows(ui: &AiGenUi, model: Option<&Model>, kind: GenerationMode) -> usize {
    if model.is_some_and(|m| animates(m, kind)) { 1 + usize::from(ui.animate) * (1 + usize::from(ui.untimed)) } else { 0 }
}

/// The rows above the prompt that depend on the task: Edit's tasks, the picture to change or
/// redraw, and the pictures an instruction may refer to (with a row to add one).
fn rows_above(ui: &AiGenUi, kind: GenerationMode, references: usize) -> usize {
    usize::from(ui.mode == Mode::Edit)
        + match kind {
            GenerationMode::Txt2img | GenerationMode::Inpaint => 0,
            GenerationMode::Img2img => 1,
            GenerationMode::ImgEdit => 1 + refs::rows(ui.editing_ref, references),
        }
}

/// The rows between the prompt and Generate: the mask tools of a change, the Advanced heading
/// and, open, its rows.
fn rows_below(ui: &AiGenUi, model: Option<&Model>, kind: GenerationMode) -> usize {
    usize::from(ui.changing()) + 1 + if ui.advanced { advanced_rows(model, kind) + animate_rows(ui, model, kind) + loras::rows(ui, model) } else { 0 }
}

/// The height the panel's content wants in the dock (`panel_docking`'s `dock_heights`): the
/// tabs, the model, a prompt box of three lines, Generate and two lines of notes, and the rows
/// the task in front adds.
pub fn wanted_height(app: &PhotocraftApp) -> f32 {
    let ui = &app.ui.ai_gen;
    let model = current_model(app);
    let kind = technique(ui, model);
    let rows = 30.0 + 30.0 + 56.0 + BELOW_PROMPT + 2.0 * (NOTE_SIZE + 6.0) + 12.0;
    // The line that leads to the Local AI wizard, while there is one (it may wrap).
    let setup = if setup_line(app).is_some() { 2.0 * (NOTE_SIZE + 4.0) } else { 0.0 };
    // Create's ways (Prompt | Regions), and the regions under the scene.
    let create = usize::from(ui.mode == Mode::Create) + regions::rows(app);
    rows + setup + (create + rows_above(ui, kind, refs::kept(&app.session).len()) + rows_below(ui, model, kind)) as f32 * ROW
}

/// Is the inpaint mask being painted with the panel's brush?
fn mask_brushing(app: &PhotocraftApp) -> bool {
    app.ui.ai_gen.mask_brush && photocraft_engine::ai_cmds::mask_painting(&app.session)
}

/// A Brush or Eraser stroke about to be painted (`paint.stroke` params): while the inpaint mask
/// is being painted with the panel's brush, the Brush paints it in (white) and the Eraser out
/// (black), whatever the foreground and background colours are.
pub fn mask_stroke(app: &PhotocraftApp, erase: bool, params: &mut Value) {
    if mask_brushing(app) {
        params["erase"] = json!(false);
        params["color"] = json!(if erase { "#000000" } else { "#ffffff" });
    }
}

/// Run a mask command for the panel; a failure is a notice.
fn mask_run(app: &mut PhotocraftApp, id: &str, params: Value) -> bool {
    match app.run(id, params) {
        Ok(_) => true,
        Err(e) => {
            crate::notices::error(app, format!("{}: {e}", tr("Inpaint mask")));
            false
        }
    }
}

/// The mask tools under the prompt of a change: how to mark what to change without
/// leaving the panel. Rectangle and ellipse are the marquee tools (drag on the canvas; Shift adds,
/// Alt takes away); the brush paints the mask as a tint over the picture (Quick Mask, started
/// empty), with the eraser to take away and − / + for its size; the bin clears it. Generate turns
/// a painted mask into the selection, which becomes the new layer's mask.
fn mask_bar(app: &mut PhotocraftApp, ui: &mut egui::Ui, busy: bool) {
    use crate::state::Tool;
    let t = Tokens::get(ui.ctx());
    let has_doc = app.session.active().is_some();
    let painting = mask_brushing(app);
    // A narrow panel keeps the brush size field but not its − and + (the field still takes the
    // wheel and typing), so nothing runs into the bin.
    let roomy = ui.available_width() >= 250.0;
    ui.add_enabled_ui(!busy && has_doc, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            // (tool, icon, tooltip, paints the mask)
            let tools = [
                (Tool::RectMarquee, "square-dashed", "Mark a rectangle to repaint: drag on the picture. Shift adds to it, Alt takes away", false),
                (Tool::EllipseMarquee, "circle-dashed", "Mark an ellipse to repaint: drag on the picture. Shift adds to it, Alt takes away", false),
                (Tool::Brush, "brush", "Paint what to repaint: it shows as a tint over the picture", true),
                (Tool::Eraser, "eraser", "Paint out what should stay", true),
            ];
            for (tool, icon, tip, paints) in tools {
                let on = app.ui.tool == tool && painting == paints;
                if !crate::ai_widgets::icon_button(ui, icon, 24.0, on, tr(tip)).clicked() {
                    continue;
                }
                // The brush works on the mask (Quick Mask, its tint over what is selected); the
                // marquees on the selection, which a painted mask becomes.
                if paints != photocraft_engine::ai_cmds::mask_painting(&app.session) && !mask_run(app, "ai.mask", json!({"paint": paints})) {
                    continue;
                }
                app.ui.ai_gen.mask_brush = paints;
                app.ui.tool = tool;
                if paints && app.session.tools.brush.size < MASK_BRUSH_MIN {
                    mask_run(app, "tools.setBrush", json!({"brush": {"size": MASK_BRUSH_MIN}}));
                }
            }
            ui.add_space(6.0);
            // The brush's size, for the two tools that paint.
            ui.add_enabled_ui(painting, |ui| {
                let size = app.session.tools.brush.size;
                let mut next = None;
                if roomy && crate::ai_widgets::icon_button(ui, "minus", 22.0, false, tr("Smaller brush")).clicked() {
                    next = Some(size / 1.25);
                }
                let mut v = size;
                if widgets::value_field(ui, &mut v, 1.0..=2000.0, "px", 58.0).on_hover_text(tr("Brush size")).changed() {
                    next = Some(v);
                }
                if roomy && crate::ai_widgets::icon_button(ui, "plus", 22.0, false, tr("Larger brush")).clicked() {
                    next = Some(size * 1.25);
                }
                if let Some(n) = next.filter(|n| n.is_finite()) {
                    mask_run(app, "tools.setBrush", json!({"brush": {"size": n.round().clamp(1.0, 2000.0)}}));
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let marked = photocraft_engine::ai_cmds::inpaint_marked(&app.session);
                let clear = ui.add_enabled_ui(marked, |ui| crate::ai_widgets::icon_button(ui, "trash", 24.0, false, tr("Clear the mask"))).inner;
                if clear.clicked() {
                    mask_run(app, "ai.mask", json!({"clear": true}));
                }
                // In a narrow panel the word gives way to the brush size rather than cover it.
                let word = ui.painter().layout_no_wrap(tr("Mask").to_string(), egui::FontId::proportional(NOTE_SIZE), t.text_faint).size().x;
                if !marked && ui.available_width() >= word + ui.spacing().item_spacing.x {
                    ui.label(RichText::new(tr("Mask")).color(t.text_faint).size(NOTE_SIZE));
                }
            });
        });
    });
}

/// The picture a restyle would redraw: the one chosen while it is still on offer, else the
/// engine's own default.
fn img_source(app: &PhotocraftApp) -> Option<SourceRef> {
    let offered = photocraft_engine::ai_cmds::img2img_sources(&app.session);
    app.ui.ai_gen.img_source.filter(|s| offered.iter().any(|(o, _)| o == s)).or_else(|| photocraft_engine::ai_cmds::default_img2img_source(&app.session))
}

/// The picture a change by instruction would change: the one chosen while it is still on offer, else the
/// engine's own default.
fn edit_source(app: &PhotocraftApp) -> Option<SourceRef> {
    let offered = photocraft_engine::ai_cmds::edit_sources(&app.session);
    app.ui.ai_gen.edit_source.filter(|s| offered.iter().any(|(o, _)| o == s)).or_else(|| photocraft_engine::ai_cmds::default_img2img_source(&app.session))
}

/// Width of the labels of the panel's labelled rows (Source, Image 2, Method, Frames), so their
/// fields line up.
const EDIT_LABEL: f32 = 54.0;

fn edit_label(ui: &mut egui::Ui, text: &str) {
    let t = Tokens::get(ui.ctx());
    ui.allocate_ui_with_layout(vec2(EDIT_LABEL, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        // The cell keeps its width whatever the label's.
        ui.set_min_width(EDIT_LABEL);
        ui.label(RichText::new(text).color(t.text_dim));
    });
}

/// Advanced's last row: a transparency checkerboard and the Use Alpha Channel box. The choice
/// is kept across models; one that can't return transparency ([`Model::can_alpha`]) shows it off
/// and ignores it.
fn alpha_row(app: &mut PhotocraftApp, ui: &mut egui::Ui, current: &Model, enabled: bool) {
    let can = current.can_alpha();
    ui.add_enabled_ui(enabled && can, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (rect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), egui::Sense::hover());
            paint_checkerboard(ui, rect);
            let mut on = app.ui.ai_gen.alpha && can;
            let resp = widgets::checkbox(ui, &mut on, tr("Use Alpha Channel"));
            if can {
                app.ui.ai_gen.alpha = on;
                resp.on_hover_text(tr("Ask the model for a transparent background"));
            } else {
                resp.on_disabled_hover_text(tr("This model can't generate a transparent background"));
            }
        });
    });
    ui.add_space(6.0);
}

/// Advanced's Magic Prompt box ([`magic_prompts`]): ticked, Ideogram's Magic Prompt LoRA rewrites
/// the prompt as the detailed caption the model was trained on. Until the model's settings name
/// the LoRA the box is off, and Set Up… opens them.
fn magic_row(app: &mut PhotocraftApp, ui: &mut egui::Ui, current: &Model, enabled: bool) {
    let ready = !current.enhancer.trim().is_empty();
    let mut set_up = false;
    ui.horizontal(|ui| {
        ui.add_enabled_ui(enabled && ready, |ui| {
            let mut on = app.ui.ai_gen.magic_prompt && ready;
            let resp = widgets::checkbox(ui, &mut on, tr("Magic Prompt"));
            if ready {
                app.ui.ai_gen.magic_prompt = on;
                resp.on_hover_text(tr(
                    "Rewrite the prompt as the detailed caption Ideogram 4.6 was trained on, with Ideogram's Magic Prompt LoRA. Short prompts give much better pictures; it adds a few seconds and may add details of its own. Untick it for exact wording and colour codes",
                ));
            } else {
                resp.on_disabled_hover_text(tr("Needs Ideogram's Magic Prompt LoRA, installed in this model's settings: Set Up…"));
            }
        });
        if !ready {
            set_up = ui.add_enabled_ui(enabled, |ui| widgets::secondary_button(ui, tr("Set Up…"), 70.0)).inner.clicked();
        }
    });
    if set_up {
        open_settings(app, &current.id);
    }
    ui.add_space(6.0);
}

/// The transparency checkerboard: three by three squares in two of the theme's greys, framed.
fn paint_checkerboard(ui: &egui::Ui, rect: egui::Rect) {
    let t = Tokens::get(ui.ctx());
    let (light, dark) = if ui.is_enabled() { (t.text_dim, t.field) } else { (t.text_faint, t.field) };
    let cell = rect.width() / 3.0;
    let painter = ui.painter();
    for row in 0..3 {
        for col in 0..3 {
            let min = rect.min + vec2(col as f32 * cell, row as f32 * cell);
            let color = if (row + col) % 2 == 0 { light } else { dark };
            painter.rect_filled(egui::Rect::from_min_size(min, vec2(cell, cell)), 0.0, color);
        }
    }
    painter.rect_stroke(rect, 1.0, egui::Stroke::new(1.0, t.field_border), egui::StrokeKind::Inside);
}

/// The selected layer is an animation, and nothing plays it: the document has no timeline.
fn untimed(app: &PhotocraftApp) -> bool {
    active_animation(app).is_some() && app.session.active().is_some_and(|d| d.doc.timeline.is_none())
}

/// The active layer's frames and rate, when it is a video layer (an animation).
fn active_animation(app: &PhotocraftApp) -> Option<(usize, f32)> {
    let d = app.session.active()?;
    let v = d.doc.layer(d.active_layer?)?.video.as_ref()?;
    Some((v.frames.len(), v.fps)).filter(|(n, fps)| *n > 1 && fps.is_finite() && *fps > 0.0)
}

/// Play: the timeline takes the animation's rate and length (what plays is what Export GIF
/// writes) and plays from its first frame, looping; the other video layers play at their own
/// rates. Stop stops at the frame shown.
/// The timeline takes the animation's rate and length, as Play and Save GIF want it; with no
/// timeline (it was deleted) one is made for it.
fn fit_timeline(app: &mut PhotocraftApp, frames: usize, fps: f32) -> Result<Value, String> {
    if app.session.active().is_some_and(|d| d.doc.timeline.is_some()) {
        app.run("timeline.setProps", json!({"fps": fps, "duration": frames, "workStart": 0, "workEnd": frames}))
    } else {
        app.run("timeline.create", json!({"fps": fps, "duration": frames}))
    }
}

/// Save GIF: the selected animation, at its rate and length, as one looping GIF wherever the
/// person picks (what Play shows, the Timeline panel's Export GIF… without opening it).
#[cfg(not(target_arch = "wasm32"))]
fn save_animation(app: &mut PhotocraftApp, frames: usize, fps: f32) {
    crate::timeline_ui::stop(app);
    if let Err(e) = fit_timeline(app, frames, fps).and_then(|_| crate::timeline_ui::save_gif(app)) {
        crate::notices::error(app, format!("{}: {e}", tr("Save GIF")));
    }
}

fn play_animation(app: &mut PhotocraftApp, ctx: &egui::Context, frames: usize, fps: f32, play: bool) {
    if !play {
        crate::timeline_ui::stop(app);
        return;
    }
    let ran = fit_timeline(app, frames, fps).and_then(|_| app.run("timeline.setFrame", json!({"frame": 0})));
    match ran {
        Ok(_) => {
            crate::timeline_ui::play(app, ctx.input(|i| i.time));
        }
        Err(e) => crate::notices::error(app, format!("{}: {e}", tr("Play"))),
    }
}

/// The frame counts and frame times Animate (GIF) offers.
const ANIMATION_FRAMES: [(u32, &str); 7] = [(2, "2"), (4, "4"), (6, "6"), (8, "8"), (9, "9"), (12, "12"), (16, "16")];
const ANIMATION_FRAME_MS: [(u32, &str); 7] =
    [(50, "50 ms"), (80, "80 ms"), (100, "100 ms"), (150, "150 ms"), (200, "200 ms"), (300, "300 ms"), (500, "500 ms")];

/// Advanced, for a model that makes animations: the Animate (GIF) box and, at the row's end when
/// the selected layer is an animation, Play / Stop and Save GIF for it.
fn animate_row(app: &mut PhotocraftApp, ui: &mut egui::Ui, enabled: bool) {
    ui.add_enabled_ui(enabled, |ui| {
        ui.horizontal(|ui| {
            let mut on = app.ui.ai_gen.animate;
            widgets::checkbox(ui, &mut on, tr("Animate (GIF)")).on_hover_text(tr(
                "Make a short animated GIF instead of a still: it becomes a video layer on the Timeline, to play, paint on and export (File > Export > Render Video, GIF). Say in the prompt what moves and that it loops",
            ));
            app.ui.ai_gen.animate = on;
            if let Some((frames, fps)) = active_animation(app) {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    // Right to left: Save GIF sits after Play.
                    #[cfg(not(target_arch = "wasm32"))]
                    if crate::ai_widgets::icon_button(ui, "download", 24.0, false, tr("Save the selected animation as a GIF…")).clicked() {
                        save_animation(app, frames, fps);
                    }
                    let playing = app.ui.timeline.playing();
                    let (icon, tip) = if playing { ("square", tr("Stop")) } else { ("play", tr("Play the selected animation on the canvas")) };
                    if crate::ai_widgets::icon_button(ui, icon, 24.0, playing, tip).clicked() {
                        play_animation(app, ui.ctx(), frames, fps, !playing);
                    }
                });
            }
        });
    });
    ui.add_space(6.0);
}

/// Which of the Frames row's labels fit beside its lists in `room` points: Time goes first, then
/// Interval, then Frames (each list and the time keep their tooltips). `label` is a label's
/// width, `time` the loop's time as shown.
fn frames_labels(room: f32, label: impl Fn(&str) -> f32, time: f32) -> [bool; 3] {
    const LISTS: f32 = FRAMES_LIST + INTERVAL_LIST;
    // The gaps between the three groups, and between a label and what it names.
    let need = |shown: [bool; 3]| {
        let labels: f32 = ["Frames", "Interval", "Time"].iter().zip(shown).filter(|(_, on)| *on).map(|(l, _)| label(l) + LABEL_GAP).sum();
        LISTS + time + 2.0 * GROUP_GAP + labels
    };
    [[true; 3], [true, true, false], [true, false, false], [false; 3]].into_iter().find(|shown| need(*shown) <= room).unwrap_or([false; 3])
}

const FRAMES_LIST: f32 = 48.0;
const INTERVAL_LIST: f32 = 76.0;
/// Between a label of the Frames row and its list; between the row's groups.
const LABEL_GAP: f32 = 4.0;
const GROUP_GAP: f32 = 12.0;

/// Advanced, while Animate (GIF) is ticked: Frames, Interval (how long each shows) and the Time
/// the loop plays, in one row; a narrow panel drops their labels ([`frames_labels`]). Under it, a
/// warning when nothing can play it.
fn frames_row(app: &mut PhotocraftApp, ui: &mut egui::Ui, enabled: bool) {
    ui.add_enabled_ui(enabled, |ui| {
        let t = Tokens::get(ui.ctx());
        let font = egui::TextStyle::Body.resolve(ui.style());
        let width_of = |text: &str| ui.painter().layout_no_wrap(text.to_string(), font.clone(), t.text_dim).size().x;
        let seconds = f64::from(app.ui.ai_gen.frames()) * f64::from(app.ui.ai_gen.frame_ms()) / 1000.0;
        let time = format!("{seconds:.1} s");
        let [frames_label, interval_label, time_label] = frames_labels(ui.available_width(), |l| width_of(tr(l)), width_of(&time));
        let frames_tip = tr("Frames: how many images the animation has");
        let interval_tip = tr("Interval: how long each frame shows");
        let time_tip = tr("Time: how long the loop plays");
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = LABEL_GAP;
            if frames_label {
                ui.label(RichText::new(tr("Frames")).color(t.text_dim)).on_hover_text(frames_tip);
            }
            let mut frames = app.ui.ai_gen.frames();
            // A count or time set elsewhere (the control channel) is offered as it is.
            let custom_frames = frames.to_string();
            let mut frame_options: Vec<(u32, &str)> = ANIMATION_FRAMES.to_vec();
            if !frame_options.iter().any(|(v, _)| *v == frames) {
                frame_options.push((frames, custom_frames.as_str()));
            }
            ui.horizontal(|ui| widgets::dropdown(ui, "ai-gen-frames", tr("Frames"), &mut frames, &frame_options, FRAMES_LIST)).response.on_hover_text(frames_tip);
            app.ui.ai_gen.frames = frames;
            ui.add_space(GROUP_GAP - LABEL_GAP);
            if interval_label {
                ui.label(RichText::new(tr("Interval")).color(t.text_dim)).on_hover_text(interval_tip);
            }
            let mut ms = app.ui.ai_gen.frame_ms();
            let custom = format!("{ms} ms");
            let mut options: Vec<(u32, &str)> = ANIMATION_FRAME_MS.to_vec();
            if !options.iter().any(|(v, _)| *v == ms) {
                options.push((ms, custom.as_str()));
            }
            ui.horizontal(|ui| widgets::dropdown(ui, "ai-gen-frame-ms", tr("Interval"), &mut ms, &options, INTERVAL_LIST)).response.on_hover_text(interval_tip);
            app.ui.ai_gen.frame_ms = ms;
            ui.add_space(GROUP_GAP - LABEL_GAP);
            if time_label {
                ui.label(RichText::new(tr("Time")).color(t.text_dim)).on_hover_text(time_tip);
            }
            ui.label(RichText::new(&time).color(t.text)).on_hover_text(time_tip);
        });
        // The timeline was deleted: the animations stay, but nothing plays them until there is one.
        if app.ui.ai_gen.untimed {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let (icon, _) = ui.allocate_exact_size(vec2(16.0, 16.0), egui::Sense::hover());
                crate::ai_widgets::paint_icon(ui, icon, "triangle-alert", 13.0, t.warning);
                ui.add(egui::Label::new(RichText::new(tr("No timeline, so nothing plays. Play makes one.")).color(t.text_dim).size(11.5)).truncate())
                    .on_hover_text(tr("Video layers need the document's timeline to play; deleting it (the Timeline panel's bin) stops them. Play, or the Timeline panel's Create Video Timeline, makes a new one that fits them"));
            });
        }
    });
    ui.add_space(6.0);
}

/// The heading of the Advanced section: a row that opens and closes it.
fn advanced_heading(ui: &mut egui::Ui, open: &mut bool) {
    let t = Tokens::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), egui::Sense::click());
    let color = if resp.hovered() { t.text } else { t.text_dim };
    let chevron = egui::Rect::from_min_size(rect.min, vec2(14.0, rect.height()));
    crate::ai_widgets::paint_icon(ui, chevron, if *open { "chevron-down" } else { "chevron-right" }, 12.0, color);
    let galley = ui.painter().layout_no_wrap(tr("Advanced").to_owned(), crate::theme::medium(11.5), color);
    ui.painter().galley(egui::pos2(rect.left() + 18.0, rect.center().y - galley.size().y / 2.0), galley, color);
    if resp.on_hover_text(tr("The settings few generations need: the seed, the render size of a new picture and, for a change, how the model is asked and how much it is shown")).clicked() {
        *open = !*open;
    }
}

/// The seed typed into the Advanced field: its digits, whatever else was typed or pasted with
/// them. None: no seed. More than a seed holds: `kept`, what was there.
fn typed_seed(text: &str, kept: Option<u64>) -> Option<u64> {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    if digits.is_empty() { None } else { digits.parse::<u64>().ok().filter(|s| *s <= SEED_MASK).or(kept) }
}

/// Width of Advanced's seed field: room for ten digits (a longer seed scrolls in it).
const SEED_FIELD: f32 = 96.0;
/// Width of Advanced's render size list.
const SIZE_LIST: f32 = 76.0;

/// A seed to start from when Random is unticked before any image has one: a new random one, of
/// at most nine digits so it shows whole in the field.
fn fresh_seed(ui: &egui::Ui) -> u64 {
    use std::hash::BuildHasher as _;
    let time = ui.ctx().input(|i| i.time);
    std::collections::hash_map::RandomState::new().hash_one(time.to_bits()) % 1_000_000_000
}

/// Advanced: the seed and, with `size` (a new picture), the model's render size beside it.
/// Random ticked asks for no seed: a new one each time. Unticked, the field's seed is used,
/// starting from the last image's, to change the prompt and nothing else. A model whose settings
/// fix its seed has the box off; a seed typed here still overrides it.
fn seed_row(app: &mut PhotocraftApp, ui: &mut egui::Ui, current: &Model, enabled: bool, size: bool) {
    let sizes = if size { render_sizes(current) } else { None };
    let mut resized = None;
    ui.add_enabled_ui(enabled, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let kept = app.ui.ai_gen.seed();
            let last = app.ui.ai_gen.last_seed;
            let fixed = current.seed >= 0;
            let was_random = kept.is_none() && !fixed;
            let mut random = was_random;
            let tip = if fixed {
                format!("{} {}. {}", tr("This model's settings fix its seed at"), current.seed, tr("Type a seed to use another for this panel."))
            } else if let Some(last) = last {
                format!("{} ({last}).", tr("A new seed each time. Untick to keep the last image's seed and change only the prompt"))
            } else {
                tr("A new seed each time. Untick to type a seed: the same seed, model, prompt and settings give the same image.").to_string()
            };
            let check = ui.add_enabled_ui(!fixed, |ui| widgets::checkbox(ui, &mut random, tr("Random"))).inner;
            if fixed {
                check.on_disabled_hover_text(&tip);
            } else {
                check.on_hover_text(&tip);
            }
            if random != was_random {
                app.ui.ai_gen.seed = if random { None } else { Some(last.unwrap_or_else(|| fresh_seed(ui))) };
            }
            let seed = app.ui.ai_gen.seed();
            let mut text = seed.map(|s| s.to_string()).unwrap_or_default();
            let hint = if fixed { current.seed.to_string() } else { last.map(|s| s.to_string()).unwrap_or_default() };
            let room = ui.available_width() - if sizes.is_some() { SIZE_LIST + 40.0 } else { 0.0 };
            let width = room.clamp(56.0, SEED_FIELD);
            let field = ui.add_enabled_ui(seed.is_some() || fixed, |ui| widgets::show_text(ui, "ai-gen-seed", width, widgets::plain("Seed", &mut text).placeholder(hint))).inner;
            if field.changed {
                // Emptied while Random is off, the seed stays until another is typed (the box
                // turns Random back on); for a model with a fixed seed, empty is its own.
                match typed_seed(&text, seed) {
                    Some(s) => app.ui.ai_gen.seed = Some(s),
                    None if fixed => app.ui.ai_gen.seed = None,
                    None => {}
                }
            }
            field.response.on_hover_text(tr("The seed: the number the image starts from. The same seed, model, prompt and settings give the same image"));
            if let Some(sizes) = sizes {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    resized = render_size_list(ui, current, sizes);
                    let t = Tokens::get(ui.ctx());
                    ui.label(RichText::new(tr("Size")).color(t.text_dim)).on_hover_text(tr(RENDER_SIZE_TIP));
                });
            }
        });
    });
    ui.add_space(6.0);
    if let Some(model) = resized
        && let Err(e) = save_render_size(app, &model)
    {
        crate::notices::error(app, format!("{}: {e}", tr("Size")));
    }
}

/// What Advanced › Size explains on hover.
const RENDER_SIZE_TIP: &str = "Render size: about how many megapixels the model renders at, in the selection's shape (the canvas's without one); the result is then fitted to it. Actual renders at the selection's own size. Larger is sharper and slower. It is the model's own setting (its Render size in Preferences › Generative AI)";

/// What Advanced › Size sets for a model: about how many megapixels it renders (local models
/// and OpenAI's), or one of the provider's named sizes (Gemini, Black Forest Labs, xAI).
#[derive(Clone, Copy)]
enum RenderSizes {
    Megapixels,
    Named(&'static [&'static str]),
}

/// The render sizes `model` can be set to; None for one with a single size (Muse Image 1).
fn render_sizes(model: &Model) -> Option<RenderSizes> {
    match model.provider {
        Provider::Comfy | Provider::Openai => Some(RenderSizes::Megapixels),
        Provider::Meta if model.is_muse_image_2() => Some(RenderSizes::Megapixels),
        Provider::Gemini | Provider::Bfl => Some(RenderSizes::Named(&["1K", "2K", "4K"])),
        // OpenRouter's OpenAI models take no size tier there.
        Provider::Openrouter if model.api_model.trim().starts_with("openai/") => None,
        Provider::Xai | Provider::Openrouter => Some(RenderSizes::Named(&["1K", "2K"])),
        Provider::Meta => None,
    }
}

/// The megapixels Advanced › Size offers; 0 renders at the selection's (or canvas's) own size.
/// A value set elsewhere (Preferences, the control channel) is offered as it is.
const RENDER_MEGAPIXELS: [f64; 8] = [0.0, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 8.0];

/// `mp` as Advanced › Size shows it: `1.5 MP`, at most two decimals.
fn megapixels_label(mp: f64) -> String {
    let text = format!("{mp:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    format!("{text} MP")
}

/// Advanced › Size's list: the model's render size. Returns the model with the size chosen, when
/// one was.
fn render_size_list(ui: &mut egui::Ui, current: &Model, sizes: RenderSizes) -> Option<Model> {
    let resp = ui.scope(|ui| match sizes {
        RenderSizes::Megapixels => {
            let current_mp = if current.megapixels.is_finite() { current.megapixels.max(0.0) } else { 0.0 };
            let mut values: Vec<f64> = RENDER_MEGAPIXELS.to_vec();
            if !values.iter().any(|v| (v - current_mp).abs() < 1e-6) {
                values.push(current_mp);
                values.sort_by(f64::total_cmp);
            }
            let labels: Vec<String> = values.iter().map(|&v| if v == 0.0 { tr("Actual").to_string() } else { megapixels_label(v) }).collect();
            let options: Vec<(f64, &str)> = values.iter().copied().zip(labels.iter().map(String::as_str)).collect();
            let mut mp = values.iter().copied().find(|v| (v - current_mp).abs() < 1e-6).unwrap_or(current_mp);
            widgets::dropdown_literal(ui, "ai-gen-render-size", tr("Size"), &mut mp, &options, SIZE_LIST).then(|| Model { megapixels: mp, ..current.clone() })
        }
        RenderSizes::Named(names) => {
            let mut size = current.image_size.trim().to_string();
            let kept = size.clone();
            let mut options: Vec<(String, &str)> = names.iter().map(|n| (n.to_string(), *n)).collect();
            if !names.contains(&kept.as_str()) {
                options.insert(0, (kept.clone(), kept.as_str()));
            }
            widgets::dropdown_literal(ui, "ai-gen-render-size", tr("Size"), &mut size, &options, SIZE_LIST).then(|| Model { image_size: size, ..current.clone() })
        }
    });
    resp.response.on_hover_text(tr(RENDER_SIZE_TIP));
    resp.inner
}

/// Saves `model`'s render size (its megapixels and image size) as the setting of the model with
/// its id, through `prefs.set`; the other models and settings stay as they are.
fn save_render_size(app: &mut PhotocraftApp, model: &Model) -> Result<(), String> {
    let mut models = app.session.prefs().integrations.ai.models.clone();
    let slot = models.iter_mut().find(|m| m.id == model.id).ok_or_else(|| format!("{}: {}", tr("No such model"), model.id))?;
    (slot.megapixels, slot.image_size) = (model.megapixels, model.image_size.clone());
    app.run("prefs.set", json!({"path": "integrations.ai.models", "value": models})).map(|_| ())
}

/// Advanced, for a change: how a model that both edits and inpaints is asked.
fn method_row(app: &mut PhotocraftApp, ui: &mut egui::Ui, enabled: bool) {
    ui.add_enabled_ui(enabled, |ui| {
        ui.horizontal(|ui| {
            edit_label(ui, tr("Method"));
            let options = [(Method::Instruct, tr("By instruction")), (Method::Fill, tr("Fill the selection"))];
            let mut method = app.ui.ai_gen.method;
            widgets::dropdown(ui, "ai-gen-method", tr("Method"), &mut method, &options, (ui.available_width() - 2.0).max(80.0));
            app.ui.ai_gen.method = method;
        })
        .response
        .on_hover_text(tr(
            "This model changes a picture both ways. By instruction: it is shown the picture and told what to change (\u{201c}make the jacket red\u{201d}). Fill the selection: the selection is its mask, and it paints what the prompt describes inside it",
        ));
    });
    ui.add_space(6.0);
}

/// Advanced, for a change by instruction: how much of a local model's schedule to run. A fill
/// asks nothing: it paints the selection afresh, and how much of the picture around the
/// selection the model is shown is fitted to it by `ai.generate`
/// ([`photocraft_engine::ai_cmds::auto_context`]).
fn quality_row(app: &mut PhotocraftApp, ui: &mut egui::Ui, current: &Model, enabled: bool) {
    let t = Tokens::get(ui.ctx());
    // A cloud model's quality is its own setting.
    let local = current.provider.is_local();
    ui.add_enabled_ui(enabled, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add_enabled_ui(local, |ui| {
                ui.label(RichText::new(tr("Quality")).color(t.text_dim));
                let mut quality = app.ui.ai_gen.edit_quality;
                let options = [(GenerationQuality::Draft, "Draft"), (GenerationQuality::Standard, "Standard"), (GenerationQuality::Detail, "Detail")];
                ui.horizontal(|ui| widgets::dropdown(ui, "ai-gen-quality", tr("Quality"), &mut quality, &options, 96.0))
                    .response
                    .on_hover_text(format!(
                        "{} {} · {} {} · {} {}",
                        tr("How many of the model's steps to run. Draft, to try an idea:"),
                        GenerationQuality::Draft.steps(current.steps),
                        tr("Standard, the model's own:"),
                        GenerationQuality::Standard.steps(current.steps),
                        tr("Detail, for hands and fine detail:"),
                        GenerationQuality::Detail.steps(current.steps),
                    ))
                    .on_disabled_hover_text(tr("A cloud model's quality is set in its settings"));
                if local {
                    app.ui.ai_gen.edit_quality = quality;
                }
            });
        });
    });
    ui.add_space(6.0);
}

/// The AI Gen panel, as the panel registry draws it: the prompt box takes the height the panel
/// has left (drag its group's edge and the prompt grows).
pub fn panel(app: &mut PhotocraftApp, ui: &mut egui::Ui) {
    // The dock may run the body once to measure it before the run that shows it: the panel's
    // widgets are plain egui ones, which would act on a click in both runs (a toggle opening and
    // closing again), so the measuring run takes no input.
    if craft::ui::runtime::measure::active(ui.ctx()) {
        ui.disable();
    }
    // The prompt box takes the height that is left. In a dock group too short even for a small
    // one (the tabs and a task's rows need more than the group's compact height) the panel
    // scrolls, so Generate can always be reached.
    let room = ui.available_height();
    egui::ScrollArea::vertical().id_salt("ai-gen-panel").auto_shrink([false, false]).show(ui, |ui| panel_body(app, ui, Some(room).filter(|r| r.is_finite())));
}

/// The row under the tabs: the model, Enhance prompt, Load from layer and the shortcut to the
/// model's settings. `chosen` is the model chosen, kept for the task in front (Load from layer may
/// choose another). Returns what Enhance was pressed for, to act on once the task is known.
fn model_row(app: &mut PhotocraftApp, ui: &mut egui::Ui, models: &[Model], chosen: &mut String, width: f32, busy: bool) -> Option<enhance::Pressed> {
    // Model, Enhance prompt, Load from layer, and the shortcut to the model's settings.
    let mut settings = false;
    let mut load = false;
    // Load from layer: what the selected layer was generated with. In a narrow panel the buttons
    // lose their words (Load's first), so the model keeps room for its name.
    let source_layer = active_layer(app).filter(|l| layer_prompt(app, *l).is_some());
    let load_label = tr("Load from layer");
    let spacing = ui.spacing().item_spacing.x;
    let fixed = 24.0 + 3.0 * spacing;
    let (load_full, enhance_full) = (load_button_width(ui, Some(load_label)), enhance::button_width(ui, true));
    let (load_words, enhance_words) = match width - fixed - MODEL_MIN {
        room if room >= load_full + enhance_full => (true, true),
        room if room >= load_button_width(ui, None) + enhance_full => (false, true),
        _ => (false, false),
    };
    let load_w = load_button_width(ui, load_words.then_some(load_label));
    let enhance_w = enhance::button_width(ui, enhance_words);
    let mut enhance_pressed = None;
    // Regions lists the models that lay a scene out, ready or not: one that can't run yet says so
    // (choosing it shows the way to it), and only a model picked here becomes Create's choice.
    let laying_out = regions::in_front(app);
    let picked_before = chosen.clone();
    let names: Vec<String> = models
        .iter()
        .map(|m| match () {
            _ if !laying_out || usable(app, m) => m.name.clone(),
            _ if !m.provider.is_local() => format!("{} \u{b7} {}", m.name, tr("needs an API key")),
            _ => format!("{} \u{b7} {}", m.name, tr("not installed")),
        })
        .collect();
    ui.horizontal(|ui| {
        let options: Vec<(String, &str)> = models.iter().zip(&names).map(|(m, name)| (m.id.clone(), name.as_str())).collect();
        let headings = model_headings(models);
        let model_w = (width - fixed - load_w - enhance_w).max(80.0);
        let picker = ui.add_enabled_ui(!busy, |ui| {
            // The menu's width is only its least: a name is cut short against the room the menu
            // is in. Held to its share, a long name ends in "…" instead of pushing Load from
            // layer, the gear and (the panel laid out that much wider) Generate out of view (#7).
            ui.set_max_width(model_w);
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            widgets::dropdown_sectioned_search(ui, "ai-gen-model", tr("Model"), chosen, &options, &headings, model_w);
        });
        // The wheel over the closed Model box does nothing: the panel and the dock column under it
        // stay where they are. The panel's scroll area reads egui's wheel after its contents, so
        // clearing it here keeps it still; the shield takes the dock column's share.
        widgets::wheel_shield(ui, picker.response.rect);
        if ui.rect_contains_pointer(picker.response.rect) {
            ui.input_mut(|i| i.smooth_scroll_delta = egui::Vec2::ZERO);
        }
        enhance_pressed = enhance::button(app, ui, enhance_words, busy);
        let tip = if source_layer.is_some() {
            "Load the prompt, model and seed the selected layer was generated with (and its regions)"
        } else {
            "Load from layer: select a layer made with AI Gen"
        };
        load = ui.add_enabled_ui(!busy && source_layer.is_some(), |ui| load_button(ui, load_label, load_words)).inner.on_hover_text(tr(tip)).clicked();
        settings = crate::ai_widgets::icon_button(ui, "settings", 24.0, false, tr("Model settings…")).clicked();
    });
    if !laying_out || *chosen != picked_before {
        app.ui.ai_gen.chosen_mut().clone_from(chosen);
    }
    if settings {
        open_settings(app, chosen);
    }
    if let Some(layer) = source_layer.filter(|_| load) {
        load_prompt(app, layer);
        prompt_undo::focus_after(app);
        if let Some(model) = models.iter().find(|m| m.id == app.ui.ai_gen.chosen()) {
            chosen.clone_from(&model.id);
        }
    }
    enhance_pressed
}

/// The models the model row lists for the task in front, and the one it shows chosen.
/// Create › Regions lists the models that lay a scene out, ready or not (never none: MOSS Image
/// is suggested), and picks MOSS Image, else the first that can run ([`regions::pick`]). Else a
/// model removed or disabled since it was chosen (or none chosen yet) falls back to the first
/// one, or for Change to Qwen Image 2.1. Change keeps its own choice: it lists other models.
fn offered_models(app: &PhotocraftApp, changing: bool) -> (Vec<Model>, String) {
    if regions::in_front(app) {
        let models = regions::models(app);
        let chosen = regions::pick(app, &models.iter().collect::<Vec<_>>()).map(|m| m.id.clone()).unwrap_or_default();
        return (models, chosen);
    }
    let models = enabled_models(app);
    let chosen = app.ui.ai_gen.chosen();
    let chosen = if models.iter().any(|m| m.id == chosen) { chosen.to_string() } else { fallback(&models, changing).map(|m| m.id.clone()).unwrap_or_default() };
    (models, chosen)
}

/// [`panel`]'s content; `room` is the height it has to fill, when it fills one.
fn panel_body(app: &mut PhotocraftApp, ui: &mut egui::Ui, room: Option<f32>) {
    let t = Tokens::get(ui.ctx());
    let top = ui.cursor().top();
    // Which local models can run is the server's to say.
    look_at_server(app, ui.ctx());
    let job = running(app);
    let busy = job.is_some();
    // A prompt being enhanced is veiled, and nothing runs until it is back.
    let enhancing = enhance::running(app);
    // What the user is there to do. A running generation keeps the tab and task it was started on.
    let mut mode = app.ui.ai_gen.mode;
    mode_tabs(ui, &mut mode, !busy);
    app.ui.ai_gen.mode = mode;
    ui.add_space(6.0);
    if mode == Mode::Edit {
        let mut task = app.ui.ai_gen.task;
        task_row(ui, &mut task, !busy);
        app.ui.ai_gen.task = task;
        ui.add_space(6.0);
    } else {
        let mut task = app.ui.ai_gen.create_task;
        let picked = create_row(ui, &mut task, !busy);
        app.ui.ai_gen.create_task = task;
        if picked {
            regions::arm(app);
        }
        ui.add_space(6.0);
    }
    regions::follow(app);
    remove_bg::follow(app);
    let changing = app.ui.ai_gen.changing();
    // The panel's brush paints the mask only while the mask is there to paint.
    if !photocraft_engine::ai_cmds::mask_painting(&app.session) {
        app.ui.ai_gen.mask_brush = false;
    }
    // Remove BG takes no prompt and no image model: it has a body of its own.
    if remove_bg::tab_open(app) {
        let left = room.map(|r| r - (ui.cursor().top() - top));
        remove_bg::body(app, ui, job.as_ref(), left);
        return;
    }
    if upscale::tab_open(app) {
        let left = room.map(|r| r - (ui.cursor().top() - top));
        upscale::body(app, ui, job.as_ref(), left);
        return;
    }
    if split::tab_open(app) {
        let left = room.map(|r| r - (ui.cursor().top() - top));
        split::body(app, ui, job.as_ref(), left);
        return;
    }
    let laying_out_tab = regions::in_front(app);
    let (models, mut chosen) = offered_models(app, changing);
    if models.is_empty() {
        let left = room.map(|r| r - (ui.cursor().top() - top));
        nothing_ready(app, ui, changing, left);
        return;
    }
    let width = ui.available_width();

    prompt_undo::follow(app, ui);
    let enhance_pressed = model_row(app, ui, &models, &mut chosen, width, busy);
    ui.add_space(6.0);
    let current = models.iter().find(|m| m.id == chosen).cloned().unwrap_or_default();
    // What the model is asked for: the task says what the user is doing, the model how.
    let kind = technique(&app.ui.ai_gen, Some(&current));
    let (inpaint, img2img, edit) = (kind == GenerationMode::Inpaint, kind == GenerationMode::Img2img, kind == GenerationMode::ImgEdit);
    if let Some(pressed) = enhance_pressed {
        enhance::act(app, pressed, kind, &current.id);
    }
    // A Regions model that can't run yet: the way to it, in the room under the model's row.
    if laying_out_tab && regions::runnable(app).is_none() {
        let left = room.map(|r| r - (ui.cursor().top() - top));
        regions::install_card(app, ui, &current, left);
        return;
    }
    // A restyle: the picture to redraw. A change by instruction: the picture to change.
    if img2img || edit {
        let offered = if edit { photocraft_engine::ai_cmds::edit_sources(&app.session) } else { photocraft_engine::ai_cmds::img2img_sources(&app.session) };
        ui.add_enabled_ui(!busy && !offered.is_empty(), |ui| {
            ui.horizontal(|ui| {
                // A long layer name (a generated layer is named after its prompt) is cut short:
                // grown to fit, the dropdown would push Generate out of a narrow panel.
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                edit_label(ui, tr("Source"));
                let left = (ui.available_width() - 2.0).max(80.0);
                match if edit { edit_source(app) } else { img_source(app) } {
                    Some(mut source) => {
                        let options: Vec<(SourceRef, &str)> = offered.iter().map(|(s, name)| (*s, name.as_str())).collect();
                        widgets::dropdown(ui, "ai-gen-source", tr("Source"), &mut source, &options, left);
                        if edit {
                            app.ui.ai_gen.edit_source = Some(source);
                        } else {
                            app.ui.ai_gen.img_source = Some(source);
                        }
                    }
                    None => {
                        ui.label(RichText::new(tr("No layer with pixels, no other document")).color(t.text_faint));
                    }
                }
            })
            .response
            .on_hover_text(tr(if edit {
                "The picture to change (image 1 to the model): a layer, this document with all its layers, or another open document. With a selection, only the part of it around the selection is sent to the model, and the result is masked by the selection: the rest of the picture stays untouched and keeps its resolution"
            } else {
                "The picture to redraw. A layer of this document is redrawn where it is (in the selection, when there is one); another open document is fitted to the selection or the canvas"
            }));
        });
        ui.add_space(6.0);
    }
    if edit {
        refs::chips(app, ui, busy, current.max_references());
    }

    // What goes under Generate, worked out first: the prompt box takes the height that is left,
    // so it has to know how tall the notes are (a reason Generate is off can be several lines).
    let why = generate_blocked(app, &current);
    // A prompt enhanced for another style than the one chosen; else a batch of one seed.
    let mismatch = enhance::style_mismatch(app);
    let alike = mismatch.clone().or_else(|| batch_warning(app, &current));
    let note = match (&job, &why, &alike) {
        (Some(job), _, _) => Some(if job.message.is_empty() { job.label.clone() } else { job.message.clone() }),
        (None, Some(why), _) => Some(why.clone()),
        (None, None, Some(alike)) => Some(alike.clone()),
        (None, None, None) => target_size(app).map(|(w, h, selection)| {
            let given = inpaint || img2img || edit;
            let (rw, rh) = if given { photocraft_aigen::source_size(&current, w, h) } else { render_size(&current, w, h) };
            // An edit of a picture of this document is shown the selection's surroundings, too.
            let here = app.session.active().map(|d| d.doc.id.0);
            let around = edit && !matches!(edit_source(app), Some(SourceRef::Document(id)) if Some(id) != here);
            let area = match (inpaint || around, img2img || edit, selection) {
                (true, _, true) => tr("Selection and context"),
                (_, _, true) => tr("Selection"),
                (_, true, false) => tr("Area"),
                (_, false, false) => tr("Canvas"),
            };
            let ai = &app.ui.ai_gen;
            // An animation's frames share one sheet: each is smaller than a still would be.
            if ai.animating(&current, kind) {
                let (fw, fh) = photocraft_aigen::cloud::gif_frame_size(&current, w, h, ai.frames());
                format!("{area} {w} × {h} px → {} × {fw} × {fh} px", ai.frames())
            // These are asked for a shape and a size tier, not for pixels.
            } else if matches!(current.provider, Provider::Gemini | Provider::Xai | Provider::Bfl | Provider::Openrouter) && !given {
                // OpenRouter's OpenAI models are asked for a shape alone.
                match render_sizes(&current) {
                    Some(_) => format!("{area} {w} × {h} px → {rw}:{rh}, {}", current.image_size),
                    None => format!("{area} {w} × {h} px → {rw}:{rh}"),
                }
            } else {
                format!("{area} {w} × {h} px → {rw} × {rh} px")
            }
        }),
    };
    let price = match current.provider {
        Provider::Openai => Some(price_note(app, &current)),
        Provider::Xai | Provider::Meta | Provider::Bfl | Provider::Openrouter => reported_price_note(app, &current),
        Provider::Gemini if current.is_nano_banana_3() => Some(nano_banana_3_price_note(app, &current)),
        Provider::Comfy | Provider::Gemini => None,
    };
    let setup = setup_line(app);
    let status = Status {
        tone: match (&job, &why, &alike) {
            (None, Some(_), _) => Tone::Act,
            (None, None, Some(_)) => Tone::Warning,
            _ => Tone::Plain,
        },
        text: note.unwrap_or_default(),
        cost: (!current.provider.is_local()).then(|| cost_tip(&current, price)),
        enhanced: enhance::enhanced_by(app).filter(|_| enhancing.is_none()),
        again: mismatch.is_some() && job.is_none() && why.is_none() && enhance::blocked(app).is_none(),
    };
    let line_gap = ui.spacing().item_spacing.y;
    let notes_height: f32 = setup.iter().map(|text| ui.painter().layout(text.clone(), egui::FontId::proportional(NOTE_SIZE), t.text_faint, width).size().y + line_gap).sum::<f32>()
        + status.height(ui, width)
        + line_gap;

    // Prompt. ⌘/Ctrl+Return generates. Laying out regions, it is the scene, a box of a few lines
    // with the regions under it.
    let laying_out = regions::tab_open(app);
    // FIBO 2's open model was trained on captions that place things in words, not boxes: it
    // follows a layout roughly. Said before the scene, so nobody expects MOSS Image's precision.
    if laying_out && current.layout() == Some(photocraft_aigen::LayoutFormat::Fibo) {
        ui.horizontal_top(|ui| {
            let (icon, _) = ui.allocate_exact_size(vec2(16.0, 16.0), egui::Sense::hover());
            crate::ai_widgets::paint_icon(ui, icon, "triangle-alert", 13.0, t.warning);
            let note = "Regions are experimental with FIBO 2: it places them roughly and may not follow the boxes exactly.";
            ui.add(egui::Label::new(RichText::new(tr(note)).color(t.text_dim).size(11.5)).wrap());
        });
        ui.add_space(2.0);
    }
    if laying_out {
        ui.label(RichText::new(tr("Scene")).color(t.text_dim).size(11.5));
    }
    let mut submit = false;
    let mut typed = false;
    let mut prompt_rect = egui::Rect::NOTHING;
    // A narrow panel gives the option beside Generate a row of its own, when that leaves the
    // prompt box its least height.
    // Only a restyle has an option beside Generate (its strength): Alpha Channel is in Advanced.
    let mut option_row = width < WIDE_BUTTON_ROW && kind == GenerationMode::Img2img;
    let takes_focus = prompt_undo::take_focus(app, !busy && enhancing.is_none() && app.ui.ai_gen.enhance_job.is_none());
    ui.add_enabled_ui(!busy && enhancing.is_none(), |ui| {
        let below = BELOW_PROMPT + rows_below(&app.ui.ai_gen, Some(&current), kind) as f32 * (ROW + line_gap);
        let left = room.map(|room| room - (ui.cursor().top() - top) - below - notes_height);
        option_row &= left.is_none_or(|left| left - (ROW + line_gap) >= MIN_PROMPT_HEIGHT);
        let height = match left {
            _ if laying_out => SCENE_HEIGHT,
            Some(left) => (left - if option_row { ROW + line_gap } else { 0.0 }).clamp(MIN_PROMPT_HEIGHT, 1200.0),
            None => PROMPT_HEIGHT,
        };
        // The box fills the room `height` leaves it from the start, so it doesn't jump as the prompt
        // grows; a longer prompt scrolls inside it instead of pushing Generate away. Its text starts
        // at the top (craft-libs' `layershop` patch: the framework centred a multi-line field's text).
        // An instruction calls its references `@Name`: typing `@` offers the names.
        // (Its rows are laid out on whole points: a fraction left out would add up over a tall box.)
        let line = ui.text_style_height(&egui::TextStyle::Body).ceil().max(1.0);
        // The field adds its padding to its lines: a little is kept for it, so the box never runs past `height`.
        let most = ((height - 16.0) / line).floor().max(2.0) as usize;
        let names: Vec<String> = if edit { refs::kept(&app.session).into_iter().map(|r| r.name).filter(|n| !n.is_empty()).collect() } else { Vec::new() };
        let hint = tr(match kind {
            GenerationMode::Inpaint => "Describe what to paint in the selection…",
            GenerationMode::Img2img => "Describe what the picture should become…",
            GenerationMode::ImgEdit if !names.is_empty() => "Say what to change, calling a reference by name: \u{201c}@Luna sits on the bench\u{201d}…",
            GenerationMode::ImgEdit => "Say what to change: \u{201c}make the jacket red leather\u{201d}…",
            GenerationMode::Txt2img if laying_out => "Describe the whole scene: the setting, the light, the style…",
            GenerationMode::Txt2img => "Describe what to generate…",
        });
        // Ctrl+Enter generates; Enter starts a new line.
        let mut field = widgets::plain("Prompt", &mut app.ui.ai_gen.prompt).placeholder(hint).lines(most).max_lines(most).submits();
        if !names.is_empty() {
            field = field.complete(refs::Names(names));
        }
        if takes_focus {
            field = field.request_focus(craft::ui::runtime::focus::FocusRequest::Take);
        }
        let shown = widgets::show_text(ui, "ai-gen-prompt", width, field);
        app.ui.ai_prompt.drawn(shown.response.id);
        typed = shown.changed;
        submit = shown.submitted;
        prompt_rect = shown.response.rect;
    });
    enhance::after_prompt(app, ui, prompt_rect, enhancing.as_ref(), typed);
    // The scene of the selected layer made with regions is kept in it as it is typed.
    if laying_out && typed {
        regions::keep_scene(app);
    }
    ui.add_space(6.0);

    // Create › Regions: the boxes the scene is laid out in.
    if laying_out {
        regions::section(app, ui, busy, &current.id);
        ui.add_space(6.0);
    }

    // A change: what to change, marked from here.
    if changing {
        mask_bar(app, ui, busy);
        ui.add_space(6.0);
    }

    // What few generations need.
    advanced_section(app, ui, &current, kind, busy);

    // A narrow panel's restyle: its strength on a row of its own, above the notes.
    let option_row = option_row && job.is_none();
    if option_row {
        ui.horizontal(|ui| option_of(app, ui, kind, &current));
        ui.add_space(6.0);
    }
    // The way into the Local AI wizard: its progress while it runs, an offer until it has.
    if let Some(text) = setup {
        let line = ui.add(egui::Label::new(RichText::new(text).color(t.accent).size(NOTE_SIZE)).wrap().sense(egui::Sense::click()));
        let tip = tr("Installs ComfyUI and the recommended models for you: no Python, no terminal. Also File › Set Up Local AI…");
        if line.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            crate::ai_setup_ui::open(app);
        }
    }
    // What will be rendered, how a generation goes or why it can't: the text over the buttons.
    match info_line(ui, &status) {
        Some(StatusClick::Restore) => {
            enhance::restore(app);
            prompt_undo::focus_after(app);
        }
        Some(StatusClick::Again) => enhance::act(app, enhance::Pressed::Again, kind, &current.id),
        None => {}
    }
    // At the foot, a section of its own: Style, and the batch menu with Generate.
    let rows = ButtonRow { kind, width, option_row, generate: why.is_none() && enhancing.is_none() };
    let clicked = button_row(app, ui, job.as_ref(), &current, rows);
    if job.is_none()
        && why.is_none()
        && enhancing.is_none()
        && (clicked || submit)
        && let Err(e) = generate(app)
    {
        crate::notices::error(app, format!("{}: {e}", tr("AI Generate")));
    }
}

/// The Advanced section: its heading and, open, the rows of the generation in front (each the
/// panel's own row, so each is as tall as a row is).
fn advanced_section(app: &mut PhotocraftApp, ui: &mut egui::Ui, current: &Model, kind: GenerationMode, busy: bool) {
    let changing = app.ui.ai_gen.changing();
    let edit = kind == GenerationMode::ImgEdit;
    let mut open = app.ui.ai_gen.advanced;
    advanced_heading(ui, &mut open);
    app.ui.ai_gen.advanced = open;
    ui.add_space(6.0);
    if open {
        // Each row is the panel's own (not rows of one group), so each is as tall as a row is.
        if changing && both_ways(current) {
            method_row(app, ui, !busy);
        }
        if edit {
            quality_row(app, ui, current, !busy);
        }
        // The seed, and for a new picture the model's render size beside it (the same setting as
        // its page in Preferences).
        seed_row(app, ui, current, !busy, kind == GenerationMode::Txt2img);
        // Animate (GIF), for a model that makes animations; ticked, its frames under it.
        if animates(current, kind) {
            animate_row(app, ui, !busy);
            if app.ui.ai_gen.animate {
                app.ui.ai_gen.untimed = untimed(app);
                frames_row(app, ui, !busy);
            }
        }
        loras::section(app, ui, current, !busy);
        if magic_prompts(current, kind) {
            magic_row(app, ui, current, !busy);
        }
        // A transparent background, for a new picture or an edit.
        if matches!(kind, GenerationMode::Txt2img | GenerationMode::ImgEdit) {
            alpha_row(app, ui, current, !busy);
        }
        // A local model's: the last render's ComfyUI workflow, to open in ComfyUI. The last row.
        if current.provider.is_local() {
            workflow_row(app, ui, !busy);
        }
    }
}

/// Advanced's row for a local model: Save ComfyUI Workflow…, once a local render has run this
/// session.
fn workflow_row(app: &mut PhotocraftApp, ui: &mut egui::Ui, enabled: bool) {
    let ready = app.session.ai.last_workflow.is_some();
    let mut save = false;
    ui.horizontal(|ui| {
        let r = ui.add_enabled_ui(enabled && ready, |ui| widgets::secondary_button(ui, tr("Save ComfyUI Workflow…"), 190.0)).inner;
        let r = if ready {
            r.on_hover_text(tr("Save the workflow ComfyUI ran for the last local image, to open in ComfyUI (Workflow › Open, or drop it on the canvas) and change there. Changed, its Export (API) can become a model of your own: a Custom workflow in Manage Models"))
        } else {
            r.on_disabled_hover_text(tr("Generate with a local model first: this saves the workflow ComfyUI ran for it"))
        };
        save = r.clicked();
    });
    if save
        && let Err(e) = save_workflow(app)
        && e != crate::file_dialog::CANCELLED
    {
        crate::dialogs::alerts::alert(app, e);
    }
    ui.add_space(6.0);
}

/// Save the workflow ComfyUI ran for the last local render (`ai.lastWorkflow`) as a JSON file
/// the user picks.
pub(crate) fn save_workflow(app: &mut PhotocraftApp) -> Result<Value, String> {
    let sent = app.session.execute("ai.lastWorkflow", json!({})).map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec_pretty(&sent["workflow"]).map_err(|e| e.to_string())?;
    let name = sent["fileName"].as_str().unwrap_or("workflow.json").to_string();
    app.pick_save(&name, move |app, path| {
        let write = app.services.write.as_mut().ok_or("no writer configured")?;
        write(&path, &bytes)?;
        app.ui.status_error = false;
        app.ui.status = format!("{} {path}", tr("Saved the ComfyUI workflow to"));
        Ok(json!({"path": path}))
    })
}

/// How [`button_row`] is laid out and what it offers.
struct ButtonRow {
    kind: GenerationMode,
    width: f32,
    /// The task's option has a row of its own above (a narrow panel with the height for it).
    option_row: bool,
    /// Generate can run.
    generate: bool,
}

/// The action bar at the panel's foot, set apart by a hairline and a tint: Style (and a wide
/// panel's restyle strength) on the left, the batch menu and Generate on the right. A running
/// generation shows its progress and Cancel instead. Returns whether Generate was pressed.
fn button_row(app: &mut PhotocraftApp, ui: &mut egui::Ui, job: Option<&JobInfo>, current: &Model, row: ButtonRow) -> bool {
    let (mut clicked, mut cancel) = (false, None);
    action_bar(ui, |ui| {
        if let Some(job) = job {
            widgets::job_bar(ui, job, (row.width - 84.0).max(40.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::secondary_button(ui, tr("Cancel"), 70.0).clicked() {
                    cancel = Some(job.id);
                }
            });
            return;
        }
        // Style says which preset is chosen unless the bar is too narrow for its words.
        styles::button(app, ui, true, row.width >= STYLE_WORDS);
        presets::button(app, ui, current, row.width >= presets::WORDS);
        if !row.option_row {
            option_of(app, ui, row.kind, current);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            clicked = ui.add_enabled_ui(row.generate, |ui| widgets::primary_button(ui, tr("Generate"), 96.0)).inner.clicked();
            let animating = app.ui.ai_gen.animating(current, row.kind);
            ui.add_enabled_ui(!animating, |ui| batch_menu(app, ui));
        });
    });
    if let Some(id) = cancel {
        crate::jobs_ui::cancel(app, id);
    }
    clicked
}

/// Room above and below the action bar's buttons.
const BAR_PAD: f32 = 6.0;

/// A section of its own at the panel's foot: a hairline over a band in the panel tab strip's
/// tint, across the panel's width, holding one row (`add`). When the band ends a little short
/// of the panel's bottom edge, it is drawn down to it.
fn action_bar(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let t = Tokens::get(ui.ctx());
    let clip = ui.clip_rect();
    let background = ui.painter().add(egui::Shape::Noop);
    let top = ui.cursor().top();
    ui.add_space(BAR_PAD);
    let row = ui.horizontal(add).response.rect;
    let mut bottom = row.bottom() + BAR_PAD;
    ui.add_space(BAR_PAD);
    if (clip.bottom() - bottom).abs() <= 16.0 {
        bottom = bottom.max(clip.bottom());
    }
    let band = egui::Rect::from_x_y_ranges(clip.left()..=clip.right(), top..=bottom);
    ui.painter().set(background, egui::Shape::rect_filled(band, 0.0, t.tab_strip));
    ui.painter().line_segment([band.left_top(), band.right_top()], egui::Stroke::new(1.0, t.separator));
}

/// The foot of a tab with no prompt (Remove BG, Upscale), as Create's: the info line (`text`;
/// `act`: it says why the button is off) over the action bar (`add`). With the `room` left from
/// here known, it sits at the panel's bottom.
fn tab_foot(ui: &mut egui::Ui, room: Option<f32>, text: Option<(String, bool)>, add: impl FnOnce(&mut egui::Ui)) {
    let height = tab_foot_height(ui);
    if let Some(above) = room.map(|room| room - height).filter(|above| *above > 0.0) {
        ui.add_space(above);
    }
    let start = ui.cursor().top();
    if let Some((text, act)) = text {
        let status = Status { text, tone: if act { Tone::Act } else { Tone::Plain }, cost: None, enhanced: None, again: false };
        info_line(ui, &status);
    }
    action_bar(ui, add);
    // Kept for the next frame, so the space above is known before the foot is drawn.
    let drawn = ui.cursor().top() - start;
    if (drawn - height).abs() > 0.5 {
        ui.ctx().data_mut(|d| d.insert_temp(ui.make_persistent_id("ai-tab-foot"), drawn));
        ui.ctx().request_repaint();
    }
}

/// How tall [`tab_foot`] was last frame: what is drawn above it leaves it this much room.
fn tab_foot_height(ui: &egui::Ui) -> f32 {
    ui.ctx().data(|d| d.get_temp::<f32>(ui.make_persistent_id("ai-tab-foot"))).unwrap_or(0.0)
}

/// Narrower than this, the option beside Generate, the batch menu and Style has a row of its own.
const WIDE_BUTTON_ROW: f32 = 400.0;
/// Narrower than this, Style shows its palette alone.
const STYLE_WORDS: f32 = 250.0;

/// The batch labels: how many images Generate makes.
const BATCH: [&str; 10] = ["1×", "2×", "3×", "4×", "5×", "6×", "7×", "8×", "9×", "10×"];

/// The batch menu beside Generate: 1× to 10×, each image a layer of its own.
fn batch_menu(app: &mut PhotocraftApp, ui: &mut egui::Ui) {
    let mut n = app.ui.ai_gen.batch();
    let options: Vec<(u32, &str)> = (1..=photocraft_engine::ai_cmds::MAX_BATCH as u32).zip(BATCH).collect();
    ui.horizontal(|ui| widgets::dropdown(ui, "ai-gen-batch", tr("Images"), &mut n, &options, 56.0)).response.on_hover_text(tr(
        "How many images to generate from the prompt, each on a layer of its own, with a new seed each (when the seed is left random). One undo takes them all away",
    ));
    app.ui.ai_gen.batch = n;
}

/// The option the task has beside Generate: how closely a restyle follows the picture. The
/// others have none there (Alpha Channel is in Advanced).
fn option_of(app: &mut PhotocraftApp, ui: &mut egui::Ui, kind: GenerationMode, current: &Model) {
    let t = Tokens::get(ui.ctx());
    match kind {
        // A restyle: how closely the picture is followed.
        GenerationMode::Img2img => {
            // Cloud models are given the picture and the prompt, and no such control.
            let local = current.provider.is_local();
            ui.add_enabled_ui(local, |ui| {
                ui.label(RichText::new(tr("Strength")).color(t.text_dim));
                let mut v = (app.ui.ai_gen.img_strength() * 100.0) as f32;
                widgets::value_field(ui, &mut v, 5.0..=100.0, "%", 64.0)
                    .on_hover_text(tr("How far the result may depart from the picture. Low keeps its shapes and colours and changes the surface; high keeps little more than the composition; 100% ignores it"))
                    .on_disabled_hover_text(tr("Cloud models are given the picture and the prompt, without a strength"));
                if local {
                    app.ui.ai_gen.img_strength = f64::from(v.round()) / 100.0;
                }
            });
        }
        GenerationMode::Txt2img | GenerationMode::ImgEdit | GenerationMode::Inpaint => {}
    }
}

/// The price line for an OpenAI model, and its tooltip.
fn price_note(app: &PhotocraftApp, model: &Model) -> (String, String) {
    use photocraft_aigen::pricing;
    let quality = if model.quality.trim().is_empty() { "auto" } else { model.quality.trim() };
    // OpenAI publishes no price for an animation: the estimate of a still would mislead.
    let animating = app.ui.ai_gen.animating(model, technique(&app.ui.ai_gen, Some(model)));
    let estimate = target_size(app).and_then(|(w, h, _)| pricing::estimate(model, w, h)).filter(|_| !animating);
    let mut text = match &estimate {
        Some(e) => format!("{} {} ({quality})", tr("Est. cost"), e.label()),
        None => match pricing::rates(&model.api_model) {
            Some(r) => format!("{} ${} / 1M {} ({quality})", tr("No published price;"), r.image_output, tr("output tokens")),
            None => tr("No published price for this model").to_string(),
        },
    };
    if let Some(cost) = app.ui.ai_gen.last_cost {
        text = format!("{text} · {} {}", tr("last"), pricing::format_usd(cost));
    }
    let mut tip = tr("From OpenAI's published image prices for this quality. The prompt adds a fraction of a cent.").to_string();
    if estimate.is_some_and(|e| e.approximate) {
        tip.push(' ');
        tip.push_str(tr("≈: OpenAI publishes prices for three sizes of GPT Image 2 only, so other sizes and GPT Image 2.5 and 2.6 are estimated from those."));
    }
    tip.push(' ');
    tip.push_str(tr("\"last\" is what the previous image was billed, from the tokens OpenAI reported."));
    (text, tip)
}

/// The price line for Nano Banana 3, which Google prices by the size of the image, and its tooltip.
fn nano_banana_3_price_note(app: &PhotocraftApp, model: &Model) -> (String, String) {
    use photocraft_aigen::pricing;
    let size = model.image_size.trim();
    let mut text = match pricing::estimate(model, 0, 0) {
        Some(e) => format!("{} {} ({size})", tr("Est. cost"), e.label()),
        None => tr("No published price for this model").to_string(),
    };
    if let Some(cost) = app.ui.ai_gen.last_cost {
        text = format!("{text} · {} {}", tr("last"), pricing::format_usd(cost));
    }
    let tip = tr(
        "Google's price for an image of this size. The model's thinking adds about a tenth, and the prompt and pictures sent a fraction of a cent. \"last\" is what the previous image was billed, from the tokens Google reported.",
    );
    (text, tip.to_string())
}

/// The line under Generate for the providers whose answer says what the image cost (xAI, Black
/// Forest Labs) or that publish one flat price (Meta's Muse Image), with its tooltip. `None`
/// until there is something to say.
fn reported_price_note(app: &PhotocraftApp, model: &Model) -> Option<(String, String)> {
    use photocraft_aigen::pricing;
    let flat = (model.provider == Provider::Meta && model.api_model.trim().starts_with("muse-image")).then_some(pricing::MUSE_IMAGE_USD);
    let last = app.ui.ai_gen.last_cost;
    let text = match (flat, last) {
        (Some(price), _) => format!("{} {}", tr("Cost"), pricing::format_usd(price)),
        (None, Some(cost)) => format!("{} {}", tr("Last image"), pricing::format_usd(cost)),
        (None, None) => return None,
    };
    let tip = match model.provider {
        Provider::Meta => tr("Meta bills Muse Image one flat price for each image it returns, whatever its size."),
        _ => tr("What the previous image cost, as the provider's answer reported it."),
    };
    Some((text, tip.to_string()))
}

/// The info line's warning when a batch would render one seed over and over (the panel's seed
/// is locked, or the model has a fixed one): the same image each time.
fn batch_warning(app: &PhotocraftApp, model: &Model) -> Option<String> {
    let n = app.ui.ai_gen.batch();
    (n > 1 && (app.ui.ai_gen.seed().is_some() || model.seed >= 0))
        .then(|| format!("{} {n} {}", tr("The seed is fixed, so all"), tr("images will come out the same. Tick Random (Advanced) for different ones.")))
}

/// The cost icon's tooltip for a cloud model: what the next image should cost and what the last
/// did (`price`, where the provider says), else that the provider bills it.
fn cost_tip(model: &Model, price: Option<(String, String)>) -> String {
    match price {
        Some((text, tip)) => format!("{text}\n\n{tip}"),
        None => format!("{} {}", model.provider.label(), tr("bills each image to your account; it doesn't report what one cost.")),
    }
}

/// How the info line's text reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tone {
    /// What will be rendered, or how a generation goes.
    Plain,
    /// Why Generate is off: something to act on.
    Act,
    /// Generate can run, but not as the user likely expects (a batch of one seed).
    Warning,
}

/// The info line over the action bar at the panel's foot.
struct Status {
    /// What will be rendered (the area and the size the model is asked for), how the generation
    /// goes, why Generate is off, or a warning.
    text: String,
    tone: Tone,
    /// A cloud model: the cost icon's tooltip.
    cost: Option<String>,
    /// After an enhancement: who wrote the prompt (the sparkles' tooltip; clicked, the prompt as
    /// it was).
    enhanced: Option<String>,
    /// The warning is that the prompt was enhanced for another style: offer Enhance again.
    again: bool,
}

/// What was clicked in the info line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StatusClick {
    /// The sparkles: the prompt as it was before Enhance.
    Restore,
    /// Enhance again, for the style chosen now.
    Again,
}

/// The info line's Enhance again.
const AGAIN: &str = "Enhance again";

impl Status {
    /// The icons on the right.
    fn icons(&self) -> usize {
        usize::from(self.cost.is_some()) + usize::from(self.enhanced.is_some())
    }

    /// The room the text has beside its icon and the icons on the right.
    fn text_width(&self, width: f32) -> f32 {
        (width - self.icons() as f32 * STATUS_ICON - STATUS_ICON - 4.0).max(40.0)
    }

    /// How tall the line is in a panel `width` wide: its text, wrapped, and the room under it.
    fn height(&self, ui: &egui::Ui, width: f32) -> f32 {
        let text = ui.painter().layout(self.text.clone(), egui::FontId::proportional(NOTE_SIZE), egui::Color32::WHITE, self.text_width(width)).size().y;
        // Enhance again, on a line of its own under the warning.
        let again = if self.again { NOTE_SIZE + 6.0 + ui.spacing().item_spacing.y } else { 0.0 };
        text.max(STATUS_ICON - 2.0) + again + 6.0
    }
}

/// The info line over the action bar: an icon (information, or a warning sign), the text
/// (wrapping; under a style warning, Enhance again) and the icons on the right (the cost, who
/// enhanced the prompt). Returns what was clicked.
fn info_line(ui: &mut egui::Ui, status: &Status) -> Option<StatusClick> {
    let t = Tokens::get(ui.ctx());
    let width = ui.available_width();
    let mut clicked = None;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let (r, _) = ui.allocate_exact_size(vec2(STATUS_ICON, STATUS_ICON - 2.0), egui::Sense::hover());
        let at = egui::Rect::from_center_size(r.center() - vec2(2.0, 0.0), vec2(14.0, 14.0));
        match status.tone {
            _ if status.text.is_empty() => {}
            Tone::Warning => crate::ai_widgets::paint_icon(ui, at, "triangle-alert", 12.0, t.warning),
            Tone::Act => crate::ai_widgets::paint_icon(ui, at, "info", 12.0, t.text_dim),
            Tone::Plain => crate::ai_widgets::paint_icon(ui, at, "info", 12.0, t.text_faint),
        }
        let text_width = status.text_width(width);
        let color = match status.tone {
            Tone::Plain => t.text_faint,
            Tone::Act => t.text_dim,
            Tone::Warning => t.warning,
        };
        ui.allocate_ui_with_layout(vec2(text_width, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(text_width);
            // A reason Generate is off is something to act on: selectable, to copy.
            ui.add(egui::Label::new(RichText::new(&status.text).color(color).size(NOTE_SIZE)).wrap().selectable(status.tone != Tone::Plain));
            if status.again {
                let link = ui.add(egui::Button::new(RichText::new(format!("\u{2728} {}", tr(AGAIN))).color(t.accent).size(NOTE_SIZE)).frame(false));
                let tip = tr("Enhance the prompt you typed once more, written for the style chosen now");
                if link.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    clicked = Some(StatusClick::Again);
                }
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            let icon = |ui: &mut egui::Ui, name: &str, color: egui::Color32, sense: egui::Sense| {
                let (r, resp) = ui.allocate_exact_size(vec2(STATUS_ICON, STATUS_ICON - 2.0), sense);
                let color = if resp.hovered() { t.text } else { color };
                crate::ai_widgets::paint_icon(ui, egui::Rect::from_center_size(r.center(), vec2(14.0, 14.0)), name, 12.0, color);
                resp
            };
            if let Some(tip) = &status.cost {
                icon(ui, "circle-dollar-sign", t.text_faint, egui::Sense::hover()).on_hover_text(tip);
            }
            if let Some(by) = &status.enhanced {
                let tip = format!("{by}. {}", tr("Click, or Shift-click Enhance prompt, to restore the original prompt."));
                if icon(ui, "sparkles", t.accent, egui::Sense::click()).on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    clicked = Some(StatusClick::Restore);
                }
            }
        });
    });
    ui.add_space(6.0);
    clicked
}

/// Why Generate can't run now (shown over the action bar), or `None`.
fn generate_blocked(app: &PhotocraftApp, model: &Model) -> Option<String> {
    if app.session.active().is_none() {
        return Some(tr("Open a document to generate into.").to_string());
    }
    if let Err(why) = app.session.ai.ready(model) {
        return Some(why);
    }
    // A model set up in a way that can't run: say so before a server is started for it.
    if model.provider.is_local()
        && let Some(why) = photocraft_aigen::detect::problem(model)
    {
        return Some(why);
    }
    let ui = &app.ui.ai_gen;
    // A state set from outside may name a model the task does not list.
    if ui.changing() && !fits(model, true) {
        return Some(format!("{} {}", model.name, tr("can't change a picture: choose a model that edits or inpaints.")));
    }
    let local = model.provider.is_local();
    match technique(ui, Some(model)) {
        GenerationMode::Txt2img => {}
        GenerationMode::Inpaint => {
            // What the engine would refuse: no selection, or no pixels of the layer under it.
            if let Err(why) = photocraft_engine::ai_cmds::inpaint_blocked(&app.session) {
                return Some(why);
            }
            if local && let Err(why) = photocraft_aigen::comfy::check(model, true) {
                return Some(why.to_string());
            }
        }
        GenerationMode::Img2img => {
            // What the engine would refuse: no picture to start from, or none in the selection.
            if let Err(why) = photocraft_engine::ai_cmds::img2img_plan(&app.session, img_source(app), None) {
                return Some(why);
            }
            if local && let Err(why) = photocraft_aigen::comfy::check_img2img(model) {
                return Some(why.to_string());
            }
        }
        GenerationMode::ImgEdit => {
            // What the engine would refuse: no picture to change, or none in the selection.
            if let Err(why) = photocraft_engine::ai_cmds::edit_plan(&app.session, edit_source(app), photocraft_engine::ai_cmds::change_context(&app.session), None) {
                return Some(why);
            }
            // More references than the model takes: the prompt has to say which, by name.
            let kept = refs::kept(&app.session);
            let sent = photocraft_engine::ai_refs::resolve(&app.ui.ai_gen.prompt, &kept.iter().map(|r| r.name.as_str()).collect::<Vec<_>>()).sent.len();
            if sent > model.max_references() {
                return Some(format!(
                    "{} {} {}",
                    model.name,
                    tr("takes fewer references than the document has:"),
                    tr("mention the ones to send by name (@Name), or take some out.")
                ));
            }
            if local && let Err(why) = photocraft_aigen::comfy::check_edit(model) {
                return Some(why.to_string());
            }
        }
    }
    if app.ui.ai_gen.prompt.trim().is_empty() {
        return Some(tr("Write a prompt first.").to_string());
    }
    if let Some(job) = app.session.active().and_then(|d| app.session.job_on(d.doc.id)) {
        return Some(format!("{} ({})", tr("The document is busy"), job.label));
    }
    None
}

/// The size `model` is asked to render for a `w` × `h` area (Gemini, xAI and Black Forest Labs:
/// the aspect ratio).
fn render_size(model: &Model, w: u32, h: u32) -> (u32, u32) {
    use photocraft_aigen::cloud;
    match model.provider {
        Provider::Comfy => model.family.render_size(w, h, model.megapixels),
        Provider::Openai => cloud::openai_size(model, w, h),
        Provider::Gemini => cloud::gemini_ratio(model, w, h),
        Provider::Xai => cloud::xai_ratio(w, h),
        Provider::Meta => cloud::meta_size(model, w, h),
        Provider::Bfl => cloud::bfl_ratio(w, h),
        Provider::Openrouter => cloud::openrouter_ratio(w, h),
    }
}

// ---------- Preferences › Generative AI ----------

/// Dialog fields (not preferences): the model being edited, the server's file lists, the API
/// keys typed in this dialog, what the last "Connect" said, and a request for [`after_body`].
const SELECTED: &str = "__aiSelected";
const FILES: &str = "__aiFiles";
const KEYS: &str = "__aiKeys";
const STATUS: &str = "__aiStatus";
const ACTION: &str = "__aiAction";
/// The page of the section in view, what the Manage Models list is narrowed to ([`Filter`]), and
/// that the page already tried to read the server.
pub(crate) const PAGE: &str = "__aiPage";
const FILTER: &str = "__aiFilter";
/// The model (its index) whose Reset to Defaults waits for the user to confirm it.
const RESET: &str = "__aiReset";
/// An action for [`after_body`]: the AI Gen panel's LoRAs of the models with these ids (one per
/// line) go.
const PANEL_LORAS: &str = "panelLoras:";
/// Remove Not Installed waits for the user to confirm it.
const PRUNE: &str = "__aiPrune";
const AUTO: &str = "__aiAutoConnect";
/// A Connect / Scan running in the background (`{id, action}`), and whether the app has a ComfyUI
/// it started itself (for the Stop button).
const JOB: &str = "__aiJob";
const STARTED: &str = "__aiStarted";
/// What the last Find Installation / Browse / Stop Server did (`{error, text}`).
const LAUNCH_STATUS: &str = "__aiLaunchStatus";
/// What the Local AI setup has installed (`{available, text, installed, managed}`), for the Local
/// Server page's first block.
const SETUP: &str = "__aiSetup";
/// A page to go to from the one drawn (`keys`, say), the provider whose key the API Keys page
/// puts in front (and that its field takes the keyboard once), and an address to open in the
/// browser. The body has no app: the dialog acts on them after it.
const GOTO: &str = "__aiGoto";
const KEY_FOCUS: &str = "__aiKeyFocus";
const KEY_FOCUS_ONCE: &str = "__aiKeyFocusOnce";
const OPEN_URL: &str = "__aiOpenUrl";
/// What the dialog read once when it opened (the setup's status and the wizard's models).
const READ: &str = "__aiRead";

/// Why a model of the draft can't run yet, as Manage Models says it and what it offers to do.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Missing {
    /// A cloud model whose provider has no API key.
    Key(Provider),
    /// A local model whose file isn't among the ones known to be there; the wizard's model that
    /// installs it, if it has one (`{id, name, size}` of [`crate::ai_setup_ui::summary`]).
    Files(Option<Value>),
    /// A local model before local AI is set up (nothing installed, nothing to start, no server
    /// answered); the wizard's model, if it has one.
    NoLocalAi(Option<Value>),
}

/// What Manage Models knows of where the draft's models stand.
struct Standing {
    /// The cloud providers with a key: saved, or typed in this dialog.
    keyed: Vec<Provider>,
    /// The model files known to be there: the server's when it answered, else those of the
    /// engine the setup installed. `None` when neither is known: then nothing is marked.
    files: Option<std::collections::BTreeMap<String, Vec<String>>>,
    /// Something will run local models: a server answered, the setup has run, or ComfyUI is set
    /// up to be started.
    local: bool,
    /// The wizard's models (`[{id, name, main, size}]`).
    catalog: Vec<Value>,
}

impl Standing {
    fn of(ai: &Map<String, Value>, f: &Map<String, Value>) -> Self {
        let keys = f.get(KEYS).and_then(Value::as_object);
        let keyed = Provider::ALL
            .into_iter()
            .filter(|p| !p.is_local())
            .filter(|p| {
                let saved = keys.and_then(|k| k.get(&format!("{}Saved", p.key()))).and_then(Value::as_bool).unwrap_or(false);
                let typed = keys.is_some_and(|k| !text_of(k, p.key()).trim().is_empty());
                saved || typed
            })
            .collect();
        let setup = f.get(SETUP);
        let parse = |v: Option<&Value>| v.filter(|v| v.is_object()).and_then(|v| serde_json::from_value(v.clone()).ok());
        let answered = parse(f.get(FILES));
        let installed = setup.and_then(|s| s.get("installed")).and_then(Value::as_bool).unwrap_or(false);
        let launch = ai.get("comfyLaunch").and_then(Value::as_object).is_some_and(|l| !text_of(l, "python").trim().is_empty());
        let autostart = ai.get("comfyAutostart").and_then(Value::as_bool).unwrap_or(false);
        Self {
            keyed,
            local: answered.is_some() || installed || launch || autostart,
            files: answered.or_else(|| parse(setup.and_then(|s| s.get("modelFiles")))),
            catalog: setup.and_then(|s| s.get("catalog")).and_then(Value::as_array).cloned().unwrap_or_default(),
        }
    }

    /// The wizard's model `model` is: the one of its id (the recommended models keep the
    /// wizard's), else the one whose main file is `model`'s.
    fn wizard_model(&self, model: &Model) -> Option<Value> {
        let id = |m: &&Value| m.get("id").and_then(Value::as_str).unwrap_or("").to_string();
        let file = model.main_file();
        self.catalog
            .iter()
            .find(|m| !model.id.is_empty() && id(m) == model.id)
            .or_else(|| self.catalog.iter().find(|m| !file.is_empty() && m.get("main").and_then(Value::as_str) == Some(file)))
            .cloned()
    }

    fn missing(&self, model: &Model) -> Option<Missing> {
        if !model.provider.is_local() {
            return (!self.keyed.contains(&model.provider)).then_some(Missing::Key(model.provider));
        }
        if !self.local {
            return Some(Missing::NoLocalAi(self.wizard_model(model)));
        }
        let files = self.files.as_ref()?;
        (!photocraft_aigen::detect::on_server(files, model)).then(|| Missing::Files(self.wizard_model(model)))
    }
}

/// Where a provider's API keys are made (the page, and the address to show of it), and what to
/// know before making one.
fn key_source(p: Provider) -> (&'static str, &'static str, &'static str) {
    match p {
        Provider::Openai => (
            "https://platform.openai.com/api-keys",
            "platform.openai.com",
            "Create a secret key on the API keys page. Images are billed to your OpenAI API account, which needs credit: a ChatGPT subscription doesn't cover it.",
        ),
        Provider::Gemini => (
            "https://aistudio.google.com/apikey",
            "aistudio.google.com",
            "Create a key in Google AI Studio. Images are billed to the key's Google Cloud project, so it needs billing set up.",
        ),
        Provider::Xai => ("https://console.x.ai", "console.x.ai", "Create an API key in the xAI console. Images are paid for from your team's credits."),
        Provider::Meta => ("https://dev.meta.ai", "dev.meta.ai", "Sign up for the Meta Model API on Meta's developer site, and create a key there."),
        Provider::Bfl => (
            "https://dashboard.bfl.ai",
            "dashboard.bfl.ai",
            "Add a key under your project's API keys in the dashboard. Images are paid for with credits bought there.",
        ),
        Provider::Openrouter => (
            "https://openrouter.ai/settings/keys",
            "openrouter.ai",
            "Create a key in your OpenRouter account. One key reaches image models from several providers; images are paid for from the credits on that account.",
        ),
        Provider::Comfy => ("", "", ""),
    }
}

/// Ask the dialog to show the API Keys page with `provider`'s key in front.
fn go_to_key(f: &mut Map<String, Value>, provider: Provider) {
    f.insert(GOTO.into(), json!("keys"));
    f.insert(KEY_FOCUS.into(), json!(provider.key()));
    f.insert(KEY_FOCUS_ONCE.into(), json!(true));
}

/// What a model that can't run offers to do about it: (icon, tooltip, its action on `f`).
fn missing_action(lack: &Missing, name: &str) -> Option<(&'static str, String)> {
    match lack {
        Missing::Key(p) => Some(("key-round", format!("{} {}", tr("Add an API key for"), p.label()))),
        Missing::Files(Some(_)) | Missing::NoLocalAi(Some(_)) => {
            Some(("download", format!("{} {name}: {}", tr("Install"), tr("the Local AI setup opens with it ticked"))))
        }
        Missing::NoLocalAi(None) => Some(("download", tr("Set up local AI: the setup installs ComfyUI and the models you choose").to_string())),
        Missing::Files(None) => None,
    }
}

/// Do what [`missing_action`] offers.
fn act_on_missing(f: &mut Map<String, Value>, lack: &Missing) {
    match lack {
        Missing::Key(p) => go_to_key(f, *p),
        Missing::Files(Some(wizard)) | Missing::NoLocalAi(Some(wizard)) => {
            let id = wizard.get("id").and_then(Value::as_str).unwrap_or("");
            f.insert(ACTION.into(), json!(format!("install:{id}")));
        }
        Missing::NoLocalAi(None) => {
            f.insert(ACTION.into(), json!("setup"));
        }
        Missing::Files(None) => {}
    }
}

/// Above the selected model's settings when it can't run: why, and the way to make it run.
/// Returns whether that way was taken (see [`act_on_missing`]).
fn missing_banner(ui: &mut egui::Ui, lack: &Missing, model: &Model) -> bool {
    let t = Tokens::get(ui.ctx());
    let name = if model.name.trim().is_empty() { model.family.label() } else { model.name.as_str() };
    let size = |w: &Value| w.get("size").and_then(Value::as_str).filter(|s| !s.is_empty()).map(|s| format!(" ({s})")).unwrap_or_default();
    let (text, button) = match lack {
        Missing::Key(p) => (
            format!("{name} {} {}. {}", tr("runs on the servers of"), p.label(), tr("It needs your API key from them, added on the API Keys page.")),
            Some(tr("Add API Key…")),
        ),
        Missing::Files(Some(wizard)) => {
            (format!("{name} {}{}. {}", tr("is not installed"), size(wizard), tr("The Local AI setup downloads it and sets it up.")), Some(tr("Install…")))
        }
        Missing::Files(None) => (
            format!(
                "{} {}. {}",
                tr("The ComfyUI server doesn't have"),
                model.main_file(),
                tr("Download it into ComfyUI's models folder and press Scan Server, or choose another file below.")
            ),
            None,
        ),
        Missing::NoLocalAi(wizard) => (
            format!(
                "{}{}",
                tr("Local models need local AI set up first: the setup installs ComfyUI and the models you choose."),
                wizard.as_ref().map(|w| format!(" {name}{}.", size(w))).unwrap_or_default()
            ),
            Some(if wizard.is_some() { tr("Install…") } else { tr("Set Up Local AI…") }),
        ),
    };
    let mut clicked = false;
    // Clear of the scroll area's edge, which would clip its border.
    ui.add_space(2.0);
    egui::Frame::new().fill(t.field).stroke(egui::Stroke::new(1.0, t.warning)).corner_radius(t.radius_sm).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(egui::Label::new(RichText::new(text).color(t.text).size(11.5)).wrap());
        if let Some(label) = button {
            ui.add_space(6.0);
            clicked = widgets::primary_button(ui, label, 120.0).clicked();
        }
    });
    ui.add_space(8.0);
    clicked
}

/// The address the API Keys page asked to open, opened (the dialog body has no app).
pub fn open_requested(app: &mut PhotocraftApp, ctx: &egui::Context, f: &mut Map<String, Value>) {
    if let Some(url) = f.remove(OPEN_URL).and_then(|u| u.as_str().map(str::to_string)) {
        crate::links::open(app, ctx, &url);
    }
}

fn text_of(obj: &Map<String, Value>, key: &str) -> String {
    obj.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn label(ui: &mut egui::Ui, text: &str) {
    let t = Tokens::get(ui.ctx());
    ui.label(RichText::new(tr(text)).color(t.text_dim));
}

/// A row with a text field.
fn text_row(ui: &mut egui::Ui, obj: &mut Map<String, Value>, key: &str, title: &str, hint: &str) {
    label(ui, title);
    let mut s = text_of(obj, key);
    let width = field_width(ui);
    widgets::show_text(ui, ("ai-text-row", key), width, widgets::plain(title, &mut s).placeholder(hint.to_string()));
    obj.insert(key.into(), json!(s));
    ui.end_row();
}

/// A row with a number field.
fn number_row(ui: &mut egui::Ui, obj: &mut Map<String, Value>, key: &str, title: &str, range: std::ops::RangeInclusive<f64>, integer: bool, tip: &str) {
    label(ui, title);
    let mut x = obj.get(key).and_then(Value::as_f64).unwrap_or(0.0);
    let drag = egui::DragValue::new(&mut x).range(range).custom_parser(widgets::parse_num);
    let drag = if integer { drag.speed(1.0).max_decimals(0) } else { drag.speed(0.05).max_decimals(2) };
    let resp = ui.add(drag);
    if !tip.is_empty() {
        resp.on_hover_text(tr(tip));
    }
    obj.insert(key.into(), if integer { json!(x.round() as i64) } else { json!(x) });
    ui.end_row();
}

/// A row choosing a model file: a list of the server's files once "Connect" has read them (the
/// current value stays offered even when the server doesn't have it), else a text field.
fn file_row(ui: &mut egui::Ui, obj: &mut Map<String, Value>, key: &str, title: &str, files: Option<&Vec<Value>>, optional: bool) {
    label(ui, title);
    let mut cur = text_of(obj, key);
    match files.filter(|f| !f.is_empty()) {
        Some(list) => {
            let mut names: Vec<String> = list.iter().filter_map(Value::as_str).map(str::to_string).collect();
            if !cur.is_empty() && !names.contains(&cur) {
                names.insert(0, cur.clone());
            }
            let none = tr("(none)").to_string();
            let mut options: Vec<(String, &str)> = Vec::with_capacity(names.len() + 1);
            if optional || cur.is_empty() {
                options.push((String::new(), none.as_str()));
            }
            options.extend(names.iter().map(|n| (n.clone(), n.as_str())));
            widgets::dropdown_search(ui, &format!("ai-file-{key}"), tr(title), &mut cur, &options, field_width(ui));
        }
        None => {
            let width = field_width(ui);
            widgets::show_text(ui, ("ai-file-row", key), width, widgets::plain(title, &mut cur).placeholder(tr("Not set")));
        }
    }
    obj.insert(key.into(), json!(cur));
    ui.end_row();
}

/// A row with a fixed list of choices.
fn choice_row(ui: &mut egui::Ui, obj: &mut Map<String, Value>, key: &str, title: &str, choices: &[&str]) {
    label(ui, title);
    let mut cur = text_of(obj, key);
    let mut options: Vec<(String, &str)> = choices.iter().map(|c| (c.to_string(), *c)).collect();
    let extra = cur.clone();
    if !choices.contains(&cur.as_str()) {
        options.insert(0, (extra.clone(), extra.as_str()));
    }
    widgets::dropdown(ui, &format!("ai-choice-{key}"), tr(title), &mut cur, &options, field_width(ui));
    obj.insert(key.into(), json!(cur));
    ui.end_row();
}

/// Samplers and schedulers ComfyUI ships; a value outside the list (a custom node's) is kept.
const SAMPLERS: [&str; 15] = [
    "euler",
    "euler_ancestral",
    "heun",
    "dpm_2",
    "dpmpp_2s_ancestral",
    "dpmpp_sde",
    "dpmpp_2m",
    "dpmpp_2m_sde",
    "dpmpp_2m_sde_gpu",
    "dpmpp_3m_sde",
    "lcm",
    "res_multistep",
    "er_sde",
    "ddim",
    "uni_pc",
];
const SCHEDULERS: [&str; 9] = ["simple", "normal", "karras", "exponential", "sgm_uniform", "beta", "ddim_uniform", "linear_quadratic", "kl_optimal"];

/// Add `model` to the draft with a fresh id, and select it.
fn push_model(ai: &mut Map<String, Value>, f: &mut Map<String, Value>, mut model: Model) {
    let settings: Settings = serde_json::from_value(Value::Object(ai.clone())).unwrap_or_else(|_| Settings::default_without_models());
    model.id = settings.unique_id(&model.name);
    let Ok(v) = serde_json::to_value(&model) else { return };
    if let Some(list) = ai.entry("models").or_insert_with(|| json!([])).as_array_mut() {
        list.push(v);
        f.insert(SELECTED.into(), json!(list.len().saturating_sub(1)));
    }
}

/// The pages of the Generative AI section: (key, title). `server` is the Engine page: the
/// ComfyUI that runs local models (the key is older than the name); `folders` the models folders
/// it reads; `support` links to the issue tracker, the guides and videos, and Buy me a coffee.
/// `fill` is Generative Fill: the model Edit › Fill's AI Gen contents runs.
const PAGES: [(&str, &str); 9] = [
    ("models", "Manage Models"),
    ("keys", "API Keys"),
    ("enhance", "Prompt Enhancement"),
    (fill::PAGE, "Generative Fill"),
    (remove_bg::PAGE, "Remove BG"),
    (upscale::PAGE, "Upscale"),
    ("server", "Engine"),
    ("folders", "Model Folders"),
    (support::PAGE, "Support"),
];

/// What the Manage Models list is narrowed to: every model, or the ones that do one of the AI Gen
/// panel's jobs. A model that does several (FLUX.2 generates, edits and inpaints) is listed
/// under each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Filter {
    All,
    /// Generates from a prompt alone ([`Model::can_generate`]).
    Create,
    /// Changes a picture following an instruction ([`Model::can_edit`]).
    Edit,
    /// Repaints a selection ([`Model::can_inpaint`]).
    Inpaint,
}

impl Filter {
    const ALL: [Filter; 4] = [Filter::All, Filter::Create, Filter::Edit, Filter::Inpaint];

    fn key(self) -> &'static str {
        match self {
            Filter::All => "all",
            Filter::Create => "create",
            Filter::Edit => "edit",
            Filter::Inpaint => "inpaint",
        }
    }

    fn from_key(key: &str) -> Filter {
        Filter::ALL.into_iter().find(|x| x.key() == key).unwrap_or(Filter::All)
    }

    fn title(self) -> &'static str {
        match self {
            Filter::All => "All",
            Filter::Create => "Text to Image",
            Filter::Edit => "Editing",
            Filter::Inpaint => "Inpainting",
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Filter::All => "Ticked models are offered in the AI Gen panel. One that can't run yet (no API key, or not installed) can't be ticked until it can.",
            Filter::Create => "Models that make a picture from a prompt: the AI Gen panel's Create tab.",
            Filter::Edit => "Models that change a picture as an instruction says: the AI Gen panel's Edit tab.",
            Filter::Inpaint => {
                "Models that repaint a selection (the Edit tab). FLUX.1 Fill and Qwen Image with InstantX's ControlNet are made for it; any other can be tried by ticking its Supports inpainting box."
            }
        }
    }

    /// Lists `model`: a model of the draft, or `None` for an entry that could not be read (which
    /// is listed under All only, where it can be removed).
    fn shows(self, model: Option<&Model>) -> bool {
        match (self, model) {
            (Filter::All, _) => true,
            (_, None) => false,
            (Filter::Create, Some(m)) => m.can_generate(),
            (Filter::Edit, Some(m)) => m.can_edit(),
            (Filter::Inpaint, Some(m)) => m.can_inpaint(),
        }
    }
}

/// The groups of Manage Models' list: where a model runs from (its provider's servers,
/// PhotoCraft's own models folder, or a folder of the user's: one they added, or their own
/// ComfyUI's), or that it can't run yet for want of its files. Each group can be folded away,
/// and stays so ([`Settings::list_collapsed`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    Cloud,
    Internal,
    External,
    Missing,
}

impl Group {
    const ALL: [Group; 4] = [Group::Cloud, Group::Internal, Group::External, Group::Missing];

    fn key(self) -> &'static str {
        match self {
            Group::Cloud => "cloud",
            Group::Internal => "internal",
            Group::External => "external",
            Group::Missing => "missing",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Group::Cloud => "Cloud",
            Group::Internal => "Internal",
            Group::External => "External",
            Group::Missing => "Not Installed",
        }
    }

    fn tip(self) -> &'static str {
        match self {
            Group::Cloud => "Run by their provider with your API key. Click to fold the group away, or open it again",
            Group::Internal => "Their files are in PhotoCraft's own models folder. Click to fold the group away, or open it again",
            Group::External => "Their files are in a models folder of yours (Model Folders), only read. Click to fold the group away, or open it again",
            Group::Missing => "Their files are in none of the folders the engine reads. Click to fold the group away, or open it again",
        }
    }

    /// The colour of its band, as the Model Folders page's badges: the accent for PhotoCraft's
    /// own, amber for the user's.
    fn tone(self, t: &Tokens) -> egui::Color32 {
        match self {
            Group::Cloud => t.text,
            Group::Internal => t.accent,
            Group::External => t.warning,
            Group::Missing => t.danger,
        }
    }

    /// The group of `m`: `installed` is that it doesn't lack its files; `internal` and `external`
    /// are the files of PhotoCraft's folder and of the user's, by kind; `existing` is that local
    /// models run on the user's own ComfyUI (whose files the folders may not all show).
    fn of(
        m: &Model,
        installed: bool,
        internal: &std::collections::BTreeMap<String, Vec<String>>,
        external: &std::collections::BTreeMap<String, Vec<String>>,
        existing: bool,
    ) -> Group {
        use photocraft_aigen::detect::on_server;
        let has_file = m.family != Family::Custom && !m.main_file().is_empty();
        if !m.provider.is_local() {
            Group::Cloud
        } else if !installed {
            Group::Missing
        } else if has_file && on_server(internal, m) {
            Group::Internal
        } else if existing || (has_file && on_server(external, m)) {
            Group::External
        } else {
            Group::Internal
        }
    }
}

/// A group's header in the list: its fold, its name, how many models it holds and (`note`) that
/// the panel doesn't offer them, on its colour. Returns its click.
fn group_header(ui: &mut egui::Ui, group: Group, count: usize, folded: bool, note: Option<&str>) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let tone = group.tone(&t);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), egui::Sense::click());
    let r = t.radius_sm as u8;
    let corners = if folded { egui::CornerRadius::same(r) } else { egui::CornerRadius { nw: r, ne: r, sw: 0, se: 0 } };
    ui.painter().rect_filled(rect, corners, tone.gamma_multiply(if resp.hovered() { 0.3 } else { 0.22 }));
    let chevron = egui::Rect::from_center_size(egui::pos2(rect.left() + 12.0, rect.center().y), vec2(12.0, 12.0));
    crate::ai_widgets::paint_icon(ui, chevron, if folded { "chevron-right" } else { "chevron-down" }, 12.0, t.text_dim);
    let mut job = egui::text::LayoutJob::default();
    job.append(tr(group.title()), 0.0, egui::TextFormat::simple(crate::theme::medium(11.5), t.text));
    job.append(&format!("  {count}"), 0.0, egui::TextFormat::simple(egui::FontId::proportional(11.0), t.text_faint));
    if let Some(note) = note {
        job.append(&format!("  · {note}"), 0.0, egui::TextFormat::simple(egui::FontId::proportional(11.0), t.text_faint));
    }
    job.wrap = egui::text::TextWrapping::truncate_at_width((rect.width() - 30.0).max(10.0));
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(egui::pos2(rect.left() + 24.0, rect.center().y - galley.size().y / 2.0), galley, t.text);
    let label = tr(group.title()).to_string();
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, !folded, &label));
    resp.on_hover_text(tr(group.tip()))
}

/// What a model is used for, in the words of the list's filters.
fn uses(m: &Model) -> Vec<&'static str> {
    [(m.can_generate(), "Text to image"), (m.can_edit(), "Editing"), (m.can_inpaint(), "Inpainting"), (m.can_animate(), "Animation")]
        .into_iter()
        .filter(|(on, _)| *on)
        .map(|(_, what)| what)
        .collect()
}

/// A model of the draft, when it reads as one.
fn model_of(v: &Value) -> Option<Model> {
    if v.is_object() { serde_json::from_value(v.clone()).ok() } else { None }
}

/// Height of a row of the model list: the name, and under it what the model is used for.
const ROW_HEIGHT: f32 = 36.0;
/// The least height of the model list and the settings beside it; they take what the dialog has.
const MIN_PANE_HEIGHT: f32 = 200.0;

/// The widths of the model list and of a field in the model settings, for a page `page` wide:
/// the Preferences dialog's width is the app's to decide, so the page divides what it gets
/// (two fifths to the list, the rest less the labels to the fields) within sensible bounds.
fn page_widths(page: f32) -> (f32, f32) {
    let page = if page.is_finite() { page } else { 540.0 };
    let list = (page * 0.4).clamp(210.0, 340.0);
    (list, (page - list - 160.0).clamp(170.0, 420.0))
}

fn widths_id() -> egui::Id {
    egui::Id::unique("ai-settings-widths")
}

/// The field width of the page being drawn (see [`page_widths`]).
fn field_width(ui: &egui::Ui) -> f32 {
    ui.data(|d| d.get_temp::<(f32, f32)>(widths_id())).map_or(200.0, |(_, field)| field)
}

fn list_width(ui: &egui::Ui) -> f32 {
    ui.data(|d| d.get_temp::<(f32, f32)>(widths_id())).map_or(180.0, |(list, _)| list)
}

fn is_local_model(m: &Value) -> bool {
    m.get("provider").and_then(Value::as_str).unwrap_or(Provider::Comfy.key()) == Provider::Comfy.key()
}

/// The Generative AI section's body: draws and edits `integrations.ai` in the dialog's draft
/// (`obj` is the Integrations object; `f` the dialog's fields), in the `height` the dialog has
/// for it. Seven pages: Manage Models (every model in a list beside the selected one's
/// settings), API keys, Prompt Enhancement (the text model behind the panel's Enhance),
/// Generative Fill (the model Edit › Fill's AI Gen runs), Remove BG (its models), the engine (the ComfyUI that runs local
/// models), its models folders, and Support (report a problem, guides, Buy me a coffee).
pub fn prefs_section(ui: &mut egui::Ui, obj: &mut Map<String, Value>, f: &mut Map<String, Value>, height: f32) {
    let mut ai = obj.get("ai").and_then(Value::as_object).cloned().unwrap_or_default();
    let widths = page_widths(ui.available_width());
    ui.data_mut(|d| d.insert_temp(widths_id(), widths));
    let height = if height.is_finite() { height.clamp(MIN_PANE_HEIGHT, 4000.0) } else { MIN_PANE_HEIGHT };
    let bottom = ui.cursor().top() + height;
    let mut page = f.get(PAGE).and_then(Value::as_str).filter(|p| PAGES.iter().any(|(k, _)| k == p)).unwrap_or("models").to_string();
    // The tabs wrap in a narrow window rather than run past its edge.
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (key, title) in PAGES {
            if widgets::pill_tab(ui, tr(title), page == key).clicked() {
                page = key.to_string();
            }
        }
    });
    ui.add_space(4.0);
    widgets::hairline(ui);
    ui.add_space(8.0);
    match page.as_str() {
        "models" => models_page(ui, &mut ai, f, bottom),
        // The others are longer than a small window: they scroll in what is left.
        other => {
            let room = (bottom - ui.cursor().top()).max(MIN_PANE_HEIGHT);
            let busy = f.get(JOB).is_some();
            egui::ScrollArea::vertical().id_salt(("ai-page", other)).max_height(room).auto_shrink([false, true]).show(ui, |ui| match other {
                "keys" => keys_page(ui, &ai, f),
                "enhance" => enhance::page(ui, &mut ai, f),
                fill::PAGE => fill::page(ui, &mut ai, f),
                remove_bg::PAGE => remove_bg::page(ui, f),
                upscale::PAGE => upscale::page(ui, &mut ai, f),
                "folders" => folders::page(ui, f, busy),
                support::PAGE => support::page(ui, f),
                _ => server_page(ui, &mut ai, f),
            });
        }
    }
    // A page asked for another (a model's "Add an API key"): it is in front from the next frame.
    if let Some(go) = f.remove(GOTO).and_then(|g| g.as_str().map(str::to_string)).filter(|g| PAGES.iter().any(|(k, _)| k == g)) {
        page = go;
    }
    f.insert(PAGE.into(), json!(page));
    obj.insert("ai".into(), Value::Object(ai));
}

/// What the last Connect / Detect said, or `hint` before there was one.
fn status_line(ui: &mut egui::Ui, f: &Map<String, Value>, hint: &str, width: f32) {
    let t = Tokens::get(ui.ctx());
    let (text, color, size) = match f.get(STATUS).and_then(Value::as_object) {
        Some(status) => {
            let text = status.get("text").and_then(Value::as_str).unwrap_or("").to_string();
            if status.get("error").and_then(Value::as_bool).unwrap_or(false) {
                ui.scope(|ui| {
                    ui.set_max_width(width);
                    widgets::error_card(ui, &text);
                });
                return;
            }
            (text, t.text_faint, 11.5)
        }
        None => (tr(hint).to_string(), t.text_faint, 11.0),
    };
    // Wrapped to the page (an error can be three sentences long: unwrapped it ran off the dialog
    // and widened everything else with it) and selectable, so it can be copied.
    ui.scope(|ui| {
        ui.set_max_width(width);
        ui.add(egui::Label::new(RichText::new(text).color(color).size(size)).wrap().selectable(true));
    });
}

/// Which engine runs local models, at the top of the Engine page: the ComfyUI the setup
/// installed, the user's own one, or none yet; with what can be done about it.
fn engine_card(ui: &mut egui::Ui, setup: &Value, f: &mut Map<String, Value>, width: f32) {
    let t = Tokens::get(ui.ctx());
    let text = |key: &str| setup.get(key).and_then(Value::as_str).unwrap_or("").to_string();
    let managed = setup.get("managed").and_then(Value::as_bool) == Some(true);
    let installed = setup.get("installed").and_then(Value::as_bool) == Some(true);
    let route = text("route");
    let models = setup.get("models").and_then(Value::as_u64).unwrap_or(0);
    let update = setup.pointer("/update/to").and_then(Value::as_str).filter(|_| managed).map(str::to_string);
    let (title, whose, about) = if managed {
        (
            format!("ComfyUI {}", text("engineVersion")).trim().to_string(),
            Some((tr("Internal"), t.accent)),
            text("engineFolder"),
        )
    } else if route == "existing" {
        (
            tr("Your own ComfyUI").to_string(),
            Some((tr("External"), t.warning)),
            tr("PhotoCraft uses the ComfyUI at the address below. The setup only downloaded models for it; the ComfyUI itself is yours to update.").to_string(),
        )
    } else {
        (
            tr("No engine set up yet").to_string(),
            None,
            tr("The setup installs ComfyUI, the engine, with the models you choose. To use a ComfyUI you already have, fill in its address below.").to_string(),
        )
    };
    egui::Frame::new().fill(t.card).stroke(egui::Stroke::new(1.0, t.card_border)).corner_radius(t.radius).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
        ui.set_width(width - 26.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            crate::ai_widgets::icon(ui, "monitor", 24.0, if route.is_empty() && !managed { t.text_faint } else { t.icon });
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(RichText::new(title).font(crate::theme::medium(13.5)).color(t.text));
                    if let Some((whose, color)) = whose {
                        folders::badge(ui, whose, color);
                    }
                });
                if managed {
                    ui.add(egui::Label::new(RichText::new(&about).font(crate::theme::mono(11.5)).color(t.text_dim)).truncate()).on_hover_text(&about);
                } else {
                    ui.add(egui::Label::new(RichText::new(&about).color(t.text_dim).size(11.5)).wrap());
                }
                // A setup that is running or stopped halfway says so; a finished one, what it has.
                let (line, color) = if !route.is_empty() && !installed {
                    (text("text"), t.warning)
                } else if managed || route == "existing" {
                    (format!("{models} {} · {}", tr("recommended models installed"), tr("Model Folders lists every model file")), t.text_faint)
                } else {
                    (String::new(), t.text_faint)
                };
                if !line.is_empty() {
                    ui.add(egui::Label::new(RichText::new(line).color(color).size(11.0)).wrap());
                }
                // An engine older than the one this version installs: said here, with the button.
                if let Some(to) = update.as_deref() {
                    let line = format!("{} {to}. {}", tr("This version of PhotoCraft uses ComfyUI"), tr("Some models need the newer engine."));
                    ui.add(egui::Label::new(RichText::new(line).color(t.warning).size(11.5)).wrap());
                }
            });
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if managed {
                if update.is_some()
                    && widgets::primary_button(ui, tr("Update Engine"), 130.0)
                        .on_hover_text(tr("Download the newer engine and switch to it. Your models stay, and the older engine is removed once the new one runs"))
                        .clicked()
                {
                    f.insert(ACTION.into(), json!("setupUpdate"));
                }
                if widgets::secondary_button(ui, tr("Repair"), 80.0)
                    .on_hover_text(tr("Check every installed file against its checksum, and download again what is damaged or missing"))
                    .clicked()
                {
                    f.insert(ACTION.into(), json!("setupRepair"));
                }
                if widgets::secondary_button(ui, tr("Remove Local AI…"), 150.0).on_hover_text(tr("Delete the engine and the models PhotoCraft downloaded")).clicked() {
                    f.insert(ACTION.into(), json!("setupRemove"));
                }
            } else {
                let open = if route.is_empty() { widgets::primary_button(ui, tr("Set Up Local AI…"), 150.0) } else { widgets::secondary_button(ui, tr("Set Up Local AI…"), 150.0) };
                if open
                    .on_hover_text(tr("Opens the setup wizard: it installs ComfyUI and the recommended models for you. These preferences are saved first"))
                    .clicked()
                {
                    f.insert(ACTION.into(), json!("setup"));
                }
            }
        });
    });
}

/// Engine: the ComfyUI that runs local models, how PhotoCraft reaches it, and how it starts it.
fn server_page(ui: &mut egui::Ui, ai: &mut Map<String, Value>, f: &mut Map<String, Value>) {
    let t = Tokens::get(ui.ctx());
    let busy = f.get(JOB).is_some();
    // As wide as the dialog lets it be: it follows the dialog when that is resized.
    let width = ui.available_width();
    ui.scope(|ui| {
        ui.set_max_width(width);
        ui.add(
            egui::Label::new(
                RichText::new(tr("Local models are run by ComfyUI, the engine. PhotoCraft sends it the workflow and collects the image; it can also start it for you, hidden."))
                    .color(t.text_dim),
            )
            .wrap(),
        );
    });
    ui.add_space(10.0);
    let setup = f.get(SETUP).cloned().unwrap_or(Value::Null);
    let managed = setup.get("managed").and_then(Value::as_bool) == Some(true);
    if setup.get("available").and_then(Value::as_bool) == Some(true) {
        engine_card(ui, &setup, f, width);
        // "I'll Set It Up Myself" (the wizard's and the AI Gen panel's), and the way back: only
        // where it means something, before a setup of the app's own or once it is ticked.
        let mut myself = ai.get("setupManual").and_then(Value::as_bool).unwrap_or(false);
        if myself || setup.get("installed").and_then(Value::as_bool) != Some(true) {
            ui.add_space(6.0);
            widgets::checkbox(ui, &mut myself, tr("I set up local AI myself")).on_hover_text(tr(
                "Ticked, the AI Gen panel doesn't offer the setup wizard and takes your ComfyUI, connected below, as set up. File › Set Up Local AI… still opens the wizard",
            ));
            ai.insert("setupManual".into(), json!(myself));
        }
        ui.add_space(14.0);
    }
    widgets::section_label(ui, tr("Connection"));
    ui.add_space(2.0);
    egui::Grid::new("ai-server").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
        label(ui, "Address");
        ui.horizontal(|ui| {
            let mut url = text_of(ai, "comfyUrl");
            widgets::show_text(ui, "ai-comfy-url", 240.0, widgets::plain("Address", &mut url).placeholder("http://127.0.0.1:8188"));
            ai.insert("comfyUrl".into(), json!(url));
            let connect = ui.add_enabled_ui(!busy, |ui| widgets::secondary_button(ui, tr("Connect"), 80.0)).inner;
            if connect.on_hover_text(tr("Check the server (starting it if that is switched on below) and read the model files it has")).clicked() {
                f.insert(ACTION.into(), json!("connect"));
            }
        });
        ui.end_row();
        label(ui, "");
        status_line(ui, f, "The portable build of ComfyUI listens on port 8188, ComfyUI Desktop on port 8000.", 420.0);
        ui.end_row();
        label(ui, "Give up after");
        let mut secs = ai.get("timeoutSeconds").and_then(Value::as_u64).unwrap_or(600);
        ui.add(egui::DragValue::new(&mut secs).range(10..=3600).suffix(" s").custom_parser(widgets::parse_num))
            .on_hover_text(tr("A generation that takes longer than this is stopped. Raise it for large models that load slowly"));
        ai.insert("timeoutSeconds".into(), json!(secs));
        ui.end_row();
    });

    // ----- starting it -----
    ui.add_space(12.0);
    widgets::section_label(ui, tr("Starting the engine"));
    ui.add_space(2.0);
    let mut autostart = ai.get("comfyAutostart").and_then(Value::as_bool).unwrap_or(false);
    widgets::checkbox(ui, &mut autostart, tr("Start ComfyUI when a local model needs it and it isn't running"));
    ai.insert("comfyAutostart".into(), json!(autostart));
    // Starting it with the app is starting it before it is needed: it needs the box above.
    let mut with_app = ai.get("comfyStartWithApp").and_then(Value::as_bool).unwrap_or(false);
    ui.horizontal(|ui| {
        ui.add_space(24.0);
        ui.add_enabled_ui(autostart, |ui| widgets::checkbox(ui, &mut with_app, tr("Also start it when PhotoCraft starts, so it is ready sooner")))
            .inner
            .on_hover_text(tr("ComfyUI starts in the background as PhotoCraft opens, with its progress in the status bar, so the first local generation doesn't wait for it"))
            .on_disabled_hover_text(tr("Needs \"Start ComfyUI when a local model needs it\""));
    });
    ai.insert("comfyStartWithApp".into(), json!(with_app));
    ui.scope(|ui| {
        ui.set_max_width(width);
        ui.add(
            egui::Label::new(
                RichText::new(tr("A ComfyUI that is already running (ComfyUI Desktop, for example) is used as it is and left running. One that PhotoCraft starts runs hidden, on the port of the address above, and is stopped when PhotoCraft quits."))
                    .color(t.text_faint)
                    .size(11.0),
            )
            .wrap(),
        );
    });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let started = f.get(STARTED).and_then(Value::as_bool).unwrap_or(false);
        let stop = ui.add_enabled_ui(started && !busy, |ui| widgets::secondary_button(ui, tr("Stop Server"), 100.0)).inner;
        if stop.on_hover_text(tr("Stop the ComfyUI that PhotoCraft started")).on_disabled_hover_text(tr("PhotoCraft has not started a ComfyUI")).clicked() {
            f.insert(ACTION.into(), json!("stop"));
        }
        let state = if started { tr("Running, started by PhotoCraft") } else { tr("Not started by PhotoCraft") };
        ui.label(RichText::new(state).color(t.text_faint).size(11.5));
    });
    ui.add_space(8.0);
    // How it is started. The setup fills these in for its own engine, so there they are folded
    // away: they are for starting another ComfyUI.
    if managed {
        egui::CollapsingHeader::new(RichText::new(tr("Launch settings")).color(t.text_dim)).id_salt("ai-launch-settings").default_open(false).show(ui, |ui| {
            ui.label(RichText::new(tr("Filled in by the setup for its engine. Change them only to start another ComfyUI.")).color(t.text_faint).size(11.0));
            ui.add_space(4.0);
            launch_settings(ui, ai, f, busy);
        });
    } else {
        launch_settings(ui, ai, f, busy);
    }
    // What Find, Browse or Stop did, where the eye is: right under the buttons.
    if let Some(status) = f.get(LAUNCH_STATUS).and_then(Value::as_object) {
        let error = status.get("error").and_then(Value::as_bool).unwrap_or(false);
        let text = status.get("text").and_then(Value::as_str).unwrap_or("");
        ui.add_space(2.0);
        ui.scope(|ui| {
            ui.set_max_width(520.0);
            if error {
                widgets::error_card(ui, text);
            } else {
                ui.add(egui::Label::new(RichText::new(text).color(t.text_dim).size(11.5)).wrap().selectable(true));
            }
        });
    }
    // What the server offers, once it has been read.
    if let Some(files) = f.get(FILES).and_then(Value::as_object) {
        ui.add_space(10.0);
        let count = |folder: &str| files.get(folder).and_then(Value::as_array).map_or(0, Vec::len);
        ui.label(
            RichText::new(format!(
                "{}: {} {}, {} {}, {} {}, {} {}, {} {}",
                tr("On the server"),
                count("diffusion_models"),
                tr("diffusion models"),
                count("checkpoints"),
                tr("checkpoints"),
                count("text_encoders"),
                tr("text encoders"),
                count("vae"),
                tr("VAEs"),
                count("loras"),
                tr("LoRAs"),
            ))
            .color(t.text_faint)
            .size(11.0),
        );
    }
}

/// The Python, folder and arguments ComfyUI is started with, and Find Installation.
fn launch_settings(ui: &mut egui::Ui, ai: &mut Map<String, Value>, f: &mut Map<String, Value>, busy: bool) {
    let mut launch = ai.get("comfyLaunch").and_then(Value::as_object).cloned().unwrap_or_default();
    egui::Grid::new("ai-launch").num_columns(2).spacing([14.0, 6.0]).show(ui, |ui| {
        // (key, title, tooltip, what Browse asks for)
        for (key, title, tip, browse) in [
            ("python", "Python", "The Python that has ComfyUI's packages: its virtual environment's, or the portable build's python_embeded", "browsePython"),
            ("folder", "Folder", "The folder ComfyUI is started in: the one with main.py, unless the arguments name the script with a path", "browseScript"),
        ] {
            label(ui, title);
            ui.horizontal(|ui| {
                let mut v = text_of(&launch, key);
                // "Not set", not a sample path: a sample reads as if the field were filled in.
                widgets::show_text(ui, ("ai-launch", key), 300.0, widgets::plain(title, &mut v).placeholder(tr("Not set"))).response.on_hover_text(tr(tip));
                launch.insert(key.into(), json!(v));
                // Python has no file type to filter by outside Windows: there the path is typed.
                if (key != "python" || cfg!(windows)) && ui.add_enabled_ui(!busy, |ui| widgets::secondary_button(ui, tr("Browse…"), 72.0)).inner.clicked() {
                    f.insert(ACTION.into(), json!(browse));
                }
            });
            ui.end_row();
        }
        label(ui, "Arguments");
        let mut v = text_of(&launch, "args");
        widgets::show_text(ui, "ai-launch-args", 380.0, widgets::plain("Arguments", &mut v).lines(3).placeholder(tr("Not set (main.py)")))
            .response
            .on_hover_text(tr("The script and its options, as on ComfyUI's command line. Leave out --port: the address above decides it"));
        // One line: a pasted command line with line breaks is still one command.
        launch.insert("args".into(), json!(v.replace(['\r', '\n'], " ")));
        ui.end_row();
    });
    ai.insert("comfyLaunch".into(), Value::Object(launch));
    ui.add_space(6.0);
    let find = ui.add_enabled_ui(!busy, |ui| widgets::secondary_button(ui, tr("Find Installation"), 130.0)).inner;
    if find
        .on_hover_text(tr("Fill these in: from the ComfyUI that is running now, or else from the one PhotoCraft or ComfyUI Desktop installed. For any other installation use Browse"))
        .clicked()
    {
        f.insert(ACTION.into(), json!("find"));
    }
}

/// API Keys: one per cloud provider, each in a card that says which of the listed models it is
/// for, where to make one (a link to the provider's page) and what to know before doing so.
fn keys_page(ui: &mut egui::Ui, ai: &Map<String, Value>, f: &mut Map<String, Value>) {
    let t = Tokens::get(ui.ctx());
    let mut keys = f.get(KEYS).and_then(Value::as_object).cloned().unwrap_or_default();
    let focus = f.get(KEY_FOCUS).and_then(Value::as_str).unwrap_or("").to_string();
    let mut focus_once = f.get(KEY_FOCUS_ONCE).and_then(Value::as_bool).unwrap_or(false);
    let models: Vec<Model> = ai.get("models").and_then(Value::as_array).into_iter().flatten().filter_map(model_of).collect();
    // As wide as the dialog lets it be: it follows the dialog when that is resized.
    let width = ui.available_width();
    let mut open = None;
    ui.scope(|ui| {
        ui.set_max_width(width);
        ui.add(
            egui::Label::new(
                RichText::new(tr(
                    "Cloud models run on their provider's servers, which bill what they make to your account there. Each provider needs its own key: make one on its site and paste it here.",
                ))
                .color(t.text_dim),
            )
            .wrap(),
        );
    });
    ui.add_space(8.0);
    let enhancer = ai.get("enhance").and_then(|e| e.get("provider")).and_then(Value::as_str).and_then(TextProvider::from_key).unwrap_or_default();
    let enhancing = tr("Prompt Enhancement");
    for p in Provider::ALL.into_iter().filter(|p| !p.is_local()) {
        let mut names: Vec<&str> = models.iter().filter(|m| m.provider == p).map(|m| m.name.as_str()).collect();
        // OpenAI, xAI and Gemini also enhance prompts with the same key.
        if enhancer.image_provider() == Some(p) {
            names.push(enhancing);
        }
        let used = if names.is_empty() { tr("None of the listed models uses it.").to_string() } else { format!("{} {}", tr("For:"), names.join(", ")) };
        if let Some(url) = key_card(ui, &mut keys, p.key(), p.label(), key_source(p), &used, focus == p.key(), &mut focus_once, width) {
            open = Some(url);
        }
        ui.add_space(8.0);
    }
    // The keys only prompt enhancement uses.
    for p in TextProvider::ALL.into_iter().filter(|p| p.image_provider().is_none()) {
        let used = if p == enhancer { format!("{} {enhancing}", tr("For:")) } else { tr("Used for Prompt Enhancement when it is chosen there.").to_string() };
        if let Some(url) = key_card(ui, &mut keys, p.key(), tr(p.label()), p.key_source(), &used, focus == p.key(), &mut focus_once, width) {
            open = Some(url);
        }
        ui.add_space(8.0);
    }
    f.insert(KEYS.into(), Value::Object(keys));
    f.insert(KEY_FOCUS_ONCE.into(), json!(focus_once));
    if let Some(url) = open {
        f.insert(OPEN_URL.into(), json!(url));
    }
    ui.label(
        RichText::new(tr("Keys are stored on this computer, apart from the preferences, and are sent only to their provider.")).color(t.text_faint).size(11.0),
    );
    let mut variables: Vec<&str> = Provider::ALL.into_iter().filter_map(Provider::key_env).collect();
    variables.extend(TextProvider::ALL.into_iter().filter(|p| p.image_provider().is_none()).map(TextProvider::key_env).filter(|name| !name.is_empty()));
    ui.scope(|ui| {
        ui.set_max_width(width);
        let text = format!("{} {}", tr("Without a saved key, a provider's environment variable is used:"), variables.join(", "));
        ui.add(egui::Label::new(RichText::new(text).color(t.text_faint).size(11.0)).wrap());
    });
}

/// One provider's API key: whether it has one, where to get one, and a field to paste it in.
/// `name` is the key's name in the dialog's `KEYS` (`{name}`, `{name}Saved`, `{name}Remove`);
/// `front` outlines it (the page was opened for it), and with `focus_once` the field takes the
/// focus. Returns the address to open when its link was clicked. Without an address for new keys (the user's own
/// server) there is no link, and no key is as good as one.
#[allow(clippy::too_many_arguments)]
pub(super) fn key_card(
    ui: &mut egui::Ui,
    keys: &mut Map<String, Value>,
    name: &str,
    label: &str,
    (url, host, note): (&'static str, &'static str, &'static str),
    used: &str,
    front: bool,
    focus_once: &mut bool,
    width: f32,
) -> Option<&'static str> {
    let t = Tokens::get(ui.ctx());
    let saved = keys.get(&format!("{name}Saved")).and_then(Value::as_bool).unwrap_or(false);
    let mut key = text_of(keys, name);
    let mut remove = keys.get(&format!("{name}Remove")).and_then(Value::as_bool).unwrap_or(false);
    let mut open = None;
    let stroke = if front { egui::Stroke::new(1.5, t.accent) } else { egui::Stroke::new(1.0, t.card_border) };
    let card = egui::Frame::new().fill(t.card).stroke(stroke).corner_radius(t.radius).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
        ui.set_width(width - 26.0);
        // The provider, whether it has a key, and where to get one.
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).font(crate::theme::medium(13.0)).color(t.text));
            let (state, color) = match key_state(&key, saved, remove, &t) {
                _ if url.is_empty() && !saved && key.trim().is_empty() => (tr("No key (optional)"), t.text_faint),
                state => state,
            };
            ui.label(RichText::new(state).color(color).size(11.0));
            if url.is_empty() {
                return;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let icon = crate::ai_widgets::icon_button(ui, "external-link", 18.0, false, url);
                let link = ui.add(
                    egui::Label::new(RichText::new(format!("{} {host}", tr("Get a key at"))).color(t.accent_text).size(11.5).underline()).sense(egui::Sense::click()),
                );
                if icon.clicked() || link.on_hover_text(url).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    open = Some(url);
                }
            });
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let hint = if saved { tr("Saved. Paste a new key to replace it") } else { tr("Paste your API key") };
            let field_width = if saved { ui.available_width() - 90.0 } else { ui.available_width() };
            let named = craft::ui::text::TextField::new(format!("{label} {}", tr("API key")), craft::ui::contract::Bind::bound(&mut key));
            let mut field = named.masked().placeholder(hint);
            if front && *focus_once {
                field = field.request_focus(craft::ui::runtime::focus::FocusRequest::Take);
            }
            let field = widgets::show_text(ui, ("ai-key", name), field_width.max(120.0), field);
            if front && *focus_once {
                field.response.scroll_to_me(Some(egui::Align::Center));
            }
            if saved {
                widgets::checkbox(ui, &mut remove, tr("Remove"));
            }
        });
        ui.add_space(4.0);
        ui.add(egui::Label::new(RichText::new(used).color(t.text_dim).size(11.0)).wrap());
        ui.add(egui::Label::new(RichText::new(tr(note)).color(t.text_faint).size(11.0)).wrap());
    });
    if front && *focus_once {
        card.response.scroll_to_me(Some(egui::Align::Center));
        *focus_once = false;
    }
    keys.insert(name.into(), json!(key));
    keys.insert(format!("{name}Remove"), json!(remove));
    open
}

/// What a key card says of its key: typed and waiting for OK, to be removed, saved, or none.
pub(super) fn key_state(typed: &str, saved: bool, remove: bool, t: &Tokens) -> (&'static str, egui::Color32) {
    if !typed.trim().is_empty() {
        (tr("Saved when you press OK"), t.text_dim)
    } else if saved && remove {
        (tr("Removed when you press OK"), t.warning)
    } else if saved {
        (tr("Key saved"), t.accent_text)
    } else {
        (tr("No key"), t.warning)
    }
}

/// A filter of the model list: a small pill with the filter's name and how many models it lists.
fn filter_chip(ui: &mut egui::Ui, text: &str, on: bool) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let color = if on { t.text } else { t.text_dim };
    let galley = ui.painter().layout_no_wrap(text.to_owned(), egui::FontId::proportional(11.5), color);
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 18.0, 20.0), egui::Sense::click());
    let radius = rect.height() / 2.0;
    if on {
        ui.painter().rect_filled(rect, radius, t.row_selected);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, radius, t.hover);
    } else {
        ui.painter().rect_stroke(rect, radius, egui::Stroke::new(1.0, t.field_border), egui::StrokeKind::Inside);
    }
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
    resp
}

/// Add the recommended models ([`Model::defaults`]) the draft doesn't list: a cloud model by its
/// provider and model id, a local one by what model its file is. Returns how many were added.
fn restore_defaults(ai: &mut Map<String, Value>, f: &mut Map<String, Value>) -> usize {
    let mut added = 0;
    for wanted in Model::defaults() {
        let listed = ai.get("models").and_then(Value::as_array).into_iter().flatten().filter_map(model_of).any(|m| {
            if wanted.provider.is_local() {
                photocraft_aigen::detect::same_variant(&m, &wanted)
            } else {
                m.provider == wanted.provider && m.api_model.trim() == wanted.api_model
            }
        });
        if !listed {
            push_model(ai, f, wanted);
            added += 1;
        }
    }
    added
}

/// A switch: on or off at a click, drawn as one in every theme (the shared toggle is a
/// checkbox in the Pro themes).
fn switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let (rect, mut resp) = ui.allocate_exact_size(vec2(30.0, 17.0), egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let how_on = ui.ctx().animate_bool(resp.id, *on);
    let radius = rect.height() / 2.0;
    ui.painter().rect_filled(rect, radius, if *on { t.accent } else { t.field_border });
    if resp.hovered() {
        ui.painter().rect_stroke(rect, radius, egui::Stroke::new(1.0, t.text_faint), egui::StrokeKind::Outside);
    }
    let x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
    ui.painter().circle_filled(egui::pos2(x, rect.center().y), radius - 2.0, egui::Color32::WHITE);
    resp
}

/// One kind of model in the summary at the top of Manage Models: its name, how many there are,
/// and a switch that offers the kind in the AI Gen panel or leaves it out. What the kind is, and
/// what is worth knowing about it now, is the tooltip.
fn kind_switch(ui: &mut egui::Ui, ai: &mut Map<String, Value>, key: &str, title: &str, count: usize, tip: &str) {
    let t = Tokens::get(ui.ctx());
    let mut shown = ai.get(key).and_then(Value::as_bool).unwrap_or(true);
    let name = ui.label(RichText::new(tr(title)).color(if shown { t.text } else { t.text_faint }));
    let number = ui.label(RichText::new(count.to_string()).color(t.text_faint));
    let toggle = switch(ui, &mut shown);
    for resp in [name, number, toggle] {
        resp.on_hover_text(tip);
    }
    ai.insert(key.into(), json!(shown));
}

/// Move the model at `from` to where the model at `to` is (both positions in the draft's list),
/// the ones between shifting by one: how a model is moved up or down past its neighbour in the
/// list on screen, whatever the list is narrowed to.
fn move_model(models: &mut Vec<Value>, from: usize, to: usize) {
    if from < models.len() && to < models.len() && from != to {
        let model = models.remove(from);
        models.insert(to, model);
    }
}

/// Put the draft's models in the recommended order ([`Settings::sort_recommended`]): cloud first,
/// each kind best and newest first. Entries that don't read as models keep their place at the end.
fn sort_recommended(models: &mut Vec<Value>) {
    let (mut known, unread): (Vec<(Model, Value)>, Vec<Value>) = {
        let mut known = Vec::new();
        let mut unread = Vec::new();
        for v in models.drain(..) {
            match model_of(&v) {
                Some(m) => known.push((m, v)),
                None => unread.push(v),
            }
        }
        (known, unread)
    };
    known.sort_by_key(|(m, _)| (m.provider.is_local(), m.rank()));
    models.extend(known.into_iter().map(|(_, v)| v).chain(unread));
}

/// Local models pick files from the server's lists, and which can run depends on them: read them
/// once a dialog, when the server is on this machine (it answers or refuses at once; a remote one
/// waits for Connect). Never starts a server.
fn peek_local_server(ai: &Map<String, Value>, f: &mut Map<String, Value>) {
    if f.get(FILES).is_none() && f.get(STATUS).is_none() && f.get(AUTO).is_none() {
        f.insert(AUTO.into(), json!(true));
        let url = text_of(ai, "comfyUrl");
        if url.contains("//127.0.0.1") || url.contains("//localhost") || url.contains("//[::1]") {
            f.insert(ACTION.into(), json!("peek"));
        }
    }
}

/// Manage Models: what is set up (cloud and local models, each with a switch for the AI Gen
/// panel), then every model in one list in the panel's order (cloud, then local), narrowed by
/// what the models are used for, and the selected one's settings beside it, down to `bottom`.
fn models_page(ui: &mut egui::Ui, ai: &mut Map<String, Value>, f: &mut Map<String, Value>, bottom: f32) {
    let t = Tokens::get(ui.ctx());
    peek_local_server(ai, f);
    let mut filter = Filter::from_key(f.get(FILTER).and_then(Value::as_str).unwrap_or(""));
    let page = ui.available_width();
    let page_right = ui.cursor().left() + page;

    // ----- what is set up, and Add Model -----
    let count =
        |local: bool| ai.get("models").and_then(Value::as_array).map_or(0, |ms| ms.iter().filter(|m| m.is_object() && is_local_model(m) == local).count());
    let (clouds, locals) = (count(false), count(true));
    // Which models can run now, and why the others can't.
    let standing = Standing::of(ai, f);
    // A cloud model without its key can't run: say so here.
    let missing: Vec<Provider> = Provider::ALL
        .into_iter()
        .filter(|p| !p.is_local() && !standing.keyed.contains(p))
        .filter(|p| ai.get("models").and_then(Value::as_array).is_some_and(|ms| ms.iter().any(|m| text_of_value(m, "provider") == p.key())))
        .collect();
    // What the last Connect / Scan said about the server.
    let status = f
        .get(STATUS)
        .and_then(Value::as_object)
        .map(|status| (status.get("text").and_then(Value::as_str).unwrap_or("").to_string(), status.get("error").and_then(Value::as_bool).unwrap_or(false)));
    let off = tr("Switched off, they are left out of the AI Gen panel's model lists; they stay set up.");
    let cloud_tip =
        format!("{} {off}", tr("Cloud models are run by their provider with your API key, and billed by it for each image. Best quality; nothing to install."));
    let local_tip = format!("{} {}. {off}", tr("Local models are run on this computer by ComfyUI, free of charge, at"), text_of(ai, "comfyUrl"));
    let add_width = 132.0;
    ui.horizontal(|ui| {
        kind_switch(ui, ai, "showCloud", "Cloud models", clouds, &cloud_tip);
        ui.add_space(18.0);
        kind_switch(ui, ai, "showLocal", "Local models", locals, &local_tip);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let add = widgets::primary_button(ui, &format!("+ {}", tr("Add Model")), add_width);
            egui::Popup::menu(&add).show(|ui| {
                widgets::menu_scroll(ui, |ui| {
                    for (heading, presets) in add_presets() {
                        ui.label(RichText::new(tr(heading)).color(t.text_faint).size(11.0));
                        for (title, preset) in presets {
                            if ui.button(title).clicked() {
                                push_model(ai, f, preset);
                                // Whatever the list was narrowed to, the new model is in view.
                                filter = Filter::All;
                                ui.close();
                            }
                        }
                        ui.add_space(4.0);
                    }
                });
            });
        });
    });
    // What needs doing before a model can run is said in the open, not in a tooltip: a provider
    // without its key, a server that could not be read.
    if let Some(first) = missing.first().copied() {
        let names: Vec<&str> = missing.iter().map(|p| p.label()).collect();
        let mut add = false;
        ui.scope(|ui| {
            ui.set_max_width(page);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.add(egui::Label::new(RichText::new(format!("{}: {}.", tr("No API key yet for"), names.join(", "))).color(t.warning).size(11.5)));
                let link = ui.add(egui::Label::new(RichText::new(tr("Add API keys…")).color(t.accent_text).size(11.5).underline()).sense(egui::Sense::click()));
                add = link.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
            });
        });
        if add {
            go_to_key(f, first);
        }
    }
    if let Some((text, true)) = &status {
        ui.scope(|ui| {
            ui.set_max_width(page);
            widgets::error_card(ui, text);
        });
    }
    ui.add_space(8.0);

    // ----- the filters -----
    let mut models = ai.get("models").and_then(Value::as_array).cloned().unwrap_or_default();
    let parsed: Vec<Option<Model>> = models.iter().map(model_of).collect();
    // Each model's group: where it runs from, by the files of the folders the Model Folders page
    // lists; or that it isn't installed.
    let (internal, external) = folders::files_by_origin(f);
    let existing = f.get(SETUP).and_then(|s| s.get("route")).and_then(Value::as_str) == Some("existing");
    let groups: Vec<Group> = parsed
        .iter()
        .map(|m| match m {
            Some(m) => {
                let installed = !matches!(standing.missing(m), Some(Missing::Files(_) | Missing::NoLocalAi(_)));
                Group::of(m, installed, &internal, &external, existing)
            }
            None => Group::Internal,
        })
        .collect();
    let lists = |filter: Filter, i: usize| models.get(i).is_some_and(Value::is_object) && filter.shows(parsed.get(i).and_then(Option::as_ref));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for x in Filter::ALL {
            let count = (0..models.len()).filter(|&i| lists(x, i)).count();
            if filter_chip(ui, &format!("{}  {count}", tr(x.title())), filter == x).clicked() {
                filter = x;
            }
        }
    });
    ui.scope(|ui| {
        ui.set_max_width(page);
        ui.add(egui::Label::new(RichText::new(tr(filter.hint())).color(t.text_faint).size(11.0)).wrap());
    });
    ui.add_space(6.0);

    // The groups in their order, each with its models in the order of the settings (the panel's
    // order); a folded group shows its header alone.
    let mut collapsed: Vec<String> =
        ai.get("listCollapsed").and_then(Value::as_array).map(|l| l.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
    let folded = |g: Group, collapsed: &[String]| collapsed.iter().any(|c| c == g.key());
    let members = |g: Group| (0..models.len()).filter(|&i| lists(filter, i) && groups.get(i) == Some(&g)).collect::<Vec<usize>>();
    let by_group: Vec<(Group, Vec<usize>)> = Group::ALL.into_iter().map(|g| (g, members(g))).filter(|(_, m)| !m.is_empty()).collect();
    let listed: Vec<usize> = by_group.iter().flat_map(|(_, m)| m.iter().copied()).collect();
    let shown: Vec<usize> = by_group.iter().filter(|(g, _)| !folded(*g, &collapsed)).flat_map(|(_, m)| m.iter().copied()).collect();
    // The selection is an index into all models: kept while the list holds it (a folded group
    // still does), else the first shown.
    let mut selected = f
        .get(SELECTED)
        .and_then(Value::as_u64)
        .map(|i| i as usize)
        .filter(|i| listed.contains(i))
        .or_else(|| shown.first().copied())
        .or_else(|| listed.first().copied());
    // The buttons under the list keep their row whatever the list holds.
    let footer = 34.0;
    let pane = (bottom - ui.cursor().top() - footer - 4.0).max(MIN_PANE_HEIGHT - footer);
    let files = known_files(f);
    let magic_state = magic::State::of(f);
    let (show_cloud, show_local) = (ai.get("showCloud").and_then(Value::as_bool).unwrap_or(true), ai.get("showLocal").and_then(Value::as_bool).unwrap_or(true));
    let mut remove = None;
    // A model moved up or down: (its position, the position of the neighbour it passes).
    let mut moved: Option<(usize, usize)> = None;
    // What a model that can't run asked to do about it (its row's button, or the banner's).
    let mut act: Option<Missing> = None;
    let selected_lack = selected.and_then(|i| parsed.get(i)).and_then(Option::as_ref).and_then(|m| standing.missing(m).map(|lack| (lack, m.clone())));
    if listed.is_empty() {
        let hint = match filter {
            Filter::All => "No models yet. Restore Defaults lists the recommended ones; Scan Server adds the ones your ComfyUI server has.",
            Filter::Create => "No text-to-image models yet. Restore Defaults lists the recommended ones.",
            Filter::Edit => "No editing models yet. Scan Server adds the ones your ComfyUI server has; cloud models edit too.",
            Filter::Inpaint => "No inpainting models yet. Add one with Add Model, or tick Supports inpainting on a model.",
        };
        ui.label(RichText::new(tr(hint)).color(t.text_faint));
        ui.add_space(6.0);
    } else {
        ui.horizontal_top(|ui| {
            // ----- the list -----
            ui.vertical(|ui| {
                ui.set_width(list_width(ui));
                egui::ScrollArea::vertical().id_salt("ai-model-list").max_height(pane).auto_shrink([false, false]).show(ui, |ui| {
                    // The rows of a group touch, so its colour reads as one band.
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (n, (group, rows)) in by_group.iter().enumerate() {
                        if n > 0 {
                            ui.add_space(8.0);
                        }
                        let offered = if *group == Group::Cloud { show_cloud } else { show_local };
                        let is_folded = folded(*group, &collapsed);
                        let note = (!offered).then(|| tr("not offered in the panel"));
                        if group_header(ui, *group, rows.len(), is_folded, note).clicked() {
                            if is_folded {
                                collapsed.retain(|c| c != group.key());
                            } else {
                                collapsed.push(group.key().to_string());
                            }
                        }
                        if is_folded {
                            continue;
                        }
                        let tone = group.tone(&t);
                        for (at, &i) in rows.iter().enumerate() {
                        // The neighbours in its group: where Move Up and Move Down take it.
                        let (above, below) = (at.checked_sub(1).and_then(|a| rows.get(a)).copied(), rows.get(at + 1).copied());
                        let model = parsed.get(i).and_then(Option::as_ref);
                        // Can it run? A cloud model needs its key, a local one its files.
                        let lack = model.and_then(|m| standing.missing(m));
                        let Some(m) = models.get_mut(i).and_then(Value::as_object_mut) else { continue };
                        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), egui::Sense::click());
                        let on = selected == Some(i);
                        // The group's colour, weaker than its header's; the last row rounds it off.
                        let r = t.radius_sm as u8;
                        let corners = if at + 1 == rows.len() { egui::CornerRadius { nw: 0, ne: 0, sw: r, se: r } } else { egui::CornerRadius::ZERO };
                        ui.painter().rect_filled(rect, corners, tone.gamma_multiply(0.07));
                        if on {
                            ui.painter().rect_filled(rect, t.radius_sm, t.row_selected);
                        } else if resp.hovered() {
                            ui.painter().rect_filled(rect, t.radius_sm, t.hover);
                        }
                        if resp.clicked() {
                            selected = Some(i);
                        }
                        let side = |x: f32| egui::Rect::from_min_size(egui::pos2(x, rect.top()), vec2(22.0, rect.height()));
                        let mut check =
                            ui.new_child(egui::UiBuilder::new().max_rect(side(rect.left() + 4.0)).layout(egui::Layout::left_to_right(egui::Align::Center)));
                        let mut enabled = m.get("enabled").and_then(Value::as_bool).unwrap_or(true);
                        let offer = format!("{} {}", tr("Offer in the AI Gen panel:"), text_of(m, "name"));
                        // One that can't run can't be offered: its box is off and greyed, and its
                        // own choice is kept for when it can run.
                        if lack.is_none() {
                            widgets::checkbox_named(&mut check, &mut enabled, "", &offer).on_hover_text(tr("Show in the AI Gen panel"));
                            m.insert("enabled".into(), json!(enabled));
                        } else {
                            let mut off = false;
                            check
                                .add_enabled_ui(false, |ui| widgets::checkbox_named(ui, &mut off, "", &offer))
                                .inner
                                .on_disabled_hover_text(tr("It can't run yet, so the AI Gen panel doesn't offer it"));
                        }
                        let name = text_of(m, "name");
                        // The way to make it run is always in view: it is what the row waits for.
                        // The row's own buttons show on the row in use, so a long list stays
                        // quiet: remove on the row under the pointer, and on the selected row the
                        // two that move it up and down the list (the order of the panel's list).
                        let fix = lack.as_ref().and_then(|lack| missing_action(lack, &name).map(|(icon, tip)| (lack, icon, tip)));
                        let mut used = 0.0;
                        if on || resp.hovered() || fix.is_some() {
                            let mut tools = ui.new_child(
                                egui::UiBuilder::new()
                                    .max_rect(egui::Rect::from_min_max(
                                        egui::pos2(rect.left() + 30.0, rect.top()),
                                        egui::pos2(rect.right() - 4.0, rect.bottom()),
                                    ))
                                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
                            );
                            tools.spacing_mut().item_spacing.x = 0.0;
                            if let Some((lack, icon, tip)) = &fix {
                                if crate::ai_widgets::icon_button(&mut tools, icon, 20.0, false, tip).clicked() {
                                    act = Some((*lack).clone());
                                }
                                used += 24.0;
                            }
                            if on || resp.hovered() {
                                if crate::ai_widgets::icon_button(&mut tools, "trash", 20.0, false, tr("Remove this model")).clicked() {
                                    remove = Some(i);
                                }
                                used += 24.0;
                            }
                            if on {
                                let down = tools
                                    .add_enabled_ui(below.is_some(), |ui| {
                                        crate::ai_widgets::icon_button(ui, "chevron-down", 20.0, false, tr("Move down: later in the AI Gen panel's model list"))
                                    })
                                    .inner;
                                let up = tools
                                    .add_enabled_ui(above.is_some(), |ui| {
                                        crate::ai_widgets::icon_button(ui, "chevron-up", 20.0, false, tr("Move up: earlier in the AI Gen panel's model list"))
                                    })
                                    .inner;
                                if let (true, Some(to)) = (down.clicked(), below) {
                                    moved = Some((i, to));
                                }
                                if let (true, Some(to)) = (up.clicked(), above) {
                                    moved = Some((i, to));
                                }
                                used += 40.0;
                            }
                        }
                        let width = (rect.width() - 34.0 - used).max(20.0);
                        let line = |text: String, size: f32, color: egui::Color32| {
                            let mut job = egui::text::LayoutJob::simple_singleline(text, egui::FontId::proportional(size), color);
                            job.wrap = egui::text::TextWrapping::truncate_at_width(width);
                            ui.painter().layout_job(job)
                        };
                        let color = if enabled && lack.is_none() { t.text } else { t.text_faint };
                        let title = line(name.clone(), 12.5, color);
                        // What it is used for; or why it can't run yet.
                        let (caption, caption_color) = match (&lack, model) {
                            (Some(Missing::Key(p)), _) => (format!("{} {}", tr("Needs an API key from"), p.label()), t.warning),
                            (Some(Missing::Files(_)), _) => (tr("Not installed").to_string(), t.warning),
                            (Some(Missing::NoLocalAi(_)), _) => (tr("Local AI is not set up").to_string(), t.warning),
                            (None, Some(model)) => (uses(model).into_iter().map(tr).collect::<Vec<_>>().join(" · "), t.text_faint),
                            (None, None) => (String::new(), t.text_faint),
                        };
                        let under = line(caption.clone(), 10.5, caption_color);
                        let elided = title.elided || under.elided;
                        ui.painter().galley(egui::pos2(rect.left() + 30.0, rect.top() + 4.0), title, color);
                        ui.painter().galley(egui::pos2(rect.left() + 30.0, rect.top() + 20.0), under, caption_color);
                        if let (Some(Missing::Files(None)), Some(model)) = (&lack, model) {
                            resp.on_hover_text(format!(
                                "{name}\n{}: {}. {}",
                                tr("The ComfyUI server doesn't list"),
                                model.main_file(),
                                tr("Download it, press Scan Server, or choose another file")
                            ));
                        } else if elided {
                            resp.on_hover_text(format!("{name}\n{caption}"));
                        }
                        }
                    }
                });
            });
            widgets::vline(ui, pane);
            // ----- the selected model -----
            ui.vertical(|ui| {
                egui::ScrollArea::vertical().id_salt("ai-model-settings").max_height(pane).auto_shrink([false, false]).show(ui, |ui| {
                    if let Some((lack, model)) = &selected_lack
                        && missing_banner(ui, lack, model)
                    {
                        act = Some(lack.clone());
                    }
                    if let Some(m) = selected.and_then(|i| models.get_mut(i)).and_then(Value::as_object_mut) {
                        if model_settings(ui, m, files.as_ref(), selected.unwrap_or(0), &magic_state) {
                            magic::request(f);
                        }
                        ui.add_space(14.0);
                        if presets::settings_row(ui, m, selected.unwrap_or(0), f) {
                            f.insert(RESET.into(), json!(selected.unwrap_or(0)));
                        }
                        ui.add_space(6.0);
                    }
                });
            });
        });
    }
    if let Some(lack) = &act {
        act_on_missing(f, lack);
    }
    reset_question(ui.ctx(), &mut models, f, files.as_ref());
    presets::save_question(ui.ctx(), &mut models, f);
    // Local models whose files are nowhere the engine looks, which a recommended entry isn't.
    let stale: Vec<usize> = (0..models.len())
        .filter(|&i| {
            parsed.get(i).and_then(Option::as_ref).is_some_and(|m| {
                matches!(standing.missing(m), Some(Missing::Files(_)))
                    && !Model::defaults().iter().any(|d| d.id == m.id)
                    && !standing.catalog.iter().any(|w| w.get("id").and_then(Value::as_str) == Some(m.id.as_str()))
            })
        })
        .collect();
    if prune_question(ui.ctx(), &mut models, f, &stale) {
        selected = None;
    }
    if let Some((from, to)) = moved {
        move_model(&mut models, from, to);
        selected = Some(to);
    }
    if let Some(i) = remove.filter(|i| *i < models.len()) {
        models.remove(i);
        // Stay near where the removed model was: the one listed after it, else the one before.
        let at = shown.iter().position(|x| *x == i).unwrap_or(0);
        let neighbour = shown.get(at + 1).or_else(|| at.checked_sub(1).and_then(|before| shown.get(before)));
        selected = neighbour.map(|&x| if x > i { x - 1 } else { x });
    }

    // ----- under the list: what fills and orders it -----
    ui.add_space(6.0);
    let mut reorder = false;
    let mut restore = false;
    ui.horizontal(|ui| {
        if widgets::secondary_button(ui, tr("Scan Server"), 104.0)
            .on_hover_text(tr("Add a model for every text-to-image, inpainting and edit model file the ComfyUI server has, and point the listed models at the files it has of them"))
            .clicked()
        {
            f.insert(ACTION.into(), json!("detect"));
        }
        restore = widgets::secondary_button(ui, tr("Restore Defaults"), 128.0)
            .on_hover_text(tr("Add the recommended models that are missing from the list. Nothing is removed or changed"))
            .clicked();
        reorder = widgets::secondary_button(ui, tr("Recommended Order"), 150.0)
            .on_hover_text(tr("Put the models in the recommended order: the best and newest first, cloud models before local ones. The selected model's arrows move one model up or down"))
            .clicked();
        let prune = ui
            .add_enabled_ui(!stale.is_empty(), |ui| widgets::secondary_button(ui, tr("Remove Not Installed…"), 170.0))
            .inner
            .on_hover_text(tr("Remove the local models whose files are in none of the folders the engine reads (left over from another ComfyUI, say). Recommended models stay. It asks first"))
            .on_disabled_hover_text(tr("Every local model listed is installed, or recommended (those stay to be installed)"));
        if prune.clicked() {
            f.insert(PRUNE.into(), json!(true));
        }
        // What the server last said, on one line (all of it in the tooltip); an error is shown
        // whole at the top of the page instead.
        if let Some((text, false)) = &status {
            let mut job = egui::text::LayoutJob::simple_singleline(text.clone(), egui::FontId::proportional(11.5), t.text_faint);
            job.wrap = egui::text::TextWrapping::truncate_at_width((page_right - ui.cursor().left() - 8.0).max(0.0));
            ui.add(egui::Label::new(job)).on_hover_text(text);
        }
    });
    if reorder {
        let was = selected.and_then(|i| models.get(i)).cloned();
        sort_recommended(&mut models);
        selected = was.and_then(|was| models.iter().position(|m| *m == was));
        filter = Filter::All;
    }
    ai.insert("models".into(), Value::Array(models));
    if restore {
        let added = restore_defaults(ai, f);
        let text = if added == 0 { tr("The recommended models are all listed.").to_string() } else { format!("{added} {}", tr("recommended models added")) };
        f.insert(STATUS.into(), json!({"error": false, "text": text}));
        filter = Filter::All;
    } else {
        // A list that shows nothing keeps the selection for when it shows it again.
        if let Some(i) = selected {
            f.insert(SELECTED.into(), json!(i));
        }
    }
    f.insert(FILTER.into(), json!(filter.key()));
    ai.insert("listCollapsed".into(), json!(collapsed));
}

/// `m` with every setting as PhotoCraft sets it up, and no LoRAs; its id, name, presets and
/// whether it is offered stay. The defaults are those of the recommended model of its id; else what Scan
/// Server makes of its file (`files`: the server's, or the folders', by kind); else those of the
/// cloud model it is; else its architecture's, with its own model file.
fn defaults_for(m: &Model, files: Option<&Map<String, Value>>) -> Model {
    let file = m.main_file().to_string();
    let found = || {
        let folders: std::collections::BTreeMap<String, Vec<String>> = files.and_then(|f| serde_json::from_value(Value::Object(f.clone())).ok())?;
        photocraft_aigen::detect::detect(&folders).into_iter().find(|d| d.family == m.family && d.main_file() == file)
    };
    let base = Model::defaults()
        .into_iter()
        .find(|d| d.id == m.id)
        .or_else(|| if m.provider.is_local() { found() } else { None })
        .or_else(|| Model::cloud_presets().into_iter().find(|c| !m.provider.is_local() && c.provider == m.provider && c.api_model == m.api_model))
        .unwrap_or_else(|| Model { unet: m.unet.clone(), checkpoint: m.checkpoint.clone(), workflow: m.workflow.clone(), ..m.family.preset() });
    Model { id: m.id.clone(), name: m.name.clone(), enabled: m.enabled, provider: m.provider, loras: Vec::new(), presets: m.presets.clone(), ..base }
}

/// Reset to Defaults' question for the model `RESET` names: what goes back and what goes. Reset
/// puts [`defaults_for`] in its place and asks [`after_body`] to take its LoRAs out of the panel;
/// Cancel, Escape or a click outside drop it.
fn reset_question(ctx: &egui::Context, models: &mut [Value], f: &mut Map<String, Value>, files: Option<&Map<String, Value>>) {
    use widgets::{ButtonRole, DialogButton};
    let Some(i) = f.get(RESET).and_then(Value::as_u64).and_then(|i| usize::try_from(i).ok()) else { return };
    let Some(model) = models.get(i).and_then(model_of) else {
        f.remove(RESET);
        return;
    };
    let mut answer = None;
    let buttons = [DialogButton::new(ButtonRole::Default, tr("Reset"), 100.0), DialogButton::new(ButtonRole::Cancel, tr("Cancel"), 84.0)];
    let name = if model.name.trim().is_empty() { model.family.label().to_string() } else { model.name.clone() };
    let modal = egui::Modal::new(egui::Id::unique("ai-model-reset")).show(ctx, |ui| {
        let t = Tokens::get(ui.ctx());
        ui.set_max_width(460.0);
        ui.label(RichText::new(format!("{} {name}?", tr("Reset"))).font(crate::theme::semibold(15.0)));
        ui.add_space(4.0);
        widgets::hairline(ui);
        ui.add_space(8.0);
        let what = if model.provider.is_local() {
            tr("Every setting of this model goes back to its defaults, as PhotoCraft sets it up: its files, sampling, size and options, and its Speed LoRA.")
        } else {
            tr("Every setting of this model goes back to its defaults, as PhotoCraft sets it up: its model ID, quality, size and options.")
        };
        ui.add(egui::Label::new(what).wrap());
        ui.add_space(6.0);
        let loras = model.loras.len();
        let text = if loras == 0 {
            tr("It has no LoRAs to remove.").to_string()
        } else {
            format!("{} {loras} {}", tr("Its LoRAs are removed too:"), tr("from its settings and from the AI Gen panel. No files are deleted."))
        };
        ui.add(egui::Label::new(RichText::new(text).color(if loras == 0 { t.text_dim } else { t.warning })).wrap());
        ui.add_space(6.0);
        ui.add(egui::Label::new(RichText::new(tr("Its name, its presets and whether the AI Gen panel offers it stay. Cancel in Preferences undoes it.")).color(t.text_dim)).wrap());
        ui.add_space(12.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            answer = widgets::dialog_buttons(ui, &buttons);
        });
    });
    if modal.should_close() {
        answer = answer.or(Some(ButtonRole::Cancel));
    }
    match answer {
        Some(ButtonRole::Default) => {
            f.remove(RESET);
            if let (Some(slot), Ok(fresh)) = (models.get_mut(i), serde_json::to_value(defaults_for(&model, files))) {
                *slot = fresh;
            }
            f.insert(ACTION.into(), json!(format!("{PANEL_LORAS}{}", model.id)));
            f.insert(STATUS.into(), json!({"error": false, "text": format!("{name}: {}", tr("settings reset to their defaults"))}));
        }
        Some(_) => {
            f.remove(RESET);
        }
        None => {}
    }
}

/// Remove Not Installed's question: which models go (`stale`: their places in `models`), that
/// recommended ones stay and that no file is deleted. Remove takes them out of `models` (and asks
/// [`after_body`] to drop their LoRAs from the panel). Returns whether they went.
fn prune_question(ctx: &egui::Context, models: &mut Vec<Value>, f: &mut Map<String, Value>, stale: &[usize]) -> bool {
    use widgets::{ButtonRole, DialogButton};
    if f.get(PRUNE).is_none() {
        return false;
    }
    if stale.is_empty() {
        f.remove(PRUNE);
        return false;
    }
    let names: Vec<String> = stale.iter().filter_map(|&i| models.get(i)).map(|m| text_of_value(m, "name")).collect();
    let mut answer = None;
    let buttons = [DialogButton::new(ButtonRole::Default, tr("Remove"), 100.0), DialogButton::new(ButtonRole::Cancel, tr("Cancel"), 84.0)];
    let modal = egui::Modal::new(egui::Id::unique("ai-model-prune")).show(ctx, |ui| {
        let t = Tokens::get(ui.ctx());
        ui.set_max_width(460.0);
        let title = if names.len() == 1 { tr("Remove 1 model that isn't installed?").to_string() } else { format!("{} {} {}", tr("Remove"), names.len(), tr("models that aren't installed?")) };
        ui.label(RichText::new(title).font(crate::theme::semibold(15.0)));
        ui.add_space(4.0);
        widgets::hairline(ui);
        ui.add_space(8.0);
        ui.add(
            egui::Label::new(tr(
                "Their files are in none of the folders the engine reads, so they can't run: they are usually left over from another ComfyUI. Their settings and LoRAs go with them.",
            ))
            .wrap(),
        );
        ui.add_space(6.0);
        const SHOWN: usize = 8;
        for name in names.iter().take(SHOWN) {
            ui.label(RichText::new(format!("•  {name}")).color(t.text));
        }
        if names.len() > SHOWN {
            ui.label(RichText::new(format!("… {} {}", names.len() - SHOWN, tr("more"))).color(t.text_dim));
        }
        ui.add_space(6.0);
        ui.add(
            egui::Label::new(RichText::new(tr("Recommended models stay, to be installed. No files are deleted; Scan Server adds a model again once its file is there. Cancel in Preferences undoes it.")).color(t.text_dim))
                .wrap(),
        );
        ui.add_space(12.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            answer = widgets::dialog_buttons(ui, &buttons);
        });
    });
    if modal.should_close() {
        answer = answer.or(Some(ButtonRole::Cancel));
    }
    match answer {
        Some(ButtonRole::Default) => {
            f.remove(PRUNE);
            let ids: Vec<String> = stale.iter().filter_map(|&i| models.get(i)).map(|m| text_of_value(m, "id")).collect();
            // From the end, so the places of the others hold.
            let mut at = stale.to_vec();
            at.sort_unstable();
            for i in at.into_iter().rev() {
                if i < models.len() {
                    models.remove(i);
                }
            }
            f.remove(SELECTED);
            f.insert(ACTION.into(), json!(format!("{PANEL_LORAS}{}", ids.join("\n"))));
            let text = format!("{} {}", ids.len(), tr(if ids.len() == 1 { "model that wasn't installed removed" } else { "models that weren't installed removed" }));
            f.insert(STATUS.into(), json!({"error": false, "text": text}));
            true
        }
        Some(_) => {
            f.remove(PRUNE);
            false
        }
        None => false,
    }
}

/// The model files a model's settings offer, by folder (`loras`, `vae`, …): what the server
/// listed when last read, with what the folders the engine reads have on disk (the server may not
/// have been read since a folder was added, or isn't running: the engine is stopped when the
/// folders change). `None` when neither is known: the settings then take typed names.
fn known_files(f: &Map<String, Value>) -> Option<Map<String, Value>> {
    let mut out: std::collections::BTreeMap<String, Vec<String>> =
        f.get(FILES).filter(|v| v.is_object()).and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
    for (kind, names) in folders::files_of(f) {
        let have = out.entry(kind).or_default();
        for name in names {
            if !have.contains(&name) {
                have.push(name);
            }
        }
    }
    for names in out.values_mut() {
        names.sort_by_key(|n| n.to_lowercase());
    }
    if out.is_empty() && f.get(FILES).is_none() {
        return None;
    }
    serde_json::to_value(out).ok().and_then(|v| v.as_object().cloned())
}

/// What "Add Model" offers, in the groups its menu shows: (heading, [(menu title, model)]).
fn add_presets() -> Vec<(&'static str, Vec<(String, Model)>)> {
    let cloud = Model::cloud_presets().into_iter().map(|m| (format!("{} ({})", m.name, m.provider.label()), m)).collect();
    let local = Family::ALL.into_iter().filter(|f| !f.inpaint_only()).map(|f| (f.label().to_string(), f.preset())).collect();
    // The three models of ComfyUI's inpainting templates.
    let inpaint = [
        Family::Flux1Fill.preset(),
        Model { name: "FLUX.1 Fill OneReward".into(), unet: "flux.1-fill-dev-OneReward-transformer_fp8.safetensors".into(), ..Family::Flux1Fill.preset() },
        Family::QwenInpaint.preset(),
    ]
    .into_iter()
    .map(|m| (m.name.clone(), m))
    .collect();
    vec![("Cloud", cloud), ("Local", local), ("Local, made for inpainting", inpaint)]
}

fn text_of_value(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

/// The settings of one model (`m` is its object in the draft; `files` the server's lists).
/// Returns whether Ideogram 4.6's Magic Prompt LoRA was asked to be installed ([`magic::row`]).
fn model_settings(ui: &mut egui::Ui, m: &mut Map<String, Value>, files: Option<&Map<String, Value>>, index: usize, magic: &magic::State) -> bool {
    let mut install = false;
    let t = Tokens::get(ui.ctx());
    let folder = |name: &str| files.and_then(|f| f.get(name)).and_then(Value::as_array);
    let provider = Provider::ALL.into_iter().find(|p| p.key() == text_of(m, "provider")).unwrap_or_default();
    let group = |ui: &mut egui::Ui, title: &str| {
        ui.label(RichText::new(tr(title)).font(crate::theme::medium(11.5)).color(t.text_faint));
        ui.label("");
        ui.end_row();
    };
    egui::Grid::new(("ai-model", index)).num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
        text_row(ui, m, "name", "Name", "Model name");
        label(ui, "Used for");
        let used = model_of(&Value::Object(m.clone())).map(|model| uses(&model).into_iter().map(tr).collect::<Vec<_>>().join(", ")).unwrap_or_default();
        ui.label(RichText::new(used).color(t.text)).on_hover_text(tr("What the AI Gen panel offers this model for: Create (text to image), or Edit (editing, inpainting). Animation (an animated GIF) follows from the model ID: GPT Image 2.6 models make them"));
        ui.end_row();
        if provider.is_local() {
            label(ui, "Architecture");
            let mut family = Family::from_key(&text_of(m, "family")).unwrap_or_default();
            let options: Vec<(Family, &str)> = Family::ALL.into_iter().map(|x| (x, x.label())).collect();
            widgets::dropdown(ui, "ai-family", tr("Architecture"), &mut family, &options, field_width(ui));
            m.insert("family".into(), json!(family.key()));
            ui.end_row();

            group(ui, "Files");
            if family == Family::Custom {
                label(ui, "Workflow");
                let mut text = text_of(m, "workflow");
                ui.vertical(|ui| {
                    ui.set_max_width(field_width(ui) + 8.0);
                    let width = field_width(ui);
                    let field = widgets::plain("Workflow", &mut text).lines(6).mono().placeholder("{ \"1\": { \"class_type\": … } }");
                    widgets::show_text(ui, "ai-workflow", width, field);
                    ui.label(
                        RichText::new(tr("ComfyUI › Workflow › Export (API). Use %prompt%, %negative%, %width%, %height%, %seed%, %steps% and %cfg% where those values go."))
                            .color(t.text_faint)
                            .size(11.0),
                    );
                    // A workflow saved from the AI Gen panel and changed in ComfyUI has its values,
                    // not placeholders: they can be put back where they can be told.
                    let filled = serde_json::from_str::<Value>(text.trim())
                        .ok()
                        .map(|w| photocraft_aigen::comfy::with_placeholders(&w))
                        .filter(|(_, put)| !put.is_empty());
                    let r = ui.add_enabled_ui(filled.is_some(), |ui| widgets::secondary_button(ui, tr("Fill In Placeholders"), 150.0)).inner;
                    let r = r
                        .on_hover_text(tr("Put %prompt%, %seed% and the size where this workflow has the prompt, seed and size it was exported with (and %image% and %mask% where it loads the picture and mask PhotoCraft uploads), so each render uses the AI Gen panel's"))
                        .on_disabled_hover_text(tr("Paste a workflow in API format first: this puts its placeholders in"));
                    if r.clicked()
                        && let Some((workflow, _)) = filled
                    {
                        text = serde_json::to_string_pretty(&workflow).unwrap_or(text.clone());
                    }
                });
                m.insert("workflow".into(), json!(text));
                ui.end_row();
            } else if family.uses_checkpoint() {
                file_row(ui, m, "checkpoint", "Checkpoint", folder("checkpoints"), false);
                if family == Family::HidreamO1 {
                    // Both are for a picture made from a prompt alone (the Create tab).
                    file_row(ui, m, "enhancer", "Prompt writer", folder("text_encoders"), true);
                    file_row(ui, m, "refiner", "Refine with", folder("diffusion_models"), true);
                    if !text_of(m, "refiner").is_empty() {
                        file_row(ui, m, "refinerClip", "Refiner text encoder", folder("text_encoders"), false);
                        file_row(ui, m, "refinerVae", "Refiner VAE", folder("vae"), false);
                        number_row(ui, m, "refineStrength", "Refine strength", 0.05..=1.0, false, "How far the refining pass may move from the picture. 0.35 adds skin and fabric texture and keeps the picture");
                    }
                }
            } else if family == Family::QwenEdit && !text_of(m, "checkpoint").trim().is_empty() {
                // An all-in-one merge holds the other three files.
                file_row(ui, m, "checkpoint", "All-in-one checkpoint", folder("checkpoints"), true);
            } else {
                if family == Family::QwenEdit {
                    file_row(ui, m, "checkpoint", "All-in-one checkpoint", folder("checkpoints"), true);
                }
                file_row(ui, m, "unet", "Diffusion model", folder("diffusion_models"), false);
                if family == Family::Ideogram4 {
                    file_row(ui, m, "unet2", "Unconditional", folder("diffusion_models"), true);
                }
                let encoders = [("clip", "Text encoder"), ("clip2", "Text encoder 2"), ("clip3", "Text encoder 3"), ("clip4", "Text encoder 4")];
                for (key, title) in encoders.into_iter().take(family.text_encoders()) {
                    file_row(ui, m, key, title, folder("text_encoders"), false);
                }
                file_row(ui, m, "vae", "VAE", folder("vae"), false);
                if family == Family::Ideogram46 {
                    install = magic::row(ui, m, folder("loras"), magic);
                }
                if family == Family::QwenInpaint {
                    file_row(ui, m, "controlnet", "ControlNet", folder("controlnet"), false);
                }
            }
            let takes_loras = family != Family::Custom && (!family.uses_checkpoint() || family == Family::Checkpoint);
            if family == Family::SenseNovaU1 {
                // Its Turbo LoRA only: the checkpoint takes no LoRAs of the user's.
                file_row(ui, m, "lora", "Speed LoRA", folder("loras"), true);
                ui.label("");
                ui.label(
                    RichText::new(tr("Turbo: the 8-step LoRA, 8 steps, CFG 1. Without it: 50 steps, CFG 4."))
                        .color(t.text_faint)
                        .size(11.0),
                );
                ui.end_row();
            }
            if takes_loras {
                file_row(ui, m, "lora", "Speed LoRA", folder("loras"), true);
                if !text_of(m, "lora").is_empty() {
                    number_row(ui, m, "loraStrength", "Speed LoRA strength", photocraft_aigen::LORA_STRENGTHS, false, "Always applied: a few-step LoRA (Qwen's Lightning) that the steps and CFG are set for");
                }
                group(ui, "LoRAs");
                loras::library(ui, m, folder("loras"));
            }

            group(ui, "Sampling");
            if family != Family::Custom {
                choice_row(ui, m, "sampler", "Sampler", &SAMPLERS);
                if family != Family::Flux2 {
                    choice_row(ui, m, "scheduler", "Scheduler", &SCHEDULERS);
                }
            }
            number_row(ui, m, "steps", "Steps", 1.0..=200.0, true, "");
            number_row(ui, m, "cfg", "CFG", 0.0..=30.0, false, "Classifier-free guidance. 1 turns it off (distilled and turbo models)");
            if family.has_guidance() {
                number_row(ui, m, "guidance", "Guidance", 0.0..=30.0, false, "FLUX distilled guidance. 0 leaves it out");
            }
            if family.has_shift() {
                let title = if family == Family::HidreamO1 { "Noise scale" } else { "Shift" };
                number_row(ui, m, "shift", title, 0.0..=30.0, false, "Model sampling shift. 0 uses the model's own");
            }
            number_row(ui, m, "seed", "Seed", -1.0..=281_474_976_710_655.0, true, "-1 uses a new random seed each time");
            text_row(ui, m, "negativePrompt", "Negative prompt", tr("Used when CFG is above 1"));

            group(ui, "Output");
            number_row(ui, m, "megapixels", "Render size (MP)", 0.0..=16.0, false, "The model renders at about this many megapixels in the selection's shape, then the result is fitted to the selection. 0 renders at the selection's own size");
        } else {
            label(ui, "Provider");
            ui.label(RichText::new(provider.label()).color(t.text));
            ui.end_row();
            let example = match provider {
                Provider::Openai => "gpt-image-2.6-sunburst",
                Provider::Xai => "grok-imagine-image-2.0",
                Provider::Meta => "muse-image-2.0",
                Provider::Bfl => "flux-3-image",
                Provider::Openrouter => "qwen/qwen-image-2.1-pro",
                Provider::Gemini | Provider::Comfy => "gemini-3-pro-image-preview",
            };
            text_row(ui, m, "apiModel", "Model ID", example);
            // What each provider lets the request choose.
            match provider {
                Provider::Openai => {
                    group(ui, "Output");
                    choice_row(ui, m, "quality", "Quality", &["auto", "low", "medium", "high", "xhigh", "max"]);
                    number_row(ui, m, "megapixels", "Render size (MP)", 0.0..=8.0, false, "About this many megapixels in the selection's shape (models that take any size). 0 follows the selection");
                }
                Provider::Xai => {
                    group(ui, "Output");
                    choice_row(ui, m, "quality", "Quality", &["auto", "low", "medium"]);
                    choice_row(ui, m, "imageSize", "Image size", &["1K", "2K"]);
                }
                // Muse Image 2 renders the size it is asked for; Muse Image 1 has one quality and
                // one size, and the request only gives it a shape.
                Provider::Meta if Model { provider, api_model: text_of(m, "apiModel"), ..Model::default() }.is_muse_image_2() => {
                    group(ui, "Output");
                    number_row(ui, m, "megapixels", "Render size (MP)", 0.0..=4.5, false, "About this many megapixels in the selection's shape, up to 4.5. 0 follows the selection");
                }
                Provider::Meta => {}
                // OpenAI's models there take a quality, the others a size tier.
                Provider::Openrouter if text_of(m, "apiModel").trim().starts_with("openai/") => {
                    group(ui, "Output");
                    choice_row(ui, m, "quality", "Quality", &["auto", "low", "medium", "high", "xhigh", "max"]);
                }
                Provider::Openrouter => {
                    group(ui, "Output");
                    choice_row(ui, m, "imageSize", "Image size", &["1K", "2K"]);
                }
                Provider::Gemini | Provider::Bfl | Provider::Comfy => {
                    group(ui, "Output");
                    choice_row(ui, m, "imageSize", "Image size", &["1K", "2K", "4K"]);
                }
            }
        }
        label(ui, "Transparency");
        // Only an OpenAI or OpenRouter model's request can ask for it, so only there is it the
        // user's to say (an OpenRouter model can when its endpoint lists `background`);
        // for the rest the box shows what the model does ([`Model::can_alpha`]).
        if matches!(provider, Provider::Openai | Provider::Openrouter) {
            let mut alpha = m.get("alpha").and_then(Value::as_bool).unwrap_or(false);
            widgets::checkbox(ui, &mut alpha, tr("Can generate it")).on_hover_text(tr("The model can return a transparent background. Enables the Alpha Channel box in the AI Gen panel for it"));
            m.insert("alpha".into(), json!(alpha));
        } else {
            let mut can = serde_json::from_value::<Model>(Value::Object(m.clone())).is_ok_and(|model| model.can_alpha());
            ui.add_enabled_ui(false, |ui| widgets::checkbox(ui, &mut can, tr("Can generate it"))).inner.on_disabled_hover_text(tr(
                "Set by the model: of the local models only Ming Image and Qwen Image 2.1 return a transparent background, and of the cloud models only OpenAI's GPT Image models",
            ));
        }
        ui.end_row();
        // A dedicated inpainting or edit model does nothing else: there is nothing to tick.
        if provider.is_local() && Family::from_key(&text_of(m, "family")).is_some_and(|f| f.inpaint_only() || f.edit_only()) {
            return;
        }
        label(ui, "Inpainting");
        // Until the box is used the model follows what its architecture or provider does well;
        // using it stores the choice.
        let was = serde_json::from_value::<Model>(Value::Object(m.clone())).map(|model| model.can_inpaint()).unwrap_or(false);
        let mut inpaint = was;
        widgets::checkbox(ui, &mut inpaint, tr("Supports inpainting")).on_hover_text(tr(
            "Let this model fill a selection (the AI Gen panel's Edit tab). On for FLUX.2, which is given the picture as a reference. Other models are not told where the selection is: they can be tried, but tend to paint a picture of their own inside it. The Inpainting filter of the list shows the models that have this on",
        ));
        if inpaint != was {
            m.insert("inpaint".into(), json!(inpaint));
        }
        ui.end_row();
    });
    install
}

/// Preferences opened: note which providers already have a key (never the keys themselves).
pub fn prefs_opened(app: &PhotocraftApp, f: &mut Map<String, Value>) {
    let mut keys = Map::new();
    for p in Provider::ALL.into_iter().filter(|p| !p.is_local()) {
        keys.insert(format!("{}Saved", p.key()), json!(!app.session.ai.key(p).is_empty()));
    }
    for p in TextProvider::ALL.into_iter().filter(|p| p.image_provider().is_none()) {
        keys.insert(format!("{}Saved", p.key()), json!(!app.session.ai.text_key(p).is_empty()));
    }
    f.insert(KEYS.into(), Value::Object(keys));
}

/// The draft `integrations.ai` of the dialog.
fn draft(f: &Map<String, Value>) -> Value {
    f.get("values").and_then(|v| v.pointer("/integrations/ai")).cloned().unwrap_or_else(|| json!({}))
}

/// A Connect / Scan ended with `result` (`ai.comfyModels`'s): keep the file lists, add the
/// detected models for a scan, and say what happened.
fn connected(f: &mut Map<String, Value>, action: &str, result: &Value) {
    let folders = result.get("folders").cloned().unwrap_or_else(|| json!({}));
    let count = folders.get("diffusion_models").and_then(Value::as_array).map_or(0, Vec::len)
        + folders.get("checkpoints").and_then(Value::as_array).map_or(0, Vec::len);
    let mut text = format!("{} · {count} {}", tr("Connected"), tr("model files"));
    if result.get("startedHere").and_then(Value::as_bool) == Some(true) {
        text = format!("{text} · {}", tr("started by PhotoCraft"));
    }
    if action == "detect" {
        let (added, repaired, matched) = add_detected(f, &folders);
        text = format!("{text} · {added} {}", tr("models added"));
        if repaired > 0 {
            text = format!("{text} · {repaired} {}", tr("repaired"));
        }
        if matched > 0 {
            text = format!("{text} · {matched} {}", tr("matched to the server's files"));
        }
    }
    f.insert(FILES.into(), folders);
    f.insert(STATUS.into(), json!({"error": false, "text": text}));
}

fn failed(f: &mut Map<String, Value>, why: &str) {
    f.insert(STATUS.into(), json!({"error": true, "text": why}));
}

/// A Connect / Scan / look failed. The look made when the page opens is not something the user
/// asked for, so a server that isn't running is a note about what will happen, not an error.
fn connect_failed(f: &mut Map<String, Value>, action: &str, why: &str) {
    if action != "peek" {
        return failed(f, why);
    }
    let autostart = draft(f).get("comfyAutostart").and_then(Value::as_bool).unwrap_or(false);
    let text = if autostart {
        tr("ComfyUI isn't running. PhotoCraft will start it when you generate or press Scan Server.")
    } else {
        tr("ComfyUI isn't running. Start it to pick files from lists, or set PhotoCraft up to start it on the Engine page.")
    };
    f.insert(STATUS.into(), json!({"error": false, "text": text}));
}

fn launch_status(f: &mut Map<String, Value>, error: bool, text: &str) {
    f.insert(LAUNCH_STATUS.into(), json!({"error": error, "text": text}));
}

/// Browse…: ask for ComfyUI's Python (`python`) or its `main.py`, and fill the launch settings
/// of the open Preferences dialog from the choice when it is made (the file dialog answers on a
/// later frame, so the answer goes to whichever Preferences dialog is open then).
fn browse(app: &mut PhotocraftApp, f: &mut Map<String, Value>, python: bool) {
    let current: photocraft_aigen::Launch = serde_json::from_value(draft(f).get("comfyLaunch").cloned().unwrap_or(Value::Null)).unwrap_or_default();
    // Start where the current choice is, else where the other half points.
    let near = |p: &str| std::path::Path::new(p.trim()).parent().filter(|d| !d.as_os_str().is_empty()).map(|d| d.to_string_lossy().into_owned());
    let initial_dir =
        if python { near(&current.python).or_else(|| Some(current.folder.clone())) } else { Some(current.folder.clone()).or_else(|| near(&current.python)) }
            .filter(|d| !d.trim().is_empty());
    let extensions = Some(vec![if python { "exe" } else { "py" }.to_string()]);
    let mut request = craft::host::PickRequest::open("comfyLaunch");
    if let Some(ext) = extensions.as_ref().and_then(|e| e.first()) {
        request = request.filter(if python { "Python" } else { "ComfyUI main.py" }, &[ext.as_str()]);
    }
    if let Some(dir) = initial_dir {
        request = request.directory(dir);
    }
    let asked = app.ask_file(request, |app, answer| {
        let craft::host::Picked::Paths(paths) = answer else { return Ok(Value::Null) };
        let Some(path) = paths.first().map(|p| p.to_string_lossy().into_owned()) else { return Ok(Value::Null) };
        let Some(fields) = crate::prefs_ui::generative_ai_fields(app) else { return Ok(Value::Null) };
        picked(&mut fields.lock().unwrap_or_else(std::sync::PoisonError::into_inner), &path);
        Ok(Value::Null)
    });
    if let Err(e) = asked {
        launch_status(f, true, &format!("{}: {e}", tr("Could not open the file dialog")));
    }
}

/// The user chose `path` with Browse: fill the draft's launch settings from it and say what is
/// still missing.
fn picked(f: &mut Map<String, Value>, path: &str) {
    let current: photocraft_aigen::Launch = serde_json::from_value(draft(f).get("comfyLaunch").cloned().unwrap_or(Value::Null)).unwrap_or_default();
    let launch = photocraft_aigen::launch::from_picked(path, &current, &|p| p.is_file());
    // Not there counts as missing too: settings from before ComfyUI was moved.
    let missing = match (!std::path::Path::new(launch.python.trim()).is_file(), !std::path::Path::new(launch.folder.trim()).is_dir()) {
        (true, _) => Some(tr("Now choose its Python with Browse (python.exe in ComfyUI's .venv or python_embeded folder).")),
        (_, true) => Some(tr("Now choose ComfyUI's main.py with Browse.")),
        _ => None,
    };
    if let (Some(ai), Ok(v)) =
        (f.get_mut("values").and_then(|v| v.pointer_mut("/integrations/ai")).and_then(Value::as_object_mut), serde_json::to_value(&launch))
    {
        ai.insert("comfyLaunch".into(), v);
    }
    match missing {
        Some(text) => launch_status(f, false, text),
        None => launch_status(f, false, tr("Python and folder are set. Switch on \"Start ComfyUI…\" above and press OK; Connect starts it now to check.")),
    }
}

/// After the dialog body: run what a button asked for (the body has no access to the app), and
/// follow a Connect / Scan that is running in the background.
pub fn after_body(app: &mut PhotocraftApp, f: &mut Map<String, Value>) {
    f.insert(STARTED.into(), json!(app.session.ai.server.as_ref().is_some_and(|s| s.state() == photocraft_aigen::ServerState::Started)));
    if f.get(READ).is_none() {
        f.insert(READ.into(), json!(true));
        crate::ai_setup_ui::read_for_prefs(app);
    }
    f.insert(SETUP.into(), crate::ai_setup_ui::summary(app));
    folders::ensure_listed(app, f);
    enhance::follow(app, f);
    remove_bg::follow_install(app, f);
    upscale::follow_install(app, f);
    magic::follow(app, f);
    // The list's folded groups are a view, not a setting to confirm: kept at once.
    if let Some(folded) = f.get("values").and_then(|v| v.pointer("/integrations/ai/listCollapsed")).and_then(|v| serde_json::from_value::<Vec<String>>(v.clone()).ok())
        && app.session.prefs().integrations.ai.list_collapsed != folded
    {
        app.session.prefs.edit(|p| p.integrations.ai.list_collapsed = folded);
    }
    if let Some(job) = f.get(JOB).cloned() {
        let id = job.get("id").and_then(Value::as_u64).unwrap_or(0);
        let action = job.get("action").and_then(Value::as_str).unwrap_or("connect").to_string();
        match app.session.jobs_with_recent().into_iter().rev().find(|j| j.id.0 == id) {
            Some(j) if j.state == "running" => {
                let text = if j.message.is_empty() { tr("Connecting…").to_string() } else { j.message };
                f.insert(STATUS.into(), json!({"error": false, "text": text}));
            }
            Some(j) => {
                f.remove(JOB);
                match (j.state, j.result) {
                    // What the server has now is what the AI Gen panel offers too.
                    ("done", Some(result)) => {
                        connected(f, &action, &result);
                        server_answered(app, &result);
                    }
                    (_, _) => connect_failed(f, &action, &j.error.unwrap_or_else(|| tr("Cancelled").to_string())),
                }
            }
            None => {
                f.remove(JOB);
            }
        }
        return;
    }
    let Some(action) = f.remove(ACTION).and_then(|a| a.as_str().map(str::to_string)) else { return };
    let settings = draft(f);
    match action.as_str() {
        "find" => match app.session.execute("ai.server.find", json!({"settings": settings})) {
            Ok(mut found) => {
                // The launch settings alone: where it keeps its models is not one of them.
                if let Some(o) = found.as_object_mut() {
                    o.remove("modelsFolders");
                }
                let complete = ["python", "folder"].iter().all(|k| found.get(*k).and_then(Value::as_str).is_some_and(|v| !v.is_empty()));
                if let Some(ai) = f.get_mut("values").and_then(|v| v.pointer_mut("/integrations/ai")).and_then(Value::as_object_mut) {
                    ai.insert("comfyLaunch".into(), found);
                    if complete {
                        ai.insert("comfyAutostart".into(), json!(true));
                    }
                }
                let text = if complete {
                    tr("Found your ComfyUI and switched on starting it. Press OK to save: PhotoCraft will then start it whenever a local model needs it.")
                } else {
                    tr("Found its arguments, but not its Python and folder: choose them with Browse.")
                };
                launch_status(f, !complete, text);
            }
            Err(e) => launch_status(f, true, &e.to_string()),
        },
        "stop" => match app.session.execute("ai.server.stop", json!({})) {
            Ok(r) if r.get("stopped").and_then(Value::as_bool) == Some(true) => {
                launch_status(f, false, tr("Stopped the ComfyUI that PhotoCraft started."));
                f.insert(STARTED.into(), json!(false));
            }
            Ok(_) => launch_status(f, true, tr("PhotoCraft has not started a ComfyUI. One started elsewhere is left running.")),
            Err(e) => launch_status(f, true, &e.to_string()),
        },
        "browsePython" | "browseScript" => browse(app, f, action == "browsePython"),
        // The Model Folders page's rows.
        _ if folders::act(app, f, &action) => {}
        // Prompt Enhancement's List Models.
        _ if enhance::page_action(app, f, &action) => {}
        // Remove BG's Install and Stop.
        _ if remove_bg::page_action(app, f, &action) => {}
        // Upscale's Install and Stop.
        _ if upscale::page_action(app, f, &action) => {}
        // Ideogram 4.6's Magic Prompt LoRA: Install.
        _ if magic::page_action(app, f, &action) => {}
        // Models were reset or removed: the LoRAs added for them in the panel go with their own.
        _ if action.starts_with(PANEL_LORAS) => {
            for id in action.trim_start_matches(PANEL_LORAS).lines() {
                app.ui.ai_gen.loras.remove(id);
            }
        }
        // The wizard is a window: the dialog is confirmed first, then it opens (see `ai_setup_ui`).
        "setup" => crate::ai_setup_ui::request_from_prefs(app, "open"),
        "setupRepair" => crate::ai_setup_ui::request_from_prefs(app, "repair"),
        "setupUpdate" => crate::ai_setup_ui::request_from_prefs(app, "update"),
        "setupRemove" => crate::ai_setup_ui::request_from_prefs(app, "remove"),
        // A model's Install in Manage Models: the wizard, with it ticked.
        _ if action.starts_with("install:") => crate::ai_setup_ui::install_from_prefs(app, action.trim_start_matches("install:")),
        _ => {
            // Opening the page only looks: it never starts a server.
            let params = json!({"settings": settings, "start": action != "peek"});
            // Starting ComfyUI takes a while: in the background where the app has jobs.
            let started = if app.background_jobs {
                app.session.start("ai.comfyModels", params).map_err(|e| e.to_string())
            } else {
                app.session.execute("ai.comfyModels", params).map(photocraft_engine::jobs::Started::Done).map_err(|e| e.to_string())
            };
            match started {
                Ok(photocraft_engine::jobs::Started::Done(result)) => {
                    connected(f, &action, &result);
                    server_answered(app, &result);
                }
                Ok(photocraft_engine::jobs::Started::Job(id)) => {
                    f.insert(JOB.into(), json!({"id": id.0, "action": action}));
                    f.insert(STATUS.into(), json!({"error": false, "text": tr("Connecting…")}));
                }
                Err(e) => connect_failed(f, &action, &e),
            }
        }
    }
}

/// Add the models detected in `folders` that the draft doesn't have yet; repair the ones it has
/// under the wrong architecture (the same model file, set up in a way that can't run); and point
/// a listed model whose own file the server doesn't have at the file it has of the same model
/// (a recommended model stored another way). Returns how many were added, repaired and matched.
fn add_detected(f: &mut Map<String, Value>, folders: &Value) -> (usize, usize, usize) {
    use photocraft_aigen::detect;
    let Ok(folders) = serde_json::from_value::<std::collections::BTreeMap<String, Vec<String>>>(folders.clone()) else { return (0, 0, 0) };
    let Some(ai) = f.get("values").and_then(|v| v.pointer("/integrations/ai")).and_then(Value::as_object).cloned() else { return (0, 0, 0) };
    let mut ai = ai;
    let (mut added, mut repaired, mut matched) = (0, 0, 0);
    for m in detect::detect(&folders) {
        // Read afresh each time: the model before this one may have changed the list.
        let now: Settings = serde_json::from_value(Value::Object(ai.clone())).unwrap_or_else(|_| Settings::default_without_models());
        let same_file = |x: &&Model| x.provider.is_local() && x.unet == m.unet && x.checkpoint == m.checkpoint;
        if now.models.iter().filter(same_file).any(|x| x.family == m.family && detect::problem(x).is_none()) {
            continue;
        }
        // The file is listed, but in a way that is known not to work: fix that entry in place
        // instead of adding a second one beside it.
        let broken = now.models.iter().position(|x| same_file(&x) && detect::problem(x).is_some());
        let stray = || now.models.iter().position(|x| detect::same_variant(x, &m) && !detect::on_server(&folders, x));
        let (at, fixed) = match broken {
            Some(i) => (Some(i), now.models.get(i).map(|x| detect::repaired(x, &m))),
            None => {
                let i = stray();
                (i, i.and_then(|i| now.models.get(i)).map(|x| detect::adopted(x, &m)))
            }
        };
        let slot = at.and_then(|i| ai.get_mut("models").and_then(Value::as_array_mut).and_then(|list| list.get_mut(i)));
        match (slot, fixed.and_then(|model| serde_json::to_value(model).ok())) {
            (Some(slot), Some(fixed)) => {
                *slot = fixed;
                if broken.is_some() { repaired += 1 } else { matched += 1 }
            }
            _ => {
                push_model(&mut ai, f, m);
                added += 1;
            }
        }
    }
    if let Some(slot) = f.get_mut("values").and_then(|v| v.pointer_mut("/integrations/ai")) {
        *slot = Value::Object(ai);
    }
    (added, repaired, matched)
}

/// Preferences confirmed (OK / Apply): store the keys typed in the dialog, and save them.
pub fn prefs_confirmed(app: &mut PhotocraftApp, f: &Map<String, Value>) -> Result<(), String> {
    let Some(keys) = f.get(KEYS).and_then(Value::as_object) else { return Ok(()) };
    let mut changed = false;
    for name in key_names() {
        let typed = text_of(keys, name);
        let remove = keys.get(&format!("{name}Remove")).and_then(Value::as_bool).unwrap_or(false);
        if !typed.trim().is_empty() {
            app.session.execute("ai.setKey", json!({"provider": name, "key": typed})).map_err(|e| e.to_string())?;
            changed = true;
        } else if remove {
            app.session.execute("ai.setKey", json!({"provider": name, "key": ""})).map_err(|e| e.to_string())?;
            changed = true;
        }
    }
    if changed && let Some(save) = app.services.save_ai_keys.as_mut() {
        save(&app.session.ai.keys_json())?;
    }
    Ok(())
}

/// The names of the keys the API Keys page holds: the image providers', then the ones only prompt
/// enhancement uses.
fn key_names() -> impl Iterator<Item = &'static str> {
    let names = Provider::ALL.into_iter().filter(|p| !p.is_local()).map(Provider::key);
    names.chain(TextProvider::ALL.into_iter().filter(|p| p.image_provider().is_none()).map(TextProvider::key))
}

/// Whether the page holds a key change that OK or Apply would store: a key typed, or a saved one
/// ticked for removal. The preferences window then offers Apply, though no preference changed.
pub fn keys_pending(f: &Map<String, Value>) -> bool {
    let Some(keys) = f.get(KEYS).and_then(Value::as_object) else { return false };
    let flag = |name: String| keys.get(&name).and_then(Value::as_bool).unwrap_or(false);
    key_names().any(|name| !text_of(keys, name).trim().is_empty() || (flag(format!("{name}Remove")) && flag(format!("{name}Saved"))))
}

/// At launch: restore the API keys the app saved.
pub fn load_keys(app: &mut PhotocraftApp) {
    if let Some(text) = app.services.load_ai_keys.as_mut().and_then(|f| f()) {
        app.session.ai.load_keys_json(&text);
    }
}

/// A pointer event on the canvas, in document pixels: what the Regions boxes and Remove BG's dots
/// take while they have the pointer ([`wants_pointer`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CanvasEvent {
    /// The primary button goes down.
    Down { x: f64, y: f64 },
    /// The pointer moves with the button down.
    Move { x: f64, y: f64 },
    /// The button comes up.
    Up { x: f64, y: f64 },
}

/// The canvas's mapping between document pixels and the screen, as the AI overlays use it.
pub struct ViewXform {
    /// The canvas on screen.
    pub rect: egui::Rect,
    view: craft::behavior::CanvasView,
}

impl ViewXform {
    pub fn new(view: craft::behavior::CanvasView, rect: egui::Rect) -> Self {
        Self { rect, view }
    }

    /// The screen point of document point (`x`, `y`).
    pub fn to_screen(&self, x: f32, y: f32) -> egui::Pos2 {
        self.view.to_screen(craft::behavior::kurbo::Point::new(f64::from(x), f64::from(y)))
    }

    /// The document point under screen point `p`.
    pub fn to_doc(&self, p: egui::Pos2) -> [f64; 2] {
        let d = self.view.to_doc(p);
        [d.x, d.y]
    }
}

/// Whether the AI overlays take the canvas's pointer this pass: the Regions boxes being edited, or
/// Remove BG's dots being placed. The canvas then runs their tool instead of the selected one.
pub fn wants_pointer(app: &PhotocraftApp) -> bool {
    regions::editing(app) || remove_bg::placing(app)
}

/// A pointer event for the AI overlays; `clicks` is 2 for the press of a double-click.
pub fn pointer(app: &mut PhotocraftApp, ev: CanvasEvent, mods: egui::Modifiers, clicks: u32) {
    if let CanvasEvent::Down { x, y } = ev
        && clicks >= 2
        && regions::double_click(app, x, y)
    {
        return;
    }
    if !regions::pointer(app, ev) {
        remove_bg::pointer(app, ev, mods);
    }
}

/// What the AI overlays draw over the canvas, which changes without a command run: part of the document area's
/// version (`region_versions::canvas`), so the area does not replay an old drawing of them.
pub(crate) fn canvas_key(app: &PhotocraftApp) -> (String, String) {
    (regions::canvas_key(app), remove_bg::canvas_key(app))
}

/// The AI overlays over the canvas: the Regions boxes and Remove BG's dots. `hover` is the
/// pointer over the canvas.
pub fn paint_canvas(app: &mut PhotocraftApp, ui: &mut egui::Ui, xf: &ViewXform, hover: Option<egui::Pos2>) {
    let painter = ui.painter_at(xf.rect);
    regions::canvas(app, ui, &painter, xf, hover);
    remove_bg::canvas(app, ui, &painter, xf, hover);
}

pub mod enhance;
mod magic;
pub mod fill;
pub(crate) mod folders;
pub(crate) mod loras;
pub(crate) mod prompt_undo;
mod presets;
mod refs;
pub mod regions;
pub mod remove_bg;
pub mod split;
mod styles;
mod support;
pub mod upscale;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod api_keys_window_tests;
