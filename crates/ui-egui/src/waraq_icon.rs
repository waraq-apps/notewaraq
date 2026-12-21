//! The shared Waraq icon set on the ribbon and its menus.
//!
//! Every ribbon button and every menu row draws one drawing from `waraq-icons`, the same one the
//! other Waraq apps use. The native painter drawings stay as the fallback (a window without picture
//! loaders, as in a unit test) and for the coloured notebook, section and page icons of the tree,
//! which take the colour of what they stand for.

use crate::icons::Icon;
use crate::ribbon_icons::Mark;
use egui::{Color32, Painter, Rect, Ui, pos2};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use waraq_icons::Theme;

/// The shared id of an icon. Every variant has one, which `every_icon_has_a_shared_drawing` checks.
pub fn icon_id(icon: Icon) -> &'static str {
    match icon {
        Icon::Notebook => "book",
        Icon::SectionGroup | Icon::SectionGroupOpen | Icon::Folder => "folder",
        Icon::Section => "section",
        Icon::Page => "file",
        Icon::PageStack => "multiple_pages",
        Icon::MoveUp => "outline_up",
        Icon::MoveDown => "outline_down",
        Icon::Code => "markdown_source",
        Icon::Search => "find",
        Icon::FullPage => "full_screen",
        Icon::ExitFullPage => "fit_to_window",
        Icon::Sun => "light_mode",
        Icon::Moon => "dark_mode",
        Icon::ListBullet => "bullets",
        Icon::ListNumber => "numbering",
        Icon::Todo => "check",
        Icon::Table => "table",
        Icon::Picture => "picture",
        Icon::Attach => "object",
        Icon::Link => "link",
        Icon::Equation => "equation",
        Icon::Diagram => "smart_art",
        Icon::Quote => "citation",
        Icon::Bars => "more",
        Icon::AlignLeft => "align_start",
        Icon::AlignCenter => "align_center",
        Icon::AlignRight => "align_end",
        Icon::JustifyLow | Icon::JustifyMedium | Icon::JustifyHigh => "justify",
        Icon::Lock => "lock",
        Icon::Unlock => "unlock",
        Icon::DirLtr | Icon::ParaLtr | Icon::CaretLtr => "text_ltr",
        Icon::DirRtl | Icon::ParaRtl | Icon::CaretRtl => "text_rtl",
        Icon::DirAuto | Icon::ParaAuto => "text_direction",
        Icon::Eraser => "eraser",
        Icon::Undo => "undo",
        Icon::Redo => "redo",
        Icon::Pointer => "select",
        Icon::Lasso => "lasso",
        Icon::Hand => "drag_handle",
        Icon::Ruler => "ruler",
        Icon::InsertSpace => "space_after",
        Icon::Shapes => "shape",
        Icon::InkToText => "ink_to_text",
        Icon::Replay => "replay",
        Icon::Help => "help",
        Icon::Pen => "pen",
        Icon::Plus => "add",
        Icon::Minus => "minus",
        Icon::ZoomOut => "zoom_out",
        Icon::ZoomIn => "zoom_in",
        Icon::PageWidth => "page_width",
        Icon::Calendar => "calendar",
        Icon::Clock => "clock",
        Icon::Video => "video",
        Icon::Mic => "record",
        Icon::Spreadsheet => "sheet",
        Icon::Clip => "screenshot",
        Icon::Sticker => "star",
        Icon::Symbol => "symbol",
        Icon::TableRow => "row_height",
        Icon::TableColumn => "columns",
        Icon::Print => "print",
        Icon::PrintPreview => "preview",
        Icon::Spelling => "spelling",
        Icon::Thesaurus => "thesaurus",
        Icon::Language => "language",
    }
}

/// The shared id of a ribbon mark.
pub fn mark_id(mark: Mark) -> &'static str {
    match mark {
        Mark::ToDo => "check",
        Mark::Important => "warning",
        Mark::Question => "help",
        Mark::Remember => "bookmark",
        Mark::Definition => "book",
        Mark::Highlighter => "highlighter_pen",
        Mark::Contact => "user",
        Mark::Address => "address_block",
        Mark::Phone => "volume",
        Mark::Website => "web_layout",
        Mark::Idea => "sparkle",
        Mark::Critical => "circle_invalid",
        Mark::Bold => "bold",
        Mark::Italic => "italic",
        Mark::Underline => "underline",
        Mark::Strike => "strike",
        Mark::FontColor => "font_color",
        Mark::IndentMore => "indent",
        Mark::IndentLess => "outdent",
        Mark::ClearFormat => "clear_format",
        Mark::Cut => "cut",
        Mark::Copy => "copy",
        Mark::Paste => "paste",
        Mark::Painter => "painter",
        Mark::Delete => "delete",
        Mark::Back => "back",
        Mark::Forward => "next",
    }
}

