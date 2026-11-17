use cucumber::{given, then, when};
use stag::Campaign;

use crate::FoundryWorld;

#[given(expr = "a campaign named \"{word}\"")]
#[when(expr = "we create a campaign named \"{word}\"")]
fn mk_campaign(world: &mut FoundryWorld, name: String) {
    world.campaign = Some(Campaign::new(name));
}

#[then(expr = "the campaign is named \"{word}\"")]
fn check_name(world: &mut FoundryWorld, name: String) {
    let campaign = world.campaign.clone().unwrap();
    assert_eq!(campaign.name(), name);
}
