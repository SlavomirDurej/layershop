//! LayerShop: upstream PhotoCraft's own AI features, kept out of the way of LayerShop's.
//!
//! LayerShop has its own generative AI (Window › AI Gen: local models on ComfyUI, and cloud
//! providers). Upstream PhotoCraft adds AI features of its own with its releases. Showing both
//! would give one job two buttons, and upstream's do less, so every upstream AI entry point is
//! named here once:
//!
//! - [`HIDDEN`]: out of the menu bar, the layer row menu, the Layers panel menu and the canvas
//!   selection menus (their tables leave the rows out).
//! - [`REROUTED`]: its buttons and menu items open the LayerShop tab that does the job.
//! - [`KEPT`]: names AI or generation but is not an image model, so it stays as upstream has it.
//!
//! Only the desktop UI changes. An agent's `engine.execute` still runs upstream's engine command;
//! a menu click sent over the control channel (`ui.menu.invoke`) is rerouted like a person's.
//!
//! When an upstream merge brings an AI entry point this file does not name, the tests below fail:
//! add it to one of the three lists.

use craft::ui::menu::PanelRow;
use photocraft_engine::layer_menu_cmds::blend_into_scene;

/// Upstream AI commands with no LayerShop counterpart, out of the menus. Run anyway (by an agent
/// or a recorded action) they do what upstream's do.
pub const HIDDEN: &[&str] = &[
    // Layer › AI Blend into Scene: needs upstream's AI service, which LayerShop does not set up.
    blend_into_scene::ID,
    // Edit › AI Fill… and the selection menus' row: a placeholder, greyed until upstream has the
    // command. LayerShop fills with a model from Edit › Fill › Contents › AI Gen.
    AI_FILL,
];

/// Upstream's Edit › AI Fill… (`edit.generativeFill`), which has a menu row but no command yet.
const AI_FILL: &str = "edit.generativeFill";

/// Upstream commands whose buttons and menu items open a LayerShop tab instead, as (upstream id,
/// LayerShop id).
pub const REROUTED: &[(&str, &str)] = &[
    // Remove Background (the floating task bar, Properties › Quick Actions): upstream's cut-out
    // without a model. AI Gen › Edit › Remove BG cuts out with one.
    ("layer.removeBackground", crate::ai_gen_ui::remove_bg::MENU),
    // Edit › Content-Aware Fill… (and the canvas selection menus' row): upstream's patch-based
    // fill, which leaves visible seams on most photos. AI Gen › Edit › Change fills the selection
    // with the Generative Fill model and a prompt to continue its surroundings.
    ("edit.contentAwareFill", crate::ai_gen_ui::fill::MENU),
];

/// Upstream ids that name AI or generation and stay as upstream has them.
pub const KEPT: &[&str] = &[
    // Edit › Preferences › AI Integrations…: the page where agents (MCP clients) are let in.
    "edit.preferences.integrations",
    // A PSD made in PhotoCraft keeps its generative layers' variations; this shows another one.
    photocraft_engine::generative_cmds::SELECT_VARIATION,
    // Window › Agent: the person's own command-line agent (Claude Code, Codex, OpenCode) driving the
    // app through its MCP tools, as an outside agent does after AI Integrations lets it in. Not an
    // image model, and only offered with the ArtCraft suite's AI-MCP flag.
    "window.panel.agent",
];

/// Whether `id` is an upstream AI command LayerShop leaves out of its menus.
pub fn hidden(id: &str) -> bool {
    HIDDEN.contains(&id)
}

/// The LayerShop command an upstream AI command's buttons run instead, if it has one.
pub fn rerouted(id: &str) -> Option<&'static str> {
    REROUTED.iter().find(|(from, _)| *from == id).map(|(_, to)| *to)
}

/// A panel menu's `rows` without the [`HIDDEN`] commands, in its submenus too.
pub(crate) fn panel_rows_shown(rows: Vec<PanelRow>) -> Vec<PanelRow> {
    rows.into_iter()
        .filter_map(|row| match row {
            PanelRow::Submenu(label, rows) => Some(PanelRow::Submenu(label, panel_rows_shown(rows))),
            PanelRow::SubmenuEnabled(label, enabled, rows) => Some(PanelRow::SubmenuEnabled(label, enabled, panel_rows_shown(rows))),
            PanelRow::Keyed(key, row) => panel_rows_shown(vec![*row]).pop().map(|row| PanelRow::Keyed(key, Box::new(row))),
            row => (!panel_row_hidden(&row)).then_some(row),
        })
        .collect()
}

