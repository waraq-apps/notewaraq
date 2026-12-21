//! Pictures of the menu look for the design gate: a right-click menu and a drop-down, in Arabic and
//! English, light and dark. They are drawn over the real window with the app's own row functions, so
//! the rows are exactly what a menu shows. Written to `WARAQ_SHOTS` when it is set.

use egui_kittest::Harness;
use notecraft_engine::Session;
use notecraft_engine::sample::create_sample;
use notecraft_store::Settings;
use notecraft_store::testing::TempDir;
use notecraft_ui_egui::floating::{self, Glyph};
use notecraft_ui_egui::i18n::t_id;
use notecraft_ui_egui::theme::{Accent, Mode, Theme};
use notecraft_ui_egui::{LOGO_PNG, NoteCraftApp};
use std::path::PathBuf;

mod support;

fn menus(ui: &mut egui::Ui, theme: Theme) {
    let t = theme.tokens();
    let ctx = ui.ctx().clone();
    // A right-click menu over the page.
    egui::Area::new(egui::Id::new("shot-context")).order(egui::Order::Foreground).fixed_pos(egui::pos2(420.0, 300.0)).show(&ctx, |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.set_width(floating::MENU_W);
            floating::menu_heading(ui, "NoteWaraq", &t);
            floating::menu_row_shortcut(ui, Some(Glyph::Shared("cut")), "Cut", "Ctrl+X", &t);
            floating::menu_row_shortcut(ui, Some(Glyph::Shared("copy")), "Copy", "Ctrl+C", &t);
            floating::menu_row_shortcut(ui, Some(Glyph::Shared("paste")), "Paste", "Ctrl+V", &t);
            floating::menu_separator(ui, &t);
            floating::menu_row(ui, Some(Glyph::Shared("painter")), t_id("ui.merge_formatting"), &t);
            floating::menu_row(ui, Some(Glyph::Shared("spelling")), t_id("ui.spelling_ignore"), &t);
            floating::menu_row(ui, Some(Glyph::Shared("add")), t_id("ui.spelling_add"), &t);
            floating::menu_separator(ui, &t);
            floating::menu_row_danger(ui, Some(Glyph::Shared("delete")), "Delete", &t);
        });
    });
    // A drop-down under a ribbon button.
    egui::Area::new(egui::Id::new("shot-dropdown")).order(egui::Order::Foreground).fixed_pos(egui::pos2(60.0, 130.0)).show(&ctx, |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.set_width(floating::MENU_W);
            floating::menu_row_shortcut(ui, Some(Glyph::Shared("paste")), t_id("ui.keep_source_formatting"), "Ctrl+V", &t);
            floating::menu_row(ui, Some(Glyph::Shared("painter")), t_id("ui.merge_formatting"), &t);
            floating::menu_row_shortcut(ui, Some(Glyph::Shared("clear_format")), t_id("ui.keep_text_only"), "Ctrl+Shift+V", &t);
            floating::menu_separator(ui, &t);
            floating::menu_row(ui, Some(Glyph::Shared("rotate_right")), t_id("ui.rotate_right_90"), &t);
            floating::menu_row(ui, Some(Glyph::Shared("flip_h")), t_id("ui.flip_horizontal"), &t);
        });
    });
}

fn shot(name: &str, language: &str, dark: bool) {
    let t = TempDir::new(name);
    let settings = Settings::at(t.path().join("settings.toml"));
    settings.set("privacy_welcome_seen", "true").expect("settings");
    settings.set("ui_language", language).expect("settings");
    settings.set("pressure_unavailable_never", "true").expect("settings");
    let mut session = Session::new(&t.path().join("notebooks"), settings).expect("session");
    let sample = create_sample(&mut session, Some(LOGO_PNG)).expect("sample");
    let theme = Theme { mode: if dark { Mode::Dark } else { Mode::Light }, accent: Accent::Default };
    let mut app = NoteCraftApp::new(session);
    app.set_redact_paths(true);
    app.set_theme(theme);
    app.open_path(&sample.md_page.to_string_lossy());
    let mut h = Harness::builder()
        .with_size(egui::vec2(900.0, 560.0))
        .with_pixels_per_point(1.0)
        .with_accessibility_check(false)
        .renderer(support::gui::renderer())
        .build_ui_state(
            move |ui, app: &mut NoteCraftApp| {
                app.show(ui);
                menus(ui, theme);
            },
            app,
        );
    for _ in 0..40 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    let image = support::gui::render(&mut h).expect("picture");
    if let Some(dir) = std::env::var_os("WARAQ_SHOTS") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("folder");
        image.save(dir.join(format!("{name}.png"))).expect("save");
    }
}

#[test]
fn menu_look_arabic_light() {
    shot("menu-ar-light", "ar", false);
}

#[test]
fn menu_look_arabic_dark() {
    shot("menu-ar-dark", "ar", true);
}

#[test]
fn menu_look_english_light() {
    shot("menu-en-light", "en", false);
}

#[test]
fn menu_look_english_dark() {
    shot("menu-en-dark", "en", true);
}
