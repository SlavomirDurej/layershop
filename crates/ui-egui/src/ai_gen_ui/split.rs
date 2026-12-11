//! AI Gen › Edit › **Split**: the active pixel layer taken apart into layers by Nano Banana 3, in
//! the cloud (the engine's `ai.splitLayers`): a filled background and one layer for each object,
//! in a new group above the layer, which is hidden. Layer › AI Split into Layers… opens it.
//!
//! The tab asks how many layers there should be, or what they are (back to front, which the model
//! is told in that order), and whether the layers keep the layer's own pixels. It shows what the
//! split is expected to cost before it runs: Google bills each picture of the answer.

use egui::RichText;
use photocraft_aigen::pricing;
use photocraft_aigen::split::{MAX_LAYERS, MAX_NAMED, MIN_LAYERS};
use photocraft_aigen::Provider;
use photocraft_engine::ai_bg_cmds::CLOUD_NAME;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{EditTask, Mode, edit_label, tr};
use crate::PhotocraftApp;
use crate::ai_widgets as widgets;
use crate::theme::Tokens;

/// The engine's command.
pub(super) const CMD: &str = photocraft_engine::ai_split_cmds::CMD;
/// Layer › AI Split into Layers…: the panel, on this tab.
pub const MENU: &str = "window.panel.aiGen.split";
/// The size the model draws the layers at.
const SIZE: &str = "2K";

/// The tab's settings, kept with the panel's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SplitUi {
    /// How many layers, the background included: 0 lets the model choose.
    pub count: u32,
    /// What the layers are, back to front, separated by commas. Empty: the model chooses.
    pub names: String,
    /// The layers keep the layer's own pixels where they are known.
    pub original: bool,
}

impl Default for SplitUi {
    fn default() -> Self {
        SplitUi { count: 0, names: String::new(), original: true }
    }
}

impl SplitUi {
    /// The names typed, in order, without empty ones.
    fn named(&self) -> Vec<&str> {
        self.names.split([',', '\n', ';']).map(str::trim).filter(|n| !n.is_empty()).collect()
    }

    /// How many layers the answer is expected to have: fewest, most.
    fn expected(&self) -> (u32, u32) {
        match (self.named().len(), self.count) {
            (0, 0) => (MIN_LAYERS, MAX_LAYERS),
            (0, n) => (n, n),
            (n, _) => {
                let n = (n.min(MAX_NAMED) + 1) as u32;
                (n, n)
            }
        }
    }
}

/// Is the Split tab in front?
pub fn tab_open(app: &PhotocraftApp) -> bool {
    let ui = &app.ui.ai_gen;
    ui.mode == Mode::Edit && ui.task == EditTask::Split
}

/// Layer › AI Split into Layers…: show the panel on this tab.
pub fn open(app: &mut PhotocraftApp) -> Result<Value, String> {
    let st = &mut app.ui.ai_gen;
    (st.mode, st.task) = (Mode::Edit, EditTask::Split);
    crate::panel_docking::show_panel(app, super::ID, Some(true))?;
    Ok(json!({"task": "split"}))
}

/// `ai.splitLayers`'s params for the tab as it stands.
fn params(st: &SplitUi) -> Value {
    let mut p = json!({"pixels": if st.original { "original" } else { "model" }, "size": SIZE});
    let named = st.named();
    if !named.is_empty() {
        p["layers"] = json!(named);
    } else if st.count > 0 {
        p["count"] = json!(st.count);
    }
    p
}

/// What the split is expected to cost, for the foot.
fn estimate_line(st: &SplitUi) -> String {
    let e = pricing::nano_banana_3_split_estimate(SIZE, st.expected());
    let price = if (e.high - e.low).abs() < 0.005 { pricing::format_usd(e.low) } else { format!("{}\u{2013}{}", pricing::format_usd(e.low), pricing::format_usd(e.high)) };
    format!("{} {price}. {}", tr("About"), tr("Sent to Google and billed per picture. One undo takes it away."))
}

/// Why the split can't run now, or `None`.
fn blocked(app: &PhotocraftApp) -> Option<String> {
    if app.session.active().is_none() {
        return Some(tr("Open a document first.").to_string());
    }
    if let Err(why) = photocraft_engine::ai_split_cmds::can_split(&app.session) {
        return Some(why);
    }
    if app.session.ai.key(Provider::Gemini).trim().is_empty() {
        return Some(tr("Nano Banana 3 needs a Google Gemini API key (Preferences › Generative AI).").to_string());
    }
    if app.ui.ai_gen.split.named().len() > MAX_NAMED {
        return Some(format!("{} {MAX_NAMED} {}", tr("Name at most"), tr("layers: the background is one too.")));
    }
    if let Some(job) = app.session.active().and_then(|d| app.session.job_on(d.doc.id)) {
        return Some(format!("{} ({})", tr("The document is busy"), job.label));
    }
    None
}

fn start(app: &mut PhotocraftApp) {
    let p = params(&app.ui.ai_gen.split);
    if let Err(e) = crate::jobs_ui::run(app, CMD, p) {
        crate::notices::error(app, format!("{}: {e}", tr("Split into Layers")));
    }
}

