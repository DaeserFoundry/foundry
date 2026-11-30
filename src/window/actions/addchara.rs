use gtk::glib::Variant;
use tracing::{error, info};

use crate::{dialogs::choice::EntryChoice, utils::FoundryAction, window::FoundryWindow};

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
                caller.add_doc(chara.name(), EntryChoice::Character);
                info!("Added document to doctree");
                // TODO update interface
                // TODO load form
                // TODO populate form
            }
        }
    }
}