/// How many icons and marks have no drawing in the shared set. The target is 0.
#[cfg(test)]
pub fn missing_count() -> usize {
    let icons = crate::icons::tests::ALL.iter().filter(|i| waraq_icons::info(icon_id(**i)).is_none()).count();
    let marks = Mark::ALL.iter().filter(|m| waraq_icons::info(mark_id(**m)).is_none()).count();
    icons + marks
}

/// Icons that keep their own drawing: the tree's notebook, section and page icons take the colour
/// of what they stand for.
pub fn keeps_own_drawing(icon: Icon) -> bool {
    matches!(icon, Icon::Notebook | Icon::SectionGroup | Icon::SectionGroupOpen | Icon::Section | Icon::Page | Icon::PageStack | Icon::Folder)
}

type Key = (&'static str, u16, bool, bool);

fn cache() -> &'static Mutex<HashMap<Key, (String, Arc<[u8]>)>> {
    static CACHE: OnceLock<Mutex<HashMap<Key, (String, Arc<[u8]>)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn source(id: &'static str, size: u16, dark: bool, rtl: bool) -> Option<(String, Arc<[u8]>)> {
    let key = (id, size, dark, rtl);
    let mut map = cache().lock().ok()?;
    if let Some(hit) = map.get(&key) {
        return Some(hit.clone());
    }
    let theme = if dark { Theme::Dark } else { Theme::Light };
    let text = waraq_icons::svg(id, size, theme, rtl)?;
    let uri = format!("bytes://waraq-icons/{id}-{size}-{}-{}.svg", if dark { "d" } else { "l" }, if rtl { "r" } else { "n" });
    let entry = (uri, Arc::from(text.into_bytes().into_boxed_slice()));
    map.insert(key, entry.clone());
    Some(entry)
}

/// Draws the shared drawing `id` into `rect`. False when it could not be drawn (no picture loaders,
/// an empty rect or an unknown id), so the caller draws its own.
/// The first of these ids the shared set has: a row asks for the drawing it wants and a fallback,
/// and takes the wanted one as soon as a newer set carries it.
pub fn first_known(ids: &[&'static str]) -> &'static str {
    ids.iter().copied().find(|id| waraq_icons::info(id).is_some()).unwrap_or("add")
}

pub fn paint_id(painter: &Painter, rect: Rect, id: &'static str, enabled: bool) -> bool {
    if rect.width() < 1.0 || rect.height() < 1.0 || rect.width() > 512.0 {
        return false;
    }
    let ctx = painter.ctx();
    let ppp = ctx.pixels_per_point();
    let size = ((rect.width().min(rect.height()) * ppp).round() as u16).clamp(8, 64);
    let dark = ctx.global_style().visuals.dark_mode;
    let rtl = crate::i18n::current_code().starts_with("ar");
    let Some((uri, bytes)) = source(id, size, dark, rtl) else { return false };
    let image = egui::Image::from_bytes(uri, bytes).fit_to_exact_size(rect.size());
    match image.load_for_size(ctx, rect.size()) {
        Ok(egui::load::TexturePoll::Ready { texture }) => {
            let tint = if enabled { Color32::WHITE } else { Color32::from_white_alpha(90) };
            painter.image(texture.id, rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
            true
        }
        Ok(egui::load::TexturePoll::Pending { .. }) => {
            ctx.request_repaint();
            true
        }
        Err(_) => false,
    }
}

/// Draws an icon from the shared set; false when the caller must draw its own.
pub fn paint_icon(ui: &Ui, rect: Rect, icon: Icon) -> bool {
    !keeps_own_drawing(icon) && paint_id(ui.painter(), rect, icon_id(icon), ui.is_enabled())
}

/// Draws a mark from the shared set; false when the caller must draw its own.
pub fn paint_mark(painter: &Painter, rect: Rect, mark: Mark, enabled: bool) -> bool {
    paint_id(painter, rect, mark_id(mark), enabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_rows_pick_distinct_icons() {
        let ids = [first_known(&["page_add", "add_note"]), first_known(&["subpage_add", "add"]), first_known(&["rename", "edit"])];
        assert!(ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2], "{ids:?}");
    }

    #[test]
    fn the_menu_rows_use_ids_the_set_has() {
        for id in ["palette", "folder", "format_background", "copy", "ungroup", "eye_off", "ink_to_text", "spelling", "add", "pin", "painter", "clear_format", "settings", "para_spacing", "rotate_right", "rotate_left", "flip_h", "flip_v"] {
            assert!(waraq_icons::info(id).is_some(), "{id}");
        }
    }

    #[test]
    fn every_icon_has_a_shared_drawing() {
        assert_eq!(missing_count(), 0, "icons and marks without a drawing in waraq-icons");
        for icon in crate::icons::tests::ALL {
            let id = icon_id(icon);
            for dark in [false, true] {
                assert!(waraq_icons::svg(id, 24, if dark { Theme::Dark } else { Theme::Light }, false).is_some(), "{id}");
            }
        }
    }
}
