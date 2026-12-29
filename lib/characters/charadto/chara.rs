use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{
    Character,
    abilitiesdto::{AbilityDTO, dto::AbilityDTODTO},
    info::{MiscInfoExt, dto::CharaInfoDTO},
    itemsdto::{InventoryDTODTO, ItemInventoryDTO},
    stats::StatLogicExt,
    stores::dump_store,
};

#[derive(Deserialize, Serialize)]
pub struct CharaDTO {
    pub name: String,
    pub rolist: String,
    pub notes: String,
    pub backstory: String,
    pub inventory: Vec<InventoryDTODTO>,
    pub abilities: Vec<AbilityDTODTO>,
    pub stats: HashMap<String, i32>,
    pub info: CharaInfoDTO,
}

impl From<&Character> for CharaDTO {
    fn from(value: &Character) -> Self {
        // some calculus
        let mut stats_map = value.stats().stats();
        stats_map.extend(value.stats().specs());
        // build DTO value
        Self {
            name: value.name(),
            rolist: value.rolist(),
            notes: value.notes(),
            backstory: value.backstory(),
            inventory: dump_store::<ItemInventoryDTO, _>(&value.inventory()),
            abilities: dump_store::<AbilityDTO, _>(&value.abilities()),
            stats: stats_map,
            info: value.info().export(),
        }
    }
}
