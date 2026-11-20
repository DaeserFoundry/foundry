use gtk::gio::prelude::ListModelExtManual;

use crate::{Campaign, Character, FoundryError, FoundryResult, Item};

impl Campaign {
    /// Convenience method to fetch a character by name.
    pub fn getchar_name(&self, name: impl ToString) -> FoundryResult<Character> {
        match self.characters().iter::<Character>().find(|i| match i {
            Ok(val) => val.name() == name.to_string(),
            _ => false,
        }) {
            Some(Ok(character)) => Ok(character),
            _ => Err(FoundryError::CharacterNotFound),
        }
    }

    /// Convenience method to fetch an item by name
    pub fn getitem_name(&self, name: impl ToString) -> FoundryResult<Item> {
        match self.items().iter::<Item>().find(|i| match i {
            Ok(val) => val.name() == name.to_string(),
            _ => false,
        }) {
            Some(Ok(item)) => Ok(item),
            _ => Err(FoundryError::ItemNotFound),
        }
    }
}