fn panel_row_hidden(row: &PanelRow) -> bool {
    match row {
        PanelRow::Command(c) | PanelRow::Labelled(_, c) | PanelRow::Alternated(c, _) | PanelRow::Shortcut(c, _) => hidden(&c.id),
        PanelRow::Tinted(_, row) => panel_row_hidden(row),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::PhotocraftApp;

    /// LayerShop's own AI ids: its engine commands, the AI Gen panel's and the local AI setup's.
    fn layershop(id: &str) -> bool {
        id.starts_with("ai.")
            || id == crate::ai_gen_ui::PANEL
            || id.starts_with("window.panel.aiGen.")
            || id == format!("edit.preferences.{}", photocraft_engine::prefs::GENERATIVE_AI.0)
            || crate::ai_gen_ui::handles(id)
            || crate::ai_setup_ui::handles(id)
    }

    /// A label that offers AI: the word "AI" or "Agent", generation (not File › Generate's image assets,
    /// which are slices), or upstream's Remove Background.
    fn offers_ai(label: &str) -> bool {
        label.split(|c: char| !c.is_alphanumeric()).any(|word| word == "AI" || word == "Agent")
            || label.contains("Generative")
            || label.to_lowercase().contains("remove background")
    }

    fn named(id: &str) -> bool {
        hidden(id) || rerouted(id).is_some() || KEPT.contains(&id)
    }

    /// Every menu item and engine command that offers AI is LayerShop's or named here, so an
    /// upstream merge can't slip a second AI button in beside LayerShop's.
    #[test]
    fn every_upstream_ai_entry_point_is_hidden_rerouted_or_kept() {
        let menu = crate::menu_catalog::CATALOG.iter().map(|&(_, label, _, id)| (id, label));
        let engine = photocraft_engine::command_specs().iter().map(|c| (c.id, c.label));
        let unnamed: Vec<_> = menu.chain(engine).filter(|(id, label)| offers_ai(label) && !layershop(id) && !named(id)).collect();
        assert!(unnamed.is_empty(), "upstream AI entry points `upstream_ai` doesn't name: {unnamed:?}");
    }

    /// A renamed upstream id would bring its button back unnoticed: every id named here is still
    /// a command, and every LayerShop id a reroute leads to is handled.
    #[test]
    fn every_named_upstream_id_is_still_a_command() {
        let exists = |id: &str| photocraft_engine::commands::find(id).is_some() || crate::menu_catalog::CATALOG.iter().any(|m| m.3 == id);
        let upstream = HIDDEN.iter().chain(KEPT).copied().chain(REROUTED.iter().map(|(from, _)| *from));
        let gone: Vec<_> = upstream.filter(|id| !exists(id)).collect();
        assert!(gone.is_empty(), "no longer upstream commands: {gone:?}");
        assert!(REROUTED.iter().all(|(_, to)| crate::ai_gen_ui::handles(to)));
    }

    /// A document whose top layer is a small pixel layer: Blend into Scene is live for it.
    fn small_layer() -> Box<PhotocraftApp> {
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), Default::default());
        app.run("file.new", json!({"width": 80, "height": 60, "background": "white"})).unwrap();
        app.run("layer.new.layer", json!({})).unwrap();
        app.run("select.rect", json!({"x": 20, "y": 20, "width": 20, "height": 20})).unwrap();
        app.run("edit.fill", json!({"color": "#3070c0"})).unwrap();
        app.run("select.deselect", json!({})).unwrap();
        app
    }

    #[test]
    fn hidden_commands_leave_the_menu_bar_the_row_menu_and_the_layers_panel_menu() {
        let app = small_layer();
        // Those with an engine command are live for this layer (AI Fill has none yet: its rows are greyed).
        let mut commands = HIDDEN.iter().filter(|id| photocraft_engine::commands::find(id).is_some());
        assert!(commands.clone().count() > 0 && commands.all(|id| crate::menus::is_enabled(&app, id)), "upstream offers them for this layer");
        let bar: Vec<String> = crate::menus::menu_rows(&app).into_iter().map(|r| r.command.id).collect();
        assert!(!bar.iter().any(|id| hidden(id)), "{bar:?}");
        let layer = app.session.active().unwrap().active_layer.unwrap();
        let rows = crate::layers_panel_nodes::row_menu_values(&app, layer);
        assert!(!rows.iter().flatten().any(|(id, _)| hidden(id)), "{rows:?}");
        let panel = crate::panel_docking::customized_rows(&app, "layers");
        let listed = |row: &craft::ui::menu::PanelRow| matches!(row, craft::ui::menu::PanelRow::Command(c) | craft::ui::menu::PanelRow::Shortcut(c, _) if hidden(&c.id));
        assert!(!panel.iter().any(listed));
    }

    /// The canvas selection menus list Content-Aware Fill… but not upstream's greyed AI Fill….
    #[test]
    fn hidden_commands_leave_the_canvas_selection_menus() {
        use crate::canvas_tool_menu::{MEASURED_SELECTION_MENU, SELECTION_MENU};
        for menu in [SELECTION_MENU, MEASURED_SELECTION_MENU] {
            let ids: Vec<&str> = menu.iter().flatten().map(|(_, id)| *id).collect();
            assert!(ids.contains(&"edit.contentAwareFill") && !ids.iter().any(|id| hidden(id)), "{ids:?}");
        }
    }

    #[test]
    fn a_rerouted_button_opens_the_layershop_tab_and_leaves_the_document_as_it_was() {
        let mut app = small_layer();
        let ctx = app.ctx().clone();
        let history = app.session.active().unwrap().history.past_len();
        crate::menus::invoke(&mut app, &ctx, "layer.removeBackground", json!({})).unwrap();
        assert!(crate::ai_gen_ui::remove_bg::tab_open(&app), "AI Gen › Edit › Remove BG in front");
        assert_eq!(app.session.active().unwrap().history.past_len(), history, "nothing cut out");
        // An agent's engine call still runs upstream's command.
        app.run("layer.removeBackground", json!({})).unwrap();
        assert!(app.session.active().unwrap().history.past_len() > history);
    }
}
