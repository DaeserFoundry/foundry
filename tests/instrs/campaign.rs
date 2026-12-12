use cucumber::{given, then, when};
use gtk::gio::prelude::ListModelExtManual;
use stag::{Campaign, Chapter, Character, Item, Location, category::ItemCategory};

use crate::FoundryWorld;

#[given(expr = "a campaign named \"{word}\"")]
fn mk_campaign(world: &mut FoundryWorld, name: String) {
    world.campaign = Campaign::new(name, None);
}

#[given(expr = "the campaign has {int} characters")]
fn ensure_charas(world: &mut FoundryWorld, nb: usize) {
    for i in 0..nb {
        let _ = world.campaign.add_chara(format!("chara_{}", i));
    }
}

#[given(expr = "the campaign is using the {word} system")]
fn ensure_system(world: &mut FoundryWorld, system: String) {
    world.campaign.set_system(&system.into());
}

#[given("the character is in that campaign")]
fn ensure_chara(world: &mut FoundryWorld) {
    world.character = world.campaign.add_chara(world.character.name()).unwrap();
}

#[given(expr = "the campaign has a character named \"{word}\"")]
#[when(expr = "we try to add a character named \"{word}\" to the campaign")]
fn mk_character(world: &mut FoundryWorld, name: String) {
    if let Err(why) = world.campaign.add_chara(name) {
        // saving crash error
        world.error = Some(why);
    }
}

#[given(expr = "the campaign has a {word} item named \"{word}\"")]
#[when(expr = "we add a {word} item named \"{word}\" to the campaign")]
fn mk_item(world: &mut FoundryWorld, ttype: String, name: String) {
    if let Err(why) = world.campaign.add_item(name, ItemCategory::from(ttype)) {
        world.error = Some(why);
    }
}

#[when(expr = "we create a chapter \"{word}\" with a random character")]
fn mk_chapter(world: &mut FoundryWorld, name: String) {
    if let Err(why) = world.campaign.add_chapter(
        name,
        vec![
            world
                .campaign
                .getchar_name("chara_0")
                .unwrap_or(Character::new("default")),
        ],
    ) {
        world.error = Some(why);
    }
}

#[then(expr = "the campaign is named \"{word}\"")]
fn check_name(world: &mut FoundryWorld, name: String) {
    assert_eq!(world.campaign.name(), name);
}

#[then(expr = "the campaign has {int} characters")]
fn check_nb_charas(world: &mut FoundryWorld, nb: usize) {
    assert_eq!(world.campaign.characters().iter::<Character>().len(), nb);
}

#[then(expr = "the campaign has {int} locations")]
fn check_nb_locs(world: &mut FoundryWorld, nb: usize) {
    assert_eq!(world.campaign.locations().iter::<Location>().len(), nb);
}

#[then(expr = "the campaign has {int} chapters")]
fn check_nb_chapters(world: &mut FoundryWorld, nb: usize) {
    assert_eq!(world.campaign.chapters().iter::<Chapter>().len(), nb);
}

#[then(expr = "the campaign has {int} items")]
fn check_nb_items(world: &mut FoundryWorld, nb: usize) {
    assert_eq!(world.campaign.items().iter::<Item>().len(), nb);
}

#[then("the insertion did crash")]
#[then("the insertion crashed")]
fn check_crashed(world: &mut FoundryWorld) {
    assert!(world.error.is_some());
}

#[then("the insertion didn't crash")]
fn check_no_crash(world: &mut FoundryWorld) {
    assert!(world.error.is_none());
}

#[then(expr = "the campaign has a \"{word}\" character")]
fn check_chara(world: &mut FoundryWorld, name: String) {
    assert!(world.campaign.getchar_name(name).is_ok());
}

#[then(expr = "the campaign does have a \"{word}\" item")]
fn check_item(world: &mut FoundryWorld, name: String) {
    assert!(world.campaign.getitem_name(name).is_ok());
}
