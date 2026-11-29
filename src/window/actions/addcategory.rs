use gtk::glib::Variant;

use crate::{utils::FoundryAction, window::FoundryWindow};

pub const ADDCATEGORY_ACTION: &'static str = "win.addcategory";
pub struct AddCategoryAction;

impl FoundryAction<FoundryWindow> for AddCategoryAction {
    fn name(&self) -> &'static str {
        ADDCATEGORY_ACTION
    }

    fn handle(&self, _caller: &FoundryWindow, _: &str, _: Option<&Variant>) {}
}
