//! #38: an API key pasted on Preferences › Generative AI › API Keys is stored when the real window is confirmed — by
//! OK, by Enter, or by Apply, which a typed key alone enables.
use super::*;
use egui::accesskit::Role;
use egui::{Modifiers, PointerButton, Pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable};
use photocraft_engine::Session;
use std::sync::{Arc, Mutex};

type H = Harness<'static, Box<PhotocraftApp>>;

/// The app with Preferences open on Generative AI › API Keys; `file` receives what the app saves as its keys file.
fn keys_page(file: Arc<Mutex<Option<String>>>) -> H {
    let mut h = Harness::builder().with_size(egui::vec2(1600.0, 1100.0)).with_max_steps(64).build_eframe(move |cc| {
        PhotocraftApp::setup_context(&cc.egui_ctx, Default::default());
        let services = crate::Services {
            save_ai_keys: Some(Box::new(move |text: &str| {
                *file.lock().unwrap() = Some(text.to_string());
                Ok(())
            })),
            ..Default::default()
        };
        let mut app = PhotocraftApp::with_context(cc.egui_ctx.clone(), Session::new(), services);
        app.background_jobs = false;
        crate::prefs_ui::open_preferences(&mut app, photocraft_engine::prefs::GENERATIVE_AI.0);
        app
    });
    h.run_steps(6);
    let tab = h.get_by_label("API Keys").rect().center();
    click(&mut h, tab);
    h
}

fn click(h: &mut H, at: Pos2) {
    h.hover_at(at);
    h.run_steps(1);
    h.event(egui::Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.run_steps(1);
    h.event(egui::Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(3);
}

fn press(h: &mut H, key: egui::Key, modifiers: Modifiers) {
    h.event(egui::Event::ModifiersChanged(modifiers));
    h.event(egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers });
    h.event(egui::Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers });
    h.event(egui::Event::ModifiersChanged(Modifiers::NONE));
}

/// Click `label`'s key field and paste `key` into it with Ctrl+V, as the window gets it on Windows.
fn paste_key(h: &mut H, label: &str, key: &str) {
    let field = h.get_by_role_and_label(Role::PasswordInput, &format!("{label} API key")).rect().center();
    click(h, field);
    let ctrl = Modifiers::CTRL | Modifiers::COMMAND;
    press(h, egui::Key::V, ctrl);
    h.event(egui::Event::Paste(key.into()));
    h.run_steps(3);
}

fn button(h: &H, label: &str) -> (Pos2, bool) {
    let node = h.query_all_by_role_and_label(Role::Button, label).last().unwrap_or_else(|| panic!("no {label} button"));
    (node.rect().center(), !node.accesskit_node().is_disabled())
}

fn saved_in(file: &Arc<Mutex<Option<String>>>, key: &str) -> bool {
    file.lock().unwrap().as_deref().is_some_and(|text| text.contains(key))
}

#[test]
fn a_pasted_key_is_stored_by_ok_and_by_enter() {
    let gemini = "AIza-gemini-test-key";
    let file: Arc<Mutex<Option<String>>> = Arc::default();
    let mut h = keys_page(file.clone());
    paste_key(&mut h, "Google Gemini", gemini);
    let (ok, _) = button(&h, "OK");
    click(&mut h, ok);
    assert!(!crate::prefs_ui::window_open(h.state()), "OK closes the window");
    assert_eq!(h.state().session.ai.key(Provider::Gemini), gemini, "and stores the pasted key");
    assert!(saved_in(&file, gemini), "in the keys file");

    // Enter in the field is the window's OK too.
    let meta = "LLM|meta-test-key";
    let file: Arc<Mutex<Option<String>>> = Arc::default();
    let mut h = keys_page(file.clone());
    paste_key(&mut h, "Meta", meta);
    press(&mut h, egui::Key::Enter, Modifiers::NONE);
    h.run_steps(4);
    assert!(!crate::prefs_ui::window_open(h.state()));
    assert_eq!(h.state().session.ai.key(Provider::Meta), meta);
    assert!(saved_in(&file, meta));
}

#[test]
fn a_typed_key_alone_enables_apply_which_stores_it() {
    let key = "xai-test-key";
    let file: Arc<Mutex<Option<String>>> = Arc::default();
    let mut h = keys_page(file.clone());
    assert!(!button(&h, "Apply").1, "nothing to apply yet");
    paste_key(&mut h, "xAI", key);
    let (apply, enabled) = button(&h, "Apply");
    assert!(enabled, "a typed key is a change to apply");
    click(&mut h, apply);
    assert!(crate::prefs_ui::window_open(h.state()), "Apply keeps the window open");
    assert_eq!(h.state().session.ai.key(Provider::Xai), key);
    assert!(saved_in(&file, key));
    let fields = crate::prefs_ui::generative_ai_fields(h.state()).unwrap();
    let keys = fields.lock().unwrap().get(KEYS).cloned().unwrap();
    assert_eq!((keys["xaiSaved"].as_bool(), keys.get("xai").and_then(Value::as_str).unwrap_or("")), (Some(true), ""), "the page shows it saved");
    assert!(!button(&h, "Apply").1, "and has nothing left to apply");
}
