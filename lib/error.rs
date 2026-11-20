use std::{
    fmt::{Display, Formatter, Result as FmtResult},
    result::Result as StdResult,
};

/// Custom error type to unify library results
pub type FoundryResult<T, E = FoundryError> = StdResult<T, E>;

/// Custom error enum meant to bridge gaps, but more importantly, it can define
/// what went wrong for error display purposes.
#[derive(Debug)]
pub enum FoundryError {
    DuplicateCharacter,
    CharacterNotFound,
    MissingCharacters,
    DuplicateChapter,
    DuplicateItem,
    ItemNotFound,
}

// formatting utility
impl Display for FoundryError {
    fn fmt(&self, frm: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::DuplicateCharacter => frm.write_str("Duplicate character"),
            Self::CharacterNotFound => frm.write_str("Character not found"),
            Self::MissingCharacters => frm.write_str("Missing characters"),
            Self::DuplicateChapter => frm.write_str("Duplicate chapter"),
            Self::DuplicateItem => frm.write_str("Duplicate item"),
            Self::ItemNotFound => frm.write_str("Item not found"),
        }
    }
}
