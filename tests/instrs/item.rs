use cucumber::given;
use stag::{Item, category::ItemCategory};

use crate::FoundryWorld;

#[given(expr = "an {word} item named \"{word}\"")]
fn mk_item(world: &mut FoundryWorld, category: String, name: String) {
    let icatego = ItemCategory::from(category);
    world.item = Item::new(name, icatego);
}
