use adw::subclass::prelude::ObjectSubclassIsExt;
use stag::Character;
use tracing::info;

use crate::{forms::CharaForm, window::FoundryWindow};

// form API for the window
impl FoundryWindow {
    /// Adds a new character form page to the writing space.
    /// It also loads the new page in the display.
    pub fn mk_chara_form(&self, chara: Character) {
        let page = self
            .imp()
            .documents
            .add_named(&CharaForm::new(&chara), Some(&chara.name()));
        info!("Created page");
        // TODO swapping page
    }
}
