//! Opening or importing a file is silent: no modal box, only the status line (rule D6).
//! A box would be for a real loss, and none of these paths loses anything by itself.

const APP: &str = include_str!("../src/app.rs");

fn body(name: &str) -> &'static str {
    let marker = format!("    fn {name}(");
    let start = APP.find(&marker).unwrap_or_else(|| panic!("{name} not found"));
    let rest = &APP[start + marker.len()..];
    let end = rest.find("\n    fn ").or_else(|| rest.find("\n    pub fn ")).unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn opening_and_importing_show_no_modal_box() {
    for name in ["poll_import", "open_notebook_from_path"] {
        let text = body(name);
        for forbidden in [".alert(", "Dialog::Alert", "Dialog::Message", "MessageDialog"] {
            assert!(!text.contains(forbidden), "{name} must stay silent, but it uses {forbidden}");
        }
    }
}
