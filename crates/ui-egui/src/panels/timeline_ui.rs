//! Window › Timeline: the panel that creates and drives the document timeline. The registry shows `body` in the
//! dock. All actions run the engine `timeline.*` commands, so the control channel drives it the same way.

use craft::behavior::IconId;
use craft::theme::variant::Tone;
use craft::timeline::PlaybackClock;
use craft::timeline::time::{FrameRate, Tick, TimeRange};
#[cfg(test)]
use craft::timeline::ui::TransportWords;
use craft::timeline::ui::{TransportBar, TransportButton};
use craft::ui::buttons::{Button, IconButton};
use craft::ui::contract::{Bind, Props as _, Show as _, ShowContainer as _, clicked};
use craft::ui::display::{Shade, Text};
use craft::ui::layout::RowAlign;
use craft::ui::layout_components::{Row, Stack};
use craft::ui::notices::{Notice, NoticeLayout};
use craft::ui::runtime::frame::request_repaint_after;
use craft::ui::style::TypeRole;
use craft::ui::value_drag::Slider;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::PhotocraftApp;

/// Timeline panel view state: the playback clock. Whether the panel is open is the workspace's.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TimelineUi {
    /// Drives playback; the playhead follows its position while it runs.
    #[serde(skip)]
    clock: PlaybackClock,
}

/// `PlaybackClock` has no equality; two states are equal when both play or both are stopped.
impl PartialEq for TimelineUi {
    fn eq(&self, other: &Self) -> bool {
        self.playing() == other.playing()
    }
}

impl TimelineUi {
    /// Whether playback runs.
    pub fn playing(&self) -> bool {
        self.clock.is_playing()
    }
}

/// Stops playback with the playhead at the frame the active document shows. For a stop that comes from outside
/// the body (the panel closing), where no frame time is at hand.
pub(crate) fn stop(app: &mut PhotocraftApp) {
    let at = app.session.active().and_then(|d| d.doc.timeline.as_ref()).map_or(Tick(0), |tl| FrameRate::from_f64(f64::from(tl.fps)).tick_of(tl.current as i64));
    app.ui.timeline.clock.halt(at);
}

/// Starts playback from the frame the active document shows: the AI Gen panel's Play, which runs
/// without the Timeline panel ([`tick`] advances it then).
pub(crate) fn play(app: &mut PhotocraftApp, now: f64) {
    let Some(tl) = app.session.active().and_then(|d| d.doc.timeline.clone()) else { return };
    let rate = FrameRate::from_f64(f64::from(tl.fps));
    let clock = &mut app.ui.timeline.clock;
    clock.set_loop(Some(TimeRange::new(Tick(0), rate.tick_of((tl.duration as i64).max(1)))));
    clock.play(now, rate.tick_of(tl.current as i64), 1.0, false);
}

/// Once per pass: playback started elsewhere (the AI Gen panel's Play) runs while the Timeline panel
/// isn't showing; the panel's own body advances it when it is.
pub(crate) fn tick(app: &mut PhotocraftApp, ctx: &egui::Context) {
    if !app.ui.timeline.playing() || crate::panel_docking::is_front(app, "timeline") {
        return;
    }
    let now = ctx.input(|i| i.time);
    let Some(tl) = app.session.active().and_then(|d| d.doc.timeline.clone()) else {
        app.ui.timeline.clock.stop(now);
        return;
    };
    let rate = FrameRate::from_f64(f64::from(tl.fps));
    let at = app.ui.timeline.clock.position(now);
    let frame = rate.frame_at(at);
    if frame != tl.current as i64 {
        let _ = app.run("timeline.setFrame", json!({ "frame": frame.max(0) as u64 }));
    }
    request_repaint_after(ctx, rate.tick_of(frame + 1).saturating_sub(at).seconds());
}

