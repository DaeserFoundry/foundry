use adw::subclass::prelude::ObjectSubclassIsExt;
use gtk::glib::object::ObjectExt;
use stag::{Chapter, Character};
use tracing::info;

use crate::{
    forms::{ChapterForm, CharaForm},
    window::FoundryWindow,
};

// form API for the window
impl FoundryWindow {
    /// Adds a new character form page to the writing space.
    /// It also loads the new page in the display.
    pub fn mk_chara_form(&self, chara: Character) {
        let form = CharaForm::new(&chara);
        // get system values
        self.project()
            .campaign()
            .bind_property("system", &form, "system")
            .bidirectional()
            .build();
        // establish page
        let page = self
            .imp()
            .documents
            .add_titled(&form, Some(&chara.name()), &chara.name());
        info!("Created page");
        // update page bindings
        chara
            .bind_property("name", &page, "title")
            .sync_create()
            .build();
        info!(
            "Updated bindings for page {}",
            page.title().unwrap_or_default()
        );
        // swapping page
        self.imp().documents.set_visible_child(&page.child());
        info!("Loaded page {}", page.title().unwrap_or_default());
    }

    /// Adds a [ChapterForm] to the current page stack and load bound values.
    /// It also displays it on screen.
    pub fn mk_chapter_form(&self, chapter: Chapter) {
        let form = ChapterForm::new(&chapter);
        // establish page
        let page = self
            .imp()
            .documents
            .add_titled(&form, Some(&chapter.title()), &chapter.title());
        info!("Created page");
        // load bindings
        chapter
            .bind_property("title", &page, "title")
            .sync_create()
            .build();
        info!(
            "Updated bindings for page {}",
            page.title().unwrap_or_default()
        );
        // load page
        self.imp().documents.set_visible_child(&page.child());
        info!("Loaded page {}", page.title().unwrap_or_default());
    }
}
