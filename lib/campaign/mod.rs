mod imp;

use gtk::glib::{self, Object};

use crate::Character;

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
    /// Adds a new character (PC or NPC) to the campaign. Homonyms are allowed.
    pub fn add_chara(&self, name: impl ToString) -> Character {
        let chara = Character::new(name);
        self.characters().append(&chara);
        // send back the created character
        chara
    }

    /// Adds a new chapter to the campaign. Requires a character to be involved.
    pub fn add_chapter(&self) -> Option<()> {
        // TODO figure out return type
        // TODO find how to ask for a character
        // TODO error logic
        todo!()
    }
}
