//! Pictures of the menu look for the design gate: the page row's right-click menu and the Paste
//! drop-down, each opened by a simulated click in the real window, in Arabic and English, light and
//! dark. Written to `WARAQ_SHOTS` when it is set; the test fails when a menu does not open.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use notewaraq_engine::Session;
use notewaraq_engine::sample::create_sample;
use notewaraq_store::Settings;
use notewaraq_store::testing::TempDir;
use notewaraq_ui_egui::i18n::{format_message_id, t_id};
use notewaraq_ui_egui::theme::{Accent, Mode, Theme};
use notewaraq_ui_egui::{LOGO_PNG, NoteWaraqApp};
use std::path::PathBuf;

mod support;

#[derive(Clone, Copy)]
enum Menu {
    Context,
    Dropdown,
    Submenu,
    Hover,
}

fn shot(name: &str, language: &str, dark: bool, menu: Menu) {
    let t = TempDir::new(name);
    let settings = Settings::at(t.path().join("settings.toml"));
    settings.set("privacy_welcome_seen", "true").expect("settings");
    settings.set("ui_language", language).expect("settings");
    settings.set("pressure_unavailable_never", "true").expect("settings");
    let mut session = Session::new(&t.path().join("notebooks"), settings).expect("session");
    let sample = create_sample(&mut session, Some(LOGO_PNG)).expect("sample");
    let title = notewaraq_store::tree::read_node(&sample.md_page).expect("page").title;
    let mut app = NoteWaraqApp::new(session);
    app.set_redact_paths(true);
    app.set_theme(Theme { mode: if dark { Mode::Dark } else { Mode::Light }, accent: Accent::Default });
    app.open_path(&sample.md_page.to_string_lossy());
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440.0, 900.0))
        .with_pixels_per_point(1.0)
        .with_accessibility_check(false)
        .renderer(support::gui::renderer())
        .build_ui_state(|ui, app: &mut NoteWaraqApp| app.show(ui), app);
    let settle = |h: &mut Harness<'_, NoteWaraqApp>| {
        for _ in 0..20 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    };
    settle(&mut h);
    match menu {
        Menu::Context => {
            let row = h.get_all_by_label(&title).map(|n| n.rect()).max_by(|a, b| a.min.y.total_cmp(&b.min.y)).expect("page row");
            h.get_all_by_label(&title).find(|n| n.rect() == row).expect("row").click_secondary();
        }
        Menu::Hover => {
            let row = h.get_all_by_label(&title).map(|n| n.rect()).max_by(|a, b| a.min.y.total_cmp(&b.min.y)).expect("page row");
            h.get_all_by_label(&title).find(|n| n.rect() == row).expect("row").click_secondary();
            settle(&mut h);
            // The ribbon has a Copy button too: the menu row is the wide one.
            h.get_all_by_label(t_id("ui.copy")).max_by(|a, b| a.rect().width().total_cmp(&b.rect().width())).expect("Copy row").hover();
        }
        Menu::Submenu => {
            // The section's own row (in the tree on the left) opens a menu with a Colour row that opens a further menu.
            // The tree is on the left, and on the right in Arabic.
            let mut rows: Vec<_> = h.get_all_by_label("Ideas").map(|n| n.rect()).collect();
            rows.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
            let row = if language.starts_with("ar") { rows[rows.len() - 1] } else { rows[0] };
            h.get_all_by_label("Ideas").find(|n| n.rect() == row).expect("row").click_secondary();
            settle(&mut h);
            h.get_by_label(t_id("ui.colour")).hover();
            settle(&mut h);
            h.get_by_label(t_id("ui.colour")).click();
        }
        Menu::Dropdown => {
            let label = format_message_id("ui.name_options", &[("name", t_id("ui.paste"))]);
            h.get_by_label(&label).click();
        }
    }
    settle(&mut h);
    let image = support::gui::render(&mut h).expect("picture");
    if language == "ar" {
        let misses = notewaraq_ui_egui::i18n::arabic_misses();
        assert!(misses.is_empty(), "English texts drawn in the Arabic interface:\n{}", misses.join("\n"));
    }
    if let Some(dir) = std::env::var_os("WARAQ_SHOTS") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("folder");
        image.save(dir.join(format!("{name}.png"))).expect("save");
    }
}

macro_rules! menu_shot {
    ($fn:ident, $kind:literal, $menu:expr, $lang:literal, $mode:literal, $dark:expr) => {
        #[test]
        fn $fn() {
            shot(concat!("menu-", $kind, "-", $lang, "-", $mode), $lang, $dark, $menu);
        }
    };
}

menu_shot!(context_ar_light, "context", Menu::Context, "ar", "light", false);
menu_shot!(context_ar_dark, "context", Menu::Context, "ar", "dark", true);
menu_shot!(context_en_light, "context", Menu::Context, "en", "light", false);
menu_shot!(context_en_dark, "context", Menu::Context, "en", "dark", true);
menu_shot!(submenu_ar_light, "submenu", Menu::Submenu, "ar", "light", false);
menu_shot!(submenu_ar_dark, "submenu", Menu::Submenu, "ar", "dark", true);
menu_shot!(submenu_en_light, "submenu", Menu::Submenu, "en", "light", false);
menu_shot!(hover_ar_light, "hover", Menu::Hover, "ar", "light", false);
menu_shot!(hover_ar_dark, "hover", Menu::Hover, "ar", "dark", true);
menu_shot!(hover_en_light, "hover", Menu::Hover, "en", "light", false);
menu_shot!(dropdown_ar_light, "dropdown", Menu::Dropdown, "ar", "light", false);
menu_shot!(dropdown_ar_dark, "dropdown", Menu::Dropdown, "ar", "dark", true);
menu_shot!(dropdown_en_light, "dropdown", Menu::Dropdown, "en", "light", false);
menu_shot!(dropdown_en_dark, "dropdown", Menu::Dropdown, "en", "dark", true);
