use gtk::gio::prelude::ListModelExtManual;

use crate::{Campaign, Character, FoundryError, FoundryResult};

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
}
