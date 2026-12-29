//! Preferences › Generative AI › **Support**: help first, then a request. Three cards: where to
//! report a problem (the issue tracker), where to learn the app (the guides and the videos), and,
//! under "Enjoy using PhotoCraft?", a Buy me a coffee button that opens the developer's PayPal
//! page. Every link opens in the browser.
//! The page is short enough that the coffee button shows without scrolling at the window's
//! opening size.

use egui::{RichText, Stroke};
use serde_json::{Map, Value, json};

use super::{OPEN_URL, tr};
use crate::ai_widgets as widgets;
use crate::links;
use crate::theme::{self, Tokens};

/// The page's key among the section's pages.
pub(super) const PAGE: &str = "support";

/// Gap between the cards, across and down.
const GAP: f32 = 10.0;
/// Narrower than this, a column would squeeze its text: the two help cards stack instead.
const MIN_COLUMN: f32 = 230.0;
/// The coffee button's least width.
const COFFEE_WIDTH: f32 = 170.0;

/// The page: the two help cards side by side (stacked when the window is narrow), and the
/// coffee card across the width under them.
pub(super) fn page(ui: &mut egui::Ui, f: &mut Map<String, Value>) {
    let mut open: Option<&'static str> = None;
    let problem = |ui: &mut egui::Ui, min_h: f32, open: &mut Option<&'static str>| {
        card(ui, "bug", tr("Something not working?"), min_h, |ui| {
            para(ui, tr("Found a bug, or something doesn't work as you expect? Let me know on GitHub; a screenshot helps."), ui.available_width());
            ui.add_space(8.0);
            if link(ui, tr("Report a problem"), links::ISSUES) {
                *open = Some(links::ISSUES);
            }
        })
    };
    let learn = |ui: &mut egui::Ui, min_h: f32, open: &mut Option<&'static str>| {
        card(ui, "book-open", tr("Get more out of PhotoCraft"), min_h, |ui| {
            para(ui, tr("Step-by-step guides to creating, editing and every AI tool, and videos that show them in action."), ui.available_width());
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                if link(ui, tr("Getting started"), links::TUTORIALS) {
                    *open = Some(links::TUTORIALS);
                }
                if link(ui, tr("Video guides"), links::VIDEOS) {
                    *open = Some(links::VIDEOS);
                }
            });
        })
    };
    let column = (ui.available_width() - GAP) / 2.0;
    if column >= MIN_COLUMN {
        // Both cards as tall as the taller one: last frame's natural heights, kept in memory.
        let id = ui.scope_id().with("support_cards_height");
        let min_h = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0);
        let mut tallest = 0.0_f32;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            let layout = egui::Layout::top_down(egui::Align::Min);
            tallest = tallest.max(ui.allocate_ui_with_layout(egui::vec2(column, 0.0), layout, |ui| problem(ui, min_h, &mut open)).inner);
            tallest = tallest.max(ui.allocate_ui_with_layout(egui::vec2(column, 0.0), layout, |ui| learn(ui, min_h, &mut open)).inner);
        });
        if (tallest - min_h).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(id, tallest));
            ui.ctx().request_repaint();
        }
    } else {
        problem(ui, 0.0, &mut open);
        ui.add_space(GAP);
        learn(ui, 0.0, &mut open);
    }
    ui.add_space(GAP);
    // The coffee card: its text and, beside it, the button.
    card(ui, "coffee", tr("Enjoy using PhotoCraft?"), 0.0, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            let text_width = (ui.available_width() - COFFEE_WIDTH - 16.0).max(120.0);
            let text = tr("PhotoCraft is free, and made in spare time by a single developer. Keeping it up to date with new AI models and with the editor it is built on takes many hours, and I read every bug report and feature request. If it saves you time or you enjoy using it, a coffee helps keep it going. Thank you!");
            ui.allocate_ui_with_layout(egui::vec2(text_width, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| para(ui, text, text_width));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let tip = tr("Opens PayPal in your browser");
                if widgets::primary_icon_button(ui, "coffee", tr("Buy me a coffee"), COFFEE_WIDTH).on_hover_text(tip).clicked() {
                    open = Some(links::SUPPORT);
                }
            });
        });
    });
    if let Some(url) = open {
        f.insert(OPEN_URL.into(), json!(url));
    }
}

/// One card: icon and heading, then `body`; its inside at least `min_h` tall. Returns the height
/// its content needs, without `min_h`.
fn card(ui: &mut egui::Ui, icon: &str, heading: &str, min_h: f32, body: impl FnOnce(&mut egui::Ui)) -> f32 {
    let t = Tokens::get(ui.ctx());
    let frame = egui::Frame::new().fill(t.card).stroke(Stroke::new(1.0, t.card_border)).corner_radius(t.radius).inner_margin(egui::Margin::symmetric(14, 10));
    frame
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(min_h);
            let top = ui.cursor().top();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                widgets::icon(ui, icon, 16.0, t.accent_text);
                ui.label(RichText::new(heading).font(theme::semibold(14.0)).color(t.text));
            });
            ui.add_space(2.0);
            body(ui);
            ui.cursor().top() - top
        })
        .inner
}

/// A card's paragraph, wrapped at `width`.
fn para(ui: &mut egui::Ui, text: &str, width: f32) {
    let t = Tokens::get(ui.ctx());
    super::enhance::wrapped(ui, text, t.text_dim, 12.5, width);
}

/// A link in the accent colour with an outward arrow, which opens `url` in the browser: underlined,
/// so it reads as a link and not as a field. Returns its click.
fn link(ui: &mut egui::Ui, text: &str, url: &str) -> bool {
    let t = Tokens::get(ui.ctx());
    let r = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            let r = ui.add(egui::Label::new(RichText::new(text).color(t.accent_text).size(12.5).underline()).sense(egui::Sense::click()));
            widgets::icon(ui, "external-link", 12.0, t.accent_text);
            r
        })
        .inner;
    if r.has_focus() {
        ui.painter().rect_stroke(r.rect.expand(2.0), t.radius_sm, Stroke::new(1.0, t.accent), egui::StrokeKind::Outside);
    }
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, text));
    r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(url).clicked()
}