/// A frame rate as the panel shows it: whole rates as they are, others to one decimal (3.3).
fn fps_label(fps: f32) -> String {
    if (fps - fps.round()).abs() < 0.05 { format!("{:.0}", fps) } else { format!("{:.1}", fps) }
}

/// Export GIF…: ask where, then render the timeline there as one looping GIF
/// (`file.export.renderVideo` with `format: gif`).
pub fn save_gif(app: &mut PhotocraftApp) -> Result<Value, String> {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = app;
        Err("Export GIF to a local file is unavailable on the web".into())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let st = app.session.active().ok_or("no document")?;
        let doc = st.doc.id;
        let source = st.path.clone().unwrap_or_else(|| st.doc.name.clone());
        let suggested = std::path::Path::new(&source).with_extension("gif").to_string_lossy().into_owned();
        app.pick_save(&suggested, move |app, path| {
            let file = std::path::Path::new(&path);
            let dir = file.parent().map(|d| d.to_string_lossy().into_owned()).filter(|d| !d.is_empty()).unwrap_or_else(|| ".".into());
            let name = file.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            app.with_document(doc, |app| app.run("file.export.renderVideo", json!({"dir": dir, "name": name, "format": "gif"})))
        })
    }
}

/// The transport row: Play/Pause, Stop, then the frame steps.
fn buttons() -> [TransportButton; 4] {
    [TransportButton::PlayStop, TransportButton::custom("stop", IconId::new("square"), "Stop"), TransportButton::StepBack, TransportButton::StepForward]
}

