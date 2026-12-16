use serde::{Deserialize, Serialize};

use crate::Character;

#[derive(Deserialize, Serialize)]
pub struct CharaDTO {
    pub name: String,
}

impl From<&Character> for CharaDTO {
    fn from(value: &Character) -> Self {
        Self { name: value.name() }
    }
}
