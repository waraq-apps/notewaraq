//! When the licence ends every page counts as locked read only, so no page writer changes a page;
//! when it is back, saving works again. A test file of its own: the lock is process-wide.

use notecraft_store::{NodeKind, PageFormat};
use notecraft_store::testing::TempDir;
use notecraft_store::{Settings, ops, page};

#[test]
fn an_ended_licence_makes_every_page_read_only_and_a_new_one_frees_it() {
    for format in [PageFormat::Cmgfm, PageFormat::Html] {
        let t = TempDir::new("licence-lock");
        let s = Settings::at(t.path().join("s.toml"));
        let nb = ops::create_notebook(&t.path().join("nb"), "NB", None, &s).expect("notebook");
        let dir = ops::create_node(&nb, "Page", NodeKind::Page, Some(format), &s).expect("page");
        let first = match format {
            PageFormat::Html => "<p>One</p>",
            PageFormat::Cmgfm => "One\n",
        };
        page::save_body(&dir, first).expect("a licensed page saves");

        page::set_licence_read_only(true);
        assert!(page::read_only(&dir).expect("read"), "{format:?}: read only");
        assert!(page::load_page(&dir).expect("load").read_only, "{format:?}: the loaded page says so");
        assert!(page::save_body(&dir, "Changed").is_err(), "{format:?}: no save after the licence ended");
        assert_eq!(page::load_page(&dir).expect("load").body, first, "{format:?}: the words are as they were");

        page::set_licence_read_only(false);
        assert!(!page::read_only(&dir).expect("read"), "{format:?}: the page was never locked in its file");
        page::save_body(&dir, first).expect("saving works again");
    }
}
