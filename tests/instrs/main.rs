mod campaign;
mod character;
mod data;
mod item;

use cucumber::World;
use stag::{Campaign, Character, FoundryError, Item, category::ItemCategory};

#[derive(Debug, World)]
pub struct FoundryWorld {
    campaign: Campaign,
    character: Character,
    item: Item,
    // utilities
    error: Option<FoundryError>,
}

impl Default for FoundryWorld {
    fn default() -> Self {
        Self {
            campaign: Campaign::new("default", None),
            character: Character::new("default"),
            item: Item::new("default", ItemCategory::default()),
            error: None,
        }
    }
}

#[tokio::main]
async fn main() {
    FoundryWorld::cucumber()
        .init_tracing()
        .run("tests/instrs/features")
        .await;
}
