use gtk::gio::prelude::ListModelExtManual;

use crate::{Chapter, charadto::CharaToChapterDTO};

impl Chapter {
    pub fn add_character(&self, chara: CharaToChapterDTO) {
        if let None = self
            .characters()
            .iter::<CharaToChapterDTO>()
            .find(|i| match i {
                Ok(val) => val.name() == chara.name(),
                _ => false,
            })
        {
            self.characters().append(&chara);
        }
    }
}
