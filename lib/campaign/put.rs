use gtk::gio::prelude::ListModelExtManual;

use crate::{Campaign, Character, FoundryError, FoundryResult};

impl Campaign {
    /// Replaces and existing [Character] in the campaign by its updated version.
    /// If no character is found, it will fail.
    pub fn put_chara(&self, chara: Character) -> FoundryResult<()> {
        if let Some(Ok(character)) = self
            .characters()
            .iter::<Character>()
            .find(|item| match item {
                Ok(cha) => chara.name().to_lowercase() == cha.name(),
                Err(_) => false,
            })
        {
            character.set_inventory(chara.inventory());
            return Ok(());
        }
        Err(FoundryError::CharacterNotFound)
    }
}
