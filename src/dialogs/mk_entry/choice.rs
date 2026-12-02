use std::fmt::Error as FmtError;

use gtk::glib::{self, Enum};

// name constants
const CHARA_CHOICE: &'static str = "character";
const CHAPTER_CHOICE: &'static str = "chapter";
const LOCATION_CHOICE: &'static str = "location";
const ITEM_CHOICE: &'static str = "item";
const CATEGORY_CHOICE: &'static str = "category";

/// Elaborates the choice of entry to create
#[derive(Clone, Copy, Default, Enum, Eq, PartialEq)]
#[enum_type(name = "EntryChoice")]
pub enum EntryChoice {
    Chapter,
    Character,
    Location,
    Item,
    #[default]
    Category,
}

// auto-conversion
impl TryFrom<String> for EntryChoice {
    type Error = FmtError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.to_lowercase().as_str() {
            CHARA_CHOICE => Ok(Self::Character),
            CHAPTER_CHOICE => Ok(Self::Chapter),
            LOCATION_CHOICE => Ok(Self::Location),
            ITEM_CHOICE => Ok(Self::Item),
            CATEGORY_CHOICE => Ok(Self::Category),
            _ => Err(FmtError::default()),
        }
    }
}
