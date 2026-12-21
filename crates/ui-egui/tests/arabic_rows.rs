//! No row of a menu, the ribbon or the File page may show English in the Arabic interface: every
//! text id those files use must have an Arabic text. A new row without its Arabic fails here.

use std::collections::BTreeSet;

fn ids_used(source: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for marker in ["tl_id!(\"", "format_message_id(\"", "format_count_id(\"", "format_count_message_id(\""] {
        let mut rest = source;
        while let Some(at) = rest.find(marker) {
            let after = &rest[at + marker.len()..];
            if let Some(end) = after.find('"') {
                out.insert(after[..end].to_string());
            }
            rest = after;
        }
    }
    out
}

fn arabic_ids() -> BTreeSet<String> {
    let text = include_str!("../../../i18n/ar.tsv");
    text.lines().filter_map(|l| l.strip_prefix("@id\t")).filter_map(|l| l.split('\t').next()).map(str::to_string).collect()
}

#[test]
fn menu_ribbon_and_file_rows_have_arabic_text() {
    let ar = arabic_ids();
    let files: [(&str, &str); 8] = [
        ("ribbon", include_str!("../src/ribbon.rs")),
        ("floating", include_str!("../src/floating.rs")),
        ("pagemenu", include_str!("../src/pagemenu.rs")),
        ("imagemenu", include_str!("../src/imagemenu.rs")),
        ("image_text", include_str!("../src/image_text.rs")),
        ("quickaccess", include_str!("../src/quickaccess.rs")),
        ("backstage", include_str!("../src/backstage.rs")),
        ("sectiontabs", include_str!("../src/sectiontabs.rs")),
    ];
    let mut missing = Vec::new();
    for (name, source) in files {
        for id in ids_used(source) {
            if !ar.contains(&id) {
                missing.push(format!("{name}: {id}"));
            }
        }
    }
    println!("English rows in the Arabic interface: {}", missing.len());
    assert!(missing.is_empty(), "{} rows have no Arabic text:\n{}", missing.len(), missing.join("\n"));
}

#[test]
fn every_english_text_has_an_arabic_text() {
    let ar = arabic_ids();
    let en = include_str!("../../../i18n/en.tsv");
    let missing: Vec<&str> = en
        .lines()
        .filter_map(|l| l.strip_prefix("@id\t"))
        .filter_map(|l| l.split('\t').next())
        .filter(|id| !ar.contains(*id))
        .collect();
    println!("English texts without Arabic: {}", missing.len());
    assert!(missing.is_empty(), "{} texts have no Arabic:\n{}", missing.len(), missing.join("\n"));
}
