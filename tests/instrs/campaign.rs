use cucumber::{given, then, when};
use gtk::gio::prelude::ListModelExtManual;
use stag::{Campaign, Chapter, Character, Item, Location};

use crate::FoundryWorld;

#[given(expr = "a campaign named \"{word}\"")]
fn mk_campaign(world: &mut FoundryWorld, name: String) {
    world.campaign = Campaign::new(name);
}

#[given(expr = "the campaign has {int} characters")]
fn ensure_charas(world: &mut FoundryWorld, nb: usize) {
    todo!()
}

#[given(expr = "the campaign has a character named \"{word}\"")]
fn ensure_chara_name(world: &mut FoundryWorld, name: String) {
    todo!()
}

#[when(expr = "we create a chapter \"{word}\" with a random character")]
fn mk_chapter(world: &mut FoundryWorld, name: String) {
    todo!()
}

#[when(expr = "we add a character named \"{word}\" to the campaign")]
fn mk_character(world: &mut FoundryWorld, name: String) {
    todo!()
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
