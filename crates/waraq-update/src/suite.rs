//! The Waraq App Suite as releases know it: each app's id, name and repository.
//!
//! An app that updates itself takes its own entry (`suite::PHOTOWARAQ`); the launcher takes all
//! of them. Installers use the list to tell a Waraq App's package from anyone else's.

use crate::app::App;

pub const PHOTOWARAQ: App = App::new("photowaraq", "PhotoWaraq", "Image editing", "storytold/photowaraq");
pub const VECTORWARAQ: App = App::new("vectorwaraq", "VectorWaraq", "Vector illustration", "storytold/vectorwaraq");
pub const FILMWARAQ: App = App::new("filmwaraq", "FilmWaraq", "Video editing, color and sound", "storytold/filmwaraq");
pub const LIGHTWARAQ: App = App::new("lightwaraq", "LightWaraq", "Photo library and raw development", "storytold/lightwaraq");
pub const PDFWARAQ: App = App {
    former_ids: &["printwaraq"],
    former_names: &["PrintWaraq"],
    ..App::new("pdfwaraq", "PdfWaraq", "Reading, organizing and protecting PDFs", "storytold/pdfwaraq")
};
pub const EFFECTWARAQ: App = App::new("effectwaraq", "EffectWaraq", "Motion graphics and visual effects", "storytold/effectwaraq");
pub const DESIGNWARAQ: App = App::new("designwaraq", "DesignWaraq", "Page layout and publishing", "storytold/designwaraq");
pub const FIGWARAQ: App = App::new("figwaraq", "FigWaraq", "Interface design and prototyping", "storytold/figwaraq");
pub const WORDWARAQ: App = App::new("wordwaraq", "WordWaraq", "Writing and document design", "storytold/wordwaraq");
pub const SOUNDWARAQ: App = App::new("soundwaraq", "SoundWaraq", "Recording, editing and mixing audio", "storytold/soundwaraq");
pub const DECKWARAQ: App = App::new("deckwaraq", "DeckWaraq", "Presentations and slide shows", "storytold/deckwaraq");
pub const CADWARAQ: App = App::new("cadwaraq", "CADWaraq", "Computer-aided design and drafting", "storytold/cadwaraq");
pub const SHEETSWARAQ: App = App::new("sheetswaraq", "SheetsWaraq", "Spreadsheets and data", "storytold/sheetswaraq");

/// ArtWaraq Launcher, described like a Waraq App so it updates itself with the same machinery
/// (asset names `artwaraq-launcher-<ver>-…`, bundle id `ai.storyteller.artwaraq-launcher`,
/// `ArtWaraq Launcher.app`). Not part of [`SUITE`].
pub const LAUNCHER: App = App::new("artwaraq-launcher", "ArtWaraq Launcher", "Installs and updates the Waraq App Suite", "storytold/waraq-launcher");

/// The Waraq App Suite, in getartwaraq.com's display order.
pub const SUITE: [App; 13] = [
    PHOTOWARAQ,
    VECTORWARAQ,
    FILMWARAQ,
    LIGHTWARAQ,
    PDFWARAQ,
    EFFECTWARAQ,
    DESIGNWARAQ,
    FIGWARAQ,
    WORDWARAQ,
    SOUNDWARAQ,
    DECKWARAQ,
    CADWARAQ,
    SHEETSWARAQ,
];

/// The suite's app with this id.
pub fn by_id(id: &str) -> Option<&'static App> {
    SUITE.iter().find(|a| a.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thirteen_apps_with_unique_ids_in_their_own_repos() {
        let mut ids: Vec<_> = SUITE.iter().map(|a| a.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), SUITE.len());
        for a in &SUITE {
            assert_eq!(a.repo, format!("storytold/{}", a.id));
            assert_eq!(a.name.to_lowercase(), a.id);
        }
        assert!(by_id(LAUNCHER.id).is_none());
        assert_eq!(by_id("pdfwaraq").map(|a| a.former_ids), Some(&["printwaraq"][..]));
    }
}
