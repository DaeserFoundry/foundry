use gtk::glib::Variant;

use crate::{utils::FoundryAction, window::FoundryWindow};

pub struct AddEntryAction;

impl FoundryAction<FoundryWindow> for AddEntryAction {
    fn name(&self) -> &'static str {
        "win.addentry"
    }

    fn handle(&self, caller: &FoundryWindow, _: &str, _: Option<&Variant>) {
        todo!()
    }
}
