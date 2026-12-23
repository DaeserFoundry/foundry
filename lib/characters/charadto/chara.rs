use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{
    Character,
    itemsdto::{InventoryDTODTO, ItemInventoryDTO},
    stores::dump_store,
};

#[derive(Deserialize, Serialize)]
pub struct CharaDTO {
    pub name: String,
    pub backstory: String,
    pub inventory: Vec<InventoryDTODTO>,
    pub stats: HashMap<String, i32>,
}

impl From<&Character> for CharaDTO {
    fn from(value: &Character) -> Self {
        Self {
            name: value.name(),
            backstory: value.backstory(),
            inventory: dump_store::<ItemInventoryDTO, _>(&value.inventory()),
            stats: HashMap::new(), // TODO stats logic conversion
        }
    }
}
