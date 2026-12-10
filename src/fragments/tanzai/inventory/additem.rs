use gtk::glib::Variant;

use crate::{fragments::tanzai::TanzaiInventoryBlock, utils::FoundryAction};

pub struct CharaFormAddItemAct;

impl FoundryAction<TanzaiInventoryBlock> for CharaFormAddItemAct {
    fn name(&self) -> &'static str {
        "box.additem"
    }

    fn handle(&self, caller: &TanzaiInventoryBlock, _: &str, _: Option<&Variant>) {
        // TODO find what store to use
        // TODO find out how to make an empty field
        // TODO find out how to write resolution
        todo!()
    }
}
