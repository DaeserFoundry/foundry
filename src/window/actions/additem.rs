use gtk::glib::Variant;

use crate::{utils::FoundryAction, window::FoundryWindow};

pub const ADDITEM_ACTION: &'static str = "win.addcharacter";
pub struct AddItemAction;

impl FoundryAction<FoundryWindow> for AddItemAction {
    fn name(&self) -> &'static str {
        ADDITEM_ACTION
    }

    fn handle(&self, _caller: &FoundryWindow, _: &str, _: Option<&Variant>) {}
}
