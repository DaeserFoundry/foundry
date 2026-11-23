use std::fmt::Error as FmtError;

// name constants
const CHARA_CHOICE: &'static str = "character";
const CHAPTER_CHOICE: &'static str = "chapter";
const LOCATION_CHOICE: &'static str = "location";
const ITEM_CHOCIE: &'static str = "item";

/// Elaborates the choice of entry to create
pub enum EntryChoice {
    Chapter,
    Character,
    Location,
    Item,
}

// auto-conversion
impl TryFrom<String> for EntryChoice {
    type Error = FmtError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.to_lowercase().as_str() {
            CHARA_CHOICE => Ok(Self::Character),
            CHAPTER_CHOICE => Ok(Self::Chapter),
            LOCATION_CHOICE => Ok(Self::Location),
            ITEM_CHOCIE => Ok(Self::Item),
            _ => Err(FmtError::default()),
        }
    }
}
