use serde::{Deserialize, Serialize};

use crate::{Campaign, Character, charadto::CharaDTO, stores::dump_store, system::TTRPGSystem};

#[derive(Deserialize, Serialize)]
pub struct CampaignDTO {
    pub name: String,
    pub system: TTRPGSystem,
    pub characters: Vec<CharaDTO>,
}

impl From<&Campaign> for CampaignDTO {
    fn from(value: &Campaign) -> Self {
        Self {
            name: value.name(),
            system: value.system(),
            characters: dump_store::<Character, _>(&value.characters()),
        }
    }
}
