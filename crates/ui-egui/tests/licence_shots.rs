//! The activation screen a person sees before any licence is saved (email, then the code), in
//! Arabic and English, light and dark. The real gate of the licence library, with no network and an
//! empty data folder. Written to `WARAQ_SHOTS` when it is set.

use egui_kittest::Harness;
use notewaraq_store::testing::TempDir;
use std::path::PathBuf;
use std::sync::Arc;
use waraq_licence::net::NoNetwork;
use waraq_licence::ui::{AppName, Gate, Lang};
use waraq_licence::{Config, Licence};

mod support;

fn shot(lang: Lang, dark: bool) {
    let tag = if lang == Lang::Ar { "ar" } else { "en" };
    let kind = if dark { "dark" } else { "light" };
    let t = TempDir::new("licence-shot");
    let mut cfg = Config::new("note", env!("CARGO_PKG_VERSION"));
    cfg.data_dir = t.path().to_path_buf();
    cfg.bypass = false;
    cfg.test_key = None;
    let lic = Licence::with_transport(cfg, Arc::new(NoNetwork));
    let mut gate = Gate::with_licence(Arc::new(lic), AppName::new("NoteWaraq", "ملاحظات ورق"));
    let mut h = Harness::builder()
        .with_size(egui::vec2(1440.0, 900.0))
        .with_pixels_per_point(1.0)
        .with_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light })
        .with_context_setup(move |ctx| {
            waraq_egui_kit::fonts::install(ctx, lang);
            waraq_egui_kit::theme::apply(ctx, dark);
            waraq_egui_kit::theme::set_direction(ctx, lang);
        })
        .renderer(support::gui::renderer())
        .build_ui(move |ui| {
            gate.show(ui, lang);
        });
    for _ in 0..40 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    let image = support::gui::render(&mut h).expect("picture");
    if let Some(dir) = std::env::var_os("WARAQ_SHOTS") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("folder");
        image.save(dir.join(format!("activation-{tag}-{kind}.png"))).expect("save");
    }
}

#[test]
fn activation_ar_light() {
    shot(Lang::Ar, false);
}
#[test]
fn activation_ar_dark() {
    shot(Lang::Ar, true);
}
#[test]
fn activation_en_light() {
    shot(Lang::En, false);
}
#[test]
fn activation_en_dark() {
    shot(Lang::En, true);
}
