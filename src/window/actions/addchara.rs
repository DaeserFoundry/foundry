use gtk::glib::Variant;
use tracing::info;

use crate::{utils::FoundryAction, window::FoundryWindow};

pub const ADDCHARA_ACTION: &'static str = "win.addcharacter";
pub struct AddCharaAction;

impl FoundryAction<FoundryWindow> for AddCharaAction {
    fn name(&self) -> &'static str {
        ADDCHARA_ACTION
    }

    fn handle(&self, caller: &FoundryWindow, _: &str, _: Option<&Variant>) {
        if let Ok(chara) = caller
            .project()
            .campaign()
            .add_chara(format!("unnamed-{}", caller.project().get_ct()))
        {
            info!("Created Character");
            // TODO update interface
            // TODO extra callbacks
        }
    }
}
