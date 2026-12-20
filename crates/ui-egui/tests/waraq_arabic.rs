//! Pictures of Arabic in the real window, for a person to look at. Each picture is written to
//! `WARAQ_SHOTS` when it is set; the test itself only fails when a window cannot be drawn.

use egui_kittest::Harness;
use notecraft_engine::Session;
use notecraft_engine::sample::create_sample;
use notecraft_store::Settings;
use notecraft_store::testing::TempDir;
use notecraft_ui_egui::theme::Theme;
use notecraft_ui_egui::{LOGO_PNG, NoteCraftApp};
use std::path::PathBuf;

mod support;

const BODY: &str = "# اختبار اللغة العربية في ورق

الحروف المتصلة: وثيقة، معدلة، مناقصة، مستشفى، كتاب، محمد.

لام ألف: أقلام، لا، الإلزامي، الآن، الأولى، لآلئ، إلا.

التشكيل: مُبَلِّغٌ، الرَّحْمٰنِ الرَّحِيمِ، كَتَبَ الطَّالِبُ دَرْسَهُ.

أرقام ونص مختلط: السعر 12,500 ريال بتاريخ 7/12/2026 حسب العقد (رقم 45).

اسم البرنامج NoteWaraq يعمل مع ملفات Word و PDF دون اتصال بالإنترنت.

English first, then العربية 2026, then English again.

## قائمة ومهام

- [x] إنشاء دفتر جديد
- [ ] مراجعة العرض الفني (النسخة 2)

1. البند الأول
2. البند الثاني

> الملاحظات تبقى ملفات عادية على جهازك.

**نص عريض** و *نص مائل* و `code` و ~~نص مشطوب~~.

| البند | الكمية | القيمة (ريال) |
|---|---|---|
| التصميم | 1 | 250,000 |
| الإشراف | 12 | 1,200,000 |

هذه فقرة طويلة لاختبار التفاف السطور من اليمين إلى اليسار: يجب أن يبدأ كل سطر من الحافة اليمنى وأن تبقى الكلمات بترتيبها الصحيح حتى عند وجود أرقام مثل 100 و 200 وكلمات إنجليزية مثل Design و Supervision في وسط الجملة، ثم تنتهي الفقرة بنقطة.
";

fn shot(name: &str, language: &str, size: egui::Vec2, scale: f32) {
    let t = TempDir::new(name);
    let settings = Settings::at(t.path().join("settings.toml"));
    settings.set("privacy_welcome_seen", "true").expect("settings");
    settings.set("ui_language", language).expect("settings");
    settings.set("pressure_unavailable_never", "true").expect("settings");
    let mut session = Session::new(&t.path().join("notebooks"), settings).expect("session");
    let sample = create_sample(&mut session, Some(LOGO_PNG)).expect("sample");
    let file = sample.md_page.join("index.md");
    let text = std::fs::read_to_string(&file).expect("page");
    // Keep the front matter, replace the body.
    let end = text.get(3..).and_then(|rest| rest.find("\n---\n")).expect("front matter") + 3 + 5;
    let head = text.get(..end).expect("head").replace("Format ideas", "صفحة الاختبار");
    std::fs::write(&file, format!("{head}\n{BODY}")).expect("write");
    let mut app = NoteCraftApp::new(session);
    app.set_redact_paths(true);
    app.set_theme(Theme::DEFAULT);
    app.open_path(&sample.md_page.to_string_lossy());
    let mut h = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(scale)
        .with_accessibility_check(false)
        .renderer(support::gui::renderer())
        .build_ui_state(|ui, app: &mut NoteCraftApp| app.show(ui), app);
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
fn arabic_page_in_arabic_interface() {
    shot("arabic-ui", "ar", egui::vec2(1400.0, 1300.0), 1.0);
}

#[test]
fn arabic_page_in_english_interface() {
    shot("english-ui", "en", egui::vec2(1400.0, 1300.0), 1.0);
}

#[test]
fn arabic_page_enlarged() {
    shot("arabic-zoom", "ar", egui::vec2(1000.0, 950.0), 2.0);
}
