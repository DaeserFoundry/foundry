use cucumber::{given, then};
use stag::Campaign;

use crate::FoundryWorld;

#[given(expr = "a campaign named \"{word}\"")]
fn mk_campaign(world: &mut FoundryWorld, name: String) {
    world.campaign = Campaign::new(name);
}

#[then(expr = "the campaign is named \"{word}\"")]
fn check_name(world: &mut FoundryWorld, name: String) {
    assert_eq!(world.campaign.name(), name);
}

#[then(expr = "the campaign has {int} characters")]
fn check_nb_charas(world: &mut FoundryWorld, nb: usize) {
    assert_eq!(world.campaign.characters().len(), nb);
}
