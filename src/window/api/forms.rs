use adw::subclass::prelude::ObjectSubclassIsExt;
use stag::Character;

use crate::{forms::CharaForm, window::FoundryWindow};

// form API for the window
impl FoundryWindow {
    /// Adds a new character form page to the writing space.
    pub fn mk_chara_form(&self, chara: Character) {
        let page = self
            .imp()
            .documents
            .add_named(&CharaForm::new(), Some(&chara.name()));
        // TODO see if a bind is needed
        // swapping page
        self.imp().documents.set_visible_child_name(&chara.name());
    }
}
