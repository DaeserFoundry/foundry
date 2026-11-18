use std::fmt::{Display, Formatter, Result as FmtResult};

/// Custom error type to unify library results
pub type FoundryResult<T, E = FoundryError> = Result<T, E>;

#[derive(Debug)]
pub enum FoundryError {
    DuplicateCharacter,
}

// formatting utility
impl Display for FoundryError {
    fn fmt(&self, frm: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::DuplicateCharacter => frm.write_str("Duplicate character"),
        }
    }
}
