mod get;
mod imp;

use gtk::{
    gio::prelude::ListModelExtManual,
    glib::{self, Object},
};

use crate::{Character, FoundryError, FoundryResult};

glib::wrapper! {
    pub struct Campaign(ObjectSubclass<imp::Campaign>);
}

// public construction methods
impl Campaign {
    /// Builds a new campaign with nothing in it
    pub fn new(name: impl ToString) -> Self {
        Object::builder().property("name", name.to_string()).build()
    }
}

// adders (with a pinch of logic)
impl Campaign {
    /// Adds a new character (PC or NPC) to the campaign.
    pub fn add_chara(&self, name: impl ToString) -> FoundryResult<Character> {
        let chara = Character::new(name);
        if let None = self.characters().iter::<Character>().find(|i| match i {
            Ok(cha) => cha.name().to_lowercase() == chara.name().to_lowercase(),
            Err(_) => false,
        }) {
            self.characters().append(&chara);
            return Ok(chara);
        }
        Err(FoundryError::DuplicateCharacter)
    }

    /// Adds a new chapter to the campaign. Requires a character to be involved.
    pub fn add_chapter(&self) -> Option<()> {
        // TODO figure out return type
        // TODO find how to ask for a character
        // TODO error logic
        todo!()
    }
}
