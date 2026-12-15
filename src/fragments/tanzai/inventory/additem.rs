use gtk::glib::Variant;
use stag::itemsdto::ItemInventoryDTO;
use tracing::info;

use crate::{fragments::tanzai::TanzaiInventoryBlock, utils::FoundryAction};

/// Handles the "plus" button click on the inventory block
pub struct CharaFormAddItemAct;

impl FoundryAction<TanzaiInventoryBlock> for CharaFormAddItemAct {
    fn name(&self) -> &'static str {
        "box.additem"
    }

    fn handle(&self, caller: &TanzaiInventoryBlock, _: &str, _: Option<&Variant>) {
        caller.tmp_inv().append(&ItemInventoryDTO::default());
        info!("Added new item to listing");
    }
}
