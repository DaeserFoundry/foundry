use cucumber::{given, then, when};
use gtk::gio::prelude::ListModelExtManual;
use stag::{Character, itemsdto::ItemInventoryDTO, stats::StatLogicExt, system::TTRPGSystem};

use crate::{FoundryWorld, data::TTRPGSSheets};

#[given(expr = "a character named \"{word}\"")]
fn mk_character(world: &mut FoundryWorld, name: String) {
    world.character = Character::new(name);
}

#[when(expr = "{int} of this item are given to the character")]
fn give_item(world: &mut FoundryWorld, nb: usize) {
    world.character.add_item(world.item.clone(), nb);
}

#[then(expr = "the character is named \"{word}\"")]
fn check_name(world: &mut FoundryWorld, name: String) {
    assert_eq!(world.character.name(), name);
}

#[then(expr = "it has {int} items in inventory")]
fn check_inventory(world: &mut FoundryWorld, nb_items: usize) {
    assert_eq!(
        world.character.inventory().iter::<ItemInventoryDTO>().len(),
        nb_items
    );
}

#[then(expr = "the character has {int} of \"{word}\"")]
fn check_has_item(world: &mut FoundryWorld, nb: usize, name: String) {
    let item = world.character.clone().get_item(name).unwrap();
    assert_eq!(item.quantity() as usize, nb);
}

#[then(expr = "it lists all the stats for the {word} system")]
fn check_stats(world: &mut FoundryWorld, system: String) {
    assert_ne!(world.character.stats().stats().len(), 0);
    for line in TTRPGSSheets::from(TTRPGSystem::from(system.clone())).stats() {
        if line.len() == 0 {
            break; // no use continuing
        }
        // actual statline parsing
        assert!(
            world
                .character
                .stats()
                .stats()
                .iter()
                .find(|(stat, _)| **stat == line.to_string())
                .is_some(),
            "Stat {} should be here",
            line
        );
    }
}

#[then(expr = "it lists all the specialisations for the {word} system")]
fn check_specs(world: &mut FoundryWorld, system: String) {
    assert_ne!(world.character.stats().specs().len(), 0);
    for line in TTRPGSSheets::from(TTRPGSystem::from(system.clone())).specs() {
        if line.len() == 0 {
            break; // no use continuing
        }
        // actual spec parsing
        assert!(
            world
                .character
                .stats()
                .specs()
                .iter()
                .find(|(spec, _)| **spec == line.to_string())
                .is_some(),
            "Spec {} should be here",
            line
        );
    }
}
