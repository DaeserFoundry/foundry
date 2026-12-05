use adw::subclass::prelude::ObjectSubclassIsExt;
use gtk::glib::object::ObjectExt;
use stag::Character;
use tracing::info;

use crate::{forms::CharaForm, window::FoundryWindow};

// form API for the window
impl FoundryWindow {
    /// Adds a new character form page to the writing space.
    /// It also loads the new page in the display.
    pub fn mk_chara_form(&self, chara: Character) {
        let form = CharaForm::new(&chara);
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
        // swapping page
        self.imp().documents.set_visible_child(&page.child());
    }
}