/// The `timeline` panel body.
pub(crate) fn body(app: &mut PhotocraftApp, ui: &mut egui::Ui) {
    let now = ui.ctx().input(|i| i.time);
    if app.session.active().is_none() {
        app.ui.timeline.clock.stop(now);
        let _ = Notice::new(Tone::Neutral, tl!("Open a document to use the timeline.")).layout(NoticeLayout::Centred).show(ui);
        return;
    }
    let tl = app.session.active().and_then(|d| d.doc.timeline.clone());
    let mut act: Option<(&'static str, Value)> = None;
    // Video layers left without a timeline (it was deleted): a new one fits them.
    let videos = app.session.active().map_or(0, |d| d.doc.walk().iter().filter(|(_, _, l)| l.video.is_some()).count());
    let Some(tl) = tl else {
        app.ui.timeline.clock.stop(now);
        Row::new().fill_width().align(RowAlign::Center).show(ui, |ui, _| {
            Stack::new().show(ui, |ui, _| {
                if clicked(&Button::new(tl!("Create Video Timeline")).show(ui)) {
                    // Sized for the video layers there are (timeline.create's defaults), else 30 @ 30.
                    act = Some(("timeline.create", if videos > 0 { json!({}) } else { json!({ "duration": 30, "fps": 30.0 }) }));
                }
                if videos > 0 {
                    let n = videos.to_string();
                    let text = crate::i18n::fmt(
                        &crate::i18n::trn(
                            crate::i18n::current(),
                            videos as u64,
                            "{n} video layer doesn't play without a timeline: create one for it",
                            "{n} video layers don't play without a timeline: create one for them",
                        ),
                        &[("n", &n)],
                    );
                    Text::new(text).tone(Tone::Warn).show(ui);
                } else {
                    Text::new(tl!("30 frames @ 30 fps")).shade(Shade::Muted).show(ui);
                }
            });
        });
        if let Some((cmd, p)) = act {
            let _ = app.run(cmd, p);
        }
        return;
    };

    let rate = FrameRate::from_f64(f64::from(tl.fps));
    let duration = tl.duration as i64;
    let current = tl.current as i64;
    let clock = &mut app.ui.timeline.clock;
    clock.set_loop(Some(TimeRange::new(Tick(0), rate.tick_of(duration.max(1)))));

    // Playback: the playhead follows the clock; the next pass is asked for at the next frame boundary.
    let mut frame_from_clock = None;
    if clock.is_playing() {
        let at = clock.position(now);
        let frame = rate.frame_at(at);
        if frame != current {
            frame_from_clock = Some(frame);
        }
        request_repaint_after(ui.ctx(), rate.tick_of(frame + 1).saturating_sub(at).seconds());
    }
    if let Some(frame) = frame_from_clock {
        let _ = app.run("timeline.setFrame", json!({ "frame": frame as u64 }));
    }
    let current = frame_from_clock.unwrap_or(current);

    let playing = app.ui.timeline.playing();
    let mut export_gif = false;
    let mut stop = false;
    let mut toggle = false;
    let buttons = buttons();
    Row::new().fill_width().align(RowAlign::SpaceBetween).show(ui, |ui, _| {
        Row::new().show(ui, |ui, _| {
            let bar = TransportBar::new(tl!("Transport"), &buttons).playing(playing).editable(false).show(ui);
            match bar.pressed {
                Some(TransportButton::PlayStop) => toggle = true,
                Some(TransportButton::Custom { id, .. }) if id == "stop" => {
                    if !playing {
                        act = Some(("timeline.setFrame", json!({ "frame": 0 })));
                    }
                    stop = true;
                }
                Some(TransportButton::StepBack) => {
                    stop = true;
                    act = Some(("timeline.previousFrame", json!({})));
                }
                Some(TransportButton::StepForward) => {
                    stop = true;
                    act = Some(("timeline.nextFrame", json!({})));
                }
                _ => {}
            }
            let shown =
                crate::i18n::fmt(crate::i18n::t("Frame {current} / {total}"), &[("current", &(current + 1).to_string()), ("total", &tl.duration.to_string())]);
            Text::new(shown).role(TypeRole::Mono).show(ui);
            Text::new(format!("{:.2}s", tl.time())).role(TypeRole::Mono).shade(Shade::Muted).show(ui);
        });
        Row::new().show(ui, |ui, _| {
            let tip = if videos > 0 {
                tl!("Delete Timeline: the video layers stay, but don't play until a timeline is made again")
            } else {
                tl!("Delete Timeline")
            };
            if clicked(&IconButton::new(IconId::new("trash")).label(tl!("Delete Timeline")).tooltip(tip).show(ui)) {
                stop = true;
                act = Some(("timeline.delete", json!({})));
            }
            Text::new(format!("{} fps", fps_label(tl.fps))).shade(Shade::Muted).show(ui);
            if clicked(&Button::new(tl!("Export GIF…")).tooltip(tl!("Save the timeline as a looping animated GIF")).show(ui)) {
                stop = true;
                export_gif = true;
            }
        });
    });

    // Scrubber: the playhead across the duration.
    if duration > 1 {
        let slid = Slider::new(Bind::given(current as f64), 0.0..=(duration - 1) as f64).step(1.0).label(tl!("Playhead")).show(ui);
        if slid.events.began() {
            stop = true;
        }
        if let Some(value) = slid.value().copied() {
            stop = true;
            act = Some(("timeline.setFrame", json!({ "frame": value.round() as u64 })));
        }
    }

    track_rows(app, ui, tl.duration, current.max(0) as usize);

    if stop {
        app.ui.timeline.clock.stop(now);
    } else if toggle {
        app.ui.timeline.clock.toggle(now, rate.tick_of(current));
    }
    if let Some((cmd, p)) = act {
        let _ = app.run(cmd, p);
    }
    if export_gif && let Err(e) = save_gif(app) {
        crate::notices::error(app, format!("{}: {e}", tl!("Export GIF")));
    }
}

#[cfg(test)]
mod fps_label_tests {
    #[test]
    fn rates_read_as_numbers() {
        assert_eq!((super::fps_label(30.0), super::fps_label(3.3333), super::fps_label(24.97)), ("30".into(), "3.3".into(), "25".into()));
    }
}

/// Height of a track row, in points.
const TRACK_HEIGHT: f32 = 22.0;
/// Width of the track-name column, in points.
const TRACK_NAME_WIDTH: f32 = 120.0;

/// The tracks under the scrubber, top to bottom: a video track per layer (the Background has none) with its clip
/// across the timeline, then the audio track, which holds no clips. Read-only: the rows show `timeline.info`'s tracks.
fn track_rows(app: &PhotocraftApp, ui: &mut egui::Ui, duration: usize, current: usize) {
    let Some(doc) = app.session.active().map(|d| d.doc.clone()) else { return };
    let tokens = crate::theme::Tokens::get(ui.ctx());
    for track in photocraft_doc::layer_tracks(&doc) {
        let first = track.clip_start + 1;
        let last = track.clip_start + track.clip_len;
        let described = crate::i18n::fmt(
            crate::i18n::t("{name}: clip from frame {first} to {last}"),
            &[("name", &track.name), ("first", &first.to_string()), ("last", &last.to_string())],
        );
        track_row(ui, &tokens, &track.name, &described, Some((track.clip_start, track.clip_len)), duration, current);
    }
    let audio = tl!("Audio Track");
    let described = crate::i18n::fmt(crate::i18n::t("{name}: no clips"), &[("name", audio)]);
    track_row(ui, &tokens, audio, &described, None, duration, current);
}

/// One track row: the name, then the lane with the clip (`start`, `len` in frames) and the playhead.
fn track_row(ui: &mut egui::Ui, t: &crate::theme::Tokens, name: &str, described: &str, clip: Option<(usize, usize)>, duration: usize, current: usize) {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), TRACK_HEIGHT), egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ListItem, true, described));
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter_at(rect);
    let split = (rect.left() + TRACK_NAME_WIDTH).min(rect.right());
    let name_rect = egui::Rect::from_min_max(rect.min, egui::pos2(split, rect.bottom()));
    let lane = egui::Rect::from_min_max(egui::pos2(split, rect.top() + 1.0), egui::pos2(rect.right(), rect.bottom() - 1.0));
    let galley = painter.layout_no_wrap(name.to_owned(), egui::TextStyle::Body.resolve(ui.style()), t.text);
    painter.with_clip_rect(name_rect.shrink2(egui::vec2(4.0, 0.0))).galley(
        egui::pos2(name_rect.left() + 4.0, rect.center().y - galley.size().y / 2.0),
        galley,
        t.text,
    );
    painter.rect_filled(lane, t.radius_sm, t.field);
    let frames = duration.max(1) as f32;
    let x_of = |frame: usize| lane.left() + lane.width() * (frame as f32 / frames).min(1.0);
    if let Some((start, len)) = clip {
        let clip_rect = egui::Rect::from_min_max(egui::pos2(x_of(start), lane.top() + 2.0), egui::pos2(x_of(start + len), lane.bottom() - 2.0));
        painter.rect_filled(clip_rect, t.radius_sm, t.accent_soft);
        painter.rect_stroke(clip_rect, t.radius_sm, egui::Stroke::new(1.0, t.accent_border), egui::StrokeKind::Inside);
    }
    let x = x_of(current) + lane.width() / frames / 2.0;
    painter.vline(x, lane.y_range(), egui::Stroke::new(1.0, t.accent));
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::vec2;
    use egui_kittest::{Harness, kittest::NodeT as _, kittest::Queryable};

    fn frame(h: &Harness<'static, Box<PhotocraftApp>>) -> u64 {
        h.state().session.active().unwrap().doc.timeline.as_ref().unwrap().current as u64
    }

    /// Starts playback with the Play button, so the clock starts from the playhead's frame.
    fn play(h: &mut Harness<'static, Box<PhotocraftApp>>) {
        h.get_by_label(TransportWords::default().play_stop.as_str()).click();
        h.run_steps(2);
        assert!(h.state().ui.timeline.playing());
    }

    #[test]
    fn stop_step_and_scrub_pause_playback_and_second_stop_rewinds() {
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        app.run("file.new", json!({"width": 100, "height": 80})).unwrap();
        app.run("timeline.create", json!({"duration": 10, "fps": 30.0})).unwrap();
        let mut h =
            Harness::builder().with_context(app.ctx().clone()).with_size(vec2(1000.0, 700.0)).with_step_dt(0.001).build_ui_state(|ui, app| body(app, ui), app);
        h.run_steps(2);

        // The Play button starts playback.
        play(&mut h);

        // The first Stop pauses; a second one rewinds to frame 0.
        h.get_by_label("Stop").click();
        h.run_steps(2);
        assert!(!h.state().ui.timeline.playing(), "first Stop pauses playback");
        h.state_mut().run("timeline.setFrame", json!({"frame": 5})).unwrap();
        h.run_steps(1);
        assert_eq!(frame(&h), 5, "a stopped clock leaves the playhead alone");
        h.get_by_label("Stop").click();
        h.run_steps(2);
        assert!(!h.state().ui.timeline.playing());
        assert_eq!(frame(&h), 0);

        // The frame steps pause playback.
        let words = TransportWords::default();
        play(&mut h);
        h.get_by_label(words.step_forward.as_str()).click();
        h.run_steps(2);
        assert!(!h.state().ui.timeline.playing(), "Next frame pauses playback");
        assert_eq!(frame(&h), 1);
        play(&mut h);
        h.get_by_label(words.step_back.as_str()).click();
        h.run_steps(2);
        assert!(!h.state().ui.timeline.playing(), "Previous frame pauses playback");
        assert_eq!(frame(&h), 0);

        // Scrubbing the playhead pauses playback and moves the frame.
        play(&mut h);
        let slider = h.get_by_role(egui::accesskit::Role::Slider).rect();
        let target = egui::pos2(slider.right() - 8.0, slider.center().y);
        h.event(egui::Event::PointerMoved(target));
        h.event(egui::Event::PointerButton { pos: target, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE });
        h.step();
        h.event(egui::Event::PointerButton { pos: target, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE });
        h.run_steps(2);
        assert!(!h.state().ui.timeline.playing(), "scrubbing pauses playback");
        assert!(frame(&h) > 0);
    }

    /// #18171: the panel lists a track per layer and the audio track, never one for the Background; Layer from
    /// Background adds the converted layer's track below the others.
    #[test]
    fn tracks_list_the_layers_without_the_background() {
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        app.run("file.new", json!({"width": 400, "height": 300, "background": "white"})).unwrap();
        app.run("layer.new.layer", json!({"name": "Top"})).unwrap();
        app.run("timeline.create", json!({})).unwrap();
        let mut h = Harness::builder().with_context(app.ctx().clone()).with_size(vec2(1000.0, 700.0)).build_ui_state(|ui, app| body(app, ui), app);
        h.run_steps(2);
        let rows = |h: &Harness<'static, Box<PhotocraftApp>>| -> Vec<String> {
            h.query_all_by_role(egui::accesskit::Role::ListItem).filter_map(|n| n.accesskit_node().label()).collect()
        };
        let before = rows(&h);
        assert!(before.iter().any(|l| l.starts_with("Top:")) && before.iter().any(|l| l.starts_with("Audio Track:")), "{before:?}");
        assert!(!before.iter().any(|l| l.starts_with("Background")), "no track for the Background: {before:?}");
        h.state_mut().run("layer.new.layerFromBackground", json!({})).unwrap();
        h.run_steps(2);
        let after = rows(&h);
        let at = |name: &str| after.iter().position(|l| l.starts_with(name)).unwrap_or_else(|| panic!("no {name} row: {after:?}"));
        assert!(at("Top:") < at("Layer 0:") && at("Layer 0:") < at("Audio Track:"), "{after:?}");
    }
}
