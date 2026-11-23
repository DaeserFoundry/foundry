use gtk::glib::Variant;

use crate::{utils::FoundryAction, window::FoundryWindow};

pub const ADDCHAPTER_ACTION: &'static str = "win.addcharacter";
pub struct AddChapterAction;

impl FoundryAction<FoundryWindow> for AddChapterAction {
    fn name(&self) -> &'static str {
        ADDCHAPTER_ACTION
    }

    fn handle(&self, _caller: &FoundryWindow, _: &str, _: Option<&Variant>) {}
}
