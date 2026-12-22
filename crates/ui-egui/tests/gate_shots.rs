//! The release gate's pictures: every ribbon tab, the File screens (Info, Save a Copy, About) and
//! the notebook tree with an open page, in Arabic and English, light and dark, at 100% (Home also
//! at 150%). Tabs are opened by simulated clicks. Written to `WARAQ_SHOTS` when it is set.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use notewaraq_engine::Session;
use notewaraq_engine::sample::create_sample;
use notewaraq_store::Settings;
use notewaraq_store::testing::TempDir;
use notewaraq_ui_egui::i18n::t;
use notewaraq_ui_egui::theme::{Accent, Mode, Theme};
use notewaraq_ui_egui::{LOGO_PNG, NoteWaraqApp};
use std::path::PathBuf;

mod support;

const TABS: [&str; 6] = ["Home", "Insert", "Draw", "History", "Review", "View"];
const FILE_PAGES: [&str; 5] = ["Info", "Save a Copy", "Options", "Account", "About"];

fn save(image: &image::RgbaImage, name: &str) {
    if let Some(dir) = std::env::var_os("WARAQ_SHOTS") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("folder");
        image.save(dir.join(format!("{name}.png"))).expect("save");
    }
}

fn run(language: &str, dark: bool, scale: f32, tabs: &[&str], file_pages: &[&'static str]) {
    let kind = if dark { "dark" } else { "light" };
    let t_dir = TempDir::new("gate-shots");
    let settings = Settings::at(t_dir.path().join("settings.toml"));
    settings.set("privacy_welcome_seen", "true").expect("settings");
    settings.set("ui_language", language).expect("settings");
    settings.set("pressure_unavailable_never", "true").expect("settings");
    let mut session = Session::new(&t_dir.path().join("notebooks"), settings).expect("session");
    let sample = create_sample(&mut session, Some(LOGO_PNG)).expect("sample");
    let mut app = NoteWaraqApp::new(session);
    app.set_redact_paths(true);
    app.set_theme(Theme { mode: if dark { Mode::Dark } else { Mode::Light }, accent: Accent::Default });
    app.open_path(&sample.md_page.to_string_lossy());
    let mut h = Harness::builder()
        // 1440 by 900 physical pixels, whatever the scale.
        .with_size(egui::vec2(1440.0 / scale, 900.0 / scale))
        .with_pixels_per_point(scale)
        .with_accessibility_check(false)
        .renderer(support::gui::renderer())
        .build_ui_state(|ui, app: &mut NoteWaraqApp| app.show(ui), app);
    let settle = |h: &mut Harness<'_, NoteWaraqApp>| {
        for _ in 0..16 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    };
    settle(&mut h);
    let pct = (scale * 100.0) as u32;
    for tab in tabs {
        let label = t(tab);
        // The tab button is the topmost node with this name (the ribbon sits above the page).
        let node = h
            .get_all_by_label(label)
            .min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y))
            .unwrap_or_else(|| panic!("the {tab} tab is not on screen in {language}"));
        node.click();
        settle(&mut h);
        // The pointer leaves the tab, so no hover shows on it.
        h.event(egui::Event::PointerMoved(egui::pos2(720.0 / scale, 640.0 / scale)));
        settle(&mut h);
        let image = support::gui::render(&mut h).expect("picture");
        save(&image, &format!("gate-{language}-{kind}-{pct}-tab-{}", tab.to_lowercase()));
    }
    for page in file_pages {
        h.state_mut().open_backstage_page(page);
        settle(&mut h);
        let image = support::gui::render(&mut h).expect("picture");
        save(&image, &format!("gate-{language}-{kind}-{pct}-file-{}", page.to_lowercase().replace(' ', "-")));
        h.state_mut().close_backstage();
        settle(&mut h);
    }
    if language == "ar" {
        let misses = notewaraq_ui_egui::i18n::arabic_misses();
        assert!(misses.is_empty(), "English texts drawn in the Arabic interface:\n{}", misses.join("\n"));
    }
}

macro_rules! gate {
    ($name:ident, $lang:literal, $dark:expr) => {
        #[test]
        fn $name() {
            run($lang, $dark, 1.0, &TABS, &FILE_PAGES);
        }
    };
}

gate!(gate_ar_light, "ar", false);
gate!(gate_ar_dark, "ar", true);
gate!(gate_en_light, "en", false);
gate!(gate_en_dark, "en", true);

macro_rules! home_150 {
    ($name:ident, $lang:literal, $dark:expr) => {
        #[test]
        fn $name() {
            run($lang, $dark, 1.5, &["Home", "Draw"], &[]);
        }
    };
}

home_150!(home_150_ar_light, "ar", false);
home_150!(home_150_ar_dark, "ar", true);
home_150!(home_150_en_light, "en", false);
home_150!(home_150_en_dark, "en", true);
