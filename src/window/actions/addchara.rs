use gtk::glib::Variant;
use tracing::{error, info};

use crate::{utils::FoundryAction, window::FoundryWindow};

pub const ADDCHARA_ACTION: &'static str = "win.addcharacter";
pub struct AddCharaAction;

impl FoundryAction<FoundryWindow> for AddCharaAction {
    fn name(&self) -> &'static str {
        ADDCHARA_ACTION
    }

    fn handle(&self, caller: &FoundryWindow, _: &str, _: Option<&Variant>) {
        match caller
            .project()
            .campaign()
            .add_chara(format!("unnamed-{}", caller.project().get_ct()))
        {
            Err(why) => error!("Couldn't create character: {:?}", why),
            Ok(chara) => {
                info!("Created character");
                // TODO listview behavior
                // TODO listview fragment
                // TODO character form
                // TODO update interface
                // TODO extra callbacks
            }
        }
    }
}
