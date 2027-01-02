use gtk::gio::prelude::ListModelExtManual;

use crate::{
    Campaign, Chapter, Character, FoundryError, FoundryResult, Item, category::ItemCategory,
};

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

    /// Adds a new chapter to the campaign.
    pub fn add_chapter(&self, name: impl ToString) -> FoundryResult<Chapter> {
        let chapter = Chapter::new(name);
        if let None = self.chapters().iter::<Chapter>().find(|i| match i {
            Ok(cha) => cha.title().to_lowercase() == chapter.title().to_lowercase(),
            Err(_) => false,
        }) {
            self.chapters().append(&chapter);
            return Ok(chapter);
        }
        Err(FoundryError::DuplicateChapter)
    }

    /// Adds a new item to the campaign. Items can't have duplicated names.
    pub fn add_item(
        &self,
        name: impl ToString,
        item_category: ItemCategory,
    ) -> FoundryResult<Item> {
        let item = Item::new(name, item_category);
        if let None = self.items().iter::<Item>().find(|i| match i {
            Ok(stitem) => item.name() == stitem.name(),
            _ => false,
        }) {
            self.items().append(&item);
            return Ok(item);
        }
        Err(FoundryError::DuplicateItem)
    }
}
