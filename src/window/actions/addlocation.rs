use gtk::glib::Variant;

use crate::{utils::FoundryAction, window::FoundryWindow};

pub const ADDLOCATION_ACTION: &'static str = "win.addlocation";
pub struct AddLocaAction;

impl FoundryAction<FoundryWindow> for AddLocaAction {
    fn name(&self) -> &'static str {
        ADDLOCATION_ACTION
    }

    fn handle(&self, _caller: &FoundryWindow, _: &str, _: Option<&Variant>) {}
}
