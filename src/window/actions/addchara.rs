use gtk::glib::Variant;
use tracing::info;

use crate::{utils::FoundryAction, window::FoundryWindow};

pub const ADDCHARA_ACTION: &'static str = "win.addcharacter";
pub struct AddCharaAction;

impl FoundryAction<FoundryWindow> for AddCharaAction {
    fn name(&self) -> &'static str {
        ADDCHARA_ACTION
    }

    fn handle(&self, _caller: &FoundryWindow, _: &str, _: Option<&Variant>) {
        info!("Adding character");
    }
}