/// A labelled row holding a name.
fn named_row(ui: &mut egui::Ui, label: &str, text: &str, tip: &str) {
    let t = Tokens::get(ui.ctx());
    ui.horizontal(|ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
        edit_label(ui, label);
        ui.add(egui::Label::new(RichText::new(text).color(t.text)).truncate()).on_hover_text(tip);
    });
    ui.add_space(6.0);
}

/// The tab's body, under the task row. `job`: the split running. `room`: the height it has to
/// fill, when it fills one.
pub(super) fn body(app: &mut PhotocraftApp, ui: &mut egui::Ui, job: Option<&photocraft_engine::jobs::JobInfo>, room: Option<f32>) {
    let busy = job.is_some();
    let top = ui.cursor().top();
    named_row(ui, tr("Model"), &format!("{CLOUD_NAME} ({})", tr("cloud")), tr("Google's model splits the picture: a Google Gemini key, billed per picture"));
    let layer = app.session.active().and_then(|d| d.active_layer.and_then(|id| d.doc.layer(id))).map(|l| l.name.clone()).unwrap_or_else(|| tr("No layer").to_string());
    named_row(ui, tr("Layer"), &layer, &layer);
    let mut st = app.ui.ai_gen.split.clone();
    let mut submit = false;
    ui.add_enabled_ui(!busy, |ui| {
        let listed = !st.named().is_empty();
        ui.add_enabled_ui(!listed, |ui| {
            let mut options: Vec<(u32, String)> = vec![(0, tr("Auto").to_string())];
            options.extend((MIN_LAYERS..=MAX_LAYERS).map(|n| (n, n.to_string())));
            let options: Vec<(u32, &str)> = options.iter().map(|(n, s)| (*n, s.as_str())).collect();
            ui.horizontal(|ui| {
                edit_label(ui, tr("Layers"));
                let width = (ui.available_width() - 2.0).max(80.0);
                widgets::dropdown_literal(ui, "ai-split-count", tr("Layers"), &mut st.count, &options, width);
            })
            .response
            .on_hover_text(tr("How many layers, the background included. Auto lets the model choose. A list below sets it instead"));
        });
        ui.add_space(6.0);
        let field = widgets::plain("What the layers are", &mut st.names).placeholder(tr("Optional, back to front: table, mug, plant\u{2026}")).submits();
        let typed = widgets::show_text(ui, "ai-split-names", 0.0, field);
        typed.response.on_hover_text(tr("What each layer above the background is, from the back to the front, separated by commas. Without a list the model picks the main objects and the text"));
        submit = typed.submitted;
        ui.add_space(6.0);
        widgets::checkbox(ui, &mut st.original, tr("Keep the original pixels")).on_hover_text(tr(
            "Each layer keeps this layer's own pixels where its object is solid and nothing covers it, so the group looks as the layer did. Only soft edges, shadows and what was hidden are drawn by the model. Off: the model's pixels everywhere",
        ));
    });
    app.ui.ai_gen.split = st;
    ui.add_space(8.0);

    let why = blocked(app);
    let line = match (job, &why) {
        (Some(job), _) => if job.message.is_empty() { job.label.clone() } else { job.message.clone() },
        (None, Some(why)) => why.clone(),
        (None, None) => estimate_line(&app.ui.ai_gen.split),
    };
    let (mut clicked, mut cancel) = (false, None);
    let left = room.map(|r| r - (ui.cursor().top() - top));
    super::tab_foot(ui, left, Some((line, why.is_some() && !busy)), |ui| {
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
            clicked = ui.add_enabled_ui(why.is_none(), |ui| widgets::primary_button(ui, tr("Split into Layers"), 160.0)).inner.clicked();
        });
    });
    if let Some(id) = cancel {
        crate::jobs_ui::cancel(app, id);
    }
    if !busy && why.is_none() && (clicked || submit) {
        start(app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tab_asks_the_engine_for_what_it_shows() {
        let mut st = SplitUi::default();
        assert_eq!(params(&st), json!({"pixels": "original", "size": SIZE}));
        st.count = 4;
        assert_eq!(params(&st)["count"], 4);
        // A list says what the layers are, and so how many: the count no longer goes.
        st.names = " mug, , plant ;sign".into();
        let p = params(&st);
        assert_eq!((&p["layers"], p.get("count")), (&json!(["mug", "plant", "sign"]), None));
        st.original = false;
        assert_eq!(params(&st)["pixels"], "model");
    }

    #[test]
    fn the_estimate_follows_how_many_layers_are_wanted() {
        let auto = SplitUi::default();
        let three = SplitUi { names: "mug, plant".into(), ..SplitUi::default() };
        let six = SplitUi { count: 6, ..SplitUi::default() };
        assert_eq!((auto.expected(), three.expected(), six.expected()), ((MIN_LAYERS, MAX_LAYERS), (3, 3), (6, 6)));
        // A range when the model chooses, one figure otherwise.
        assert!(estimate_line(&auto).contains('\u{2013}'));
        assert!(!estimate_line(&three).contains('\u{2013}'));
    }
}
