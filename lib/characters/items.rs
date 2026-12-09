use gtk::gio::prelude::ListModelExtManual;

use crate::{Character, FoundryError, FoundryResult, Item, itemsdto::ItemInventoryDTO};

impl Character {
    /// Adds a new item in the current character's inventory.
    /// In case of duplicated item, fuse both item and inventory.
    pub fn add_item(&self, item: Item, nb: usize) {
        if let Some(Ok(val)) = self
            .inventory()
            .iter::<ItemInventoryDTO>()
            .find(|i| match i {
                Ok(val) => val.name() == item.name(),
                _ => false,
            })
        {
            // merging inventories
            val.set_quantity(val.quantity() + nb as i32);
        } else {
            // new insertion in the inventory
            let dto = ItemInventoryDTO::from(item);
            dto.set_quantity(nb as i32);
            self.inventory().append(&dto);
        }
    }

    /// Fetches an item in the current character's inventory.
    pub fn get_item(self, name: impl ToString) -> FoundryResult<ItemInventoryDTO> {
        match self
            .inventory()
            .iter::<ItemInventoryDTO>()
            .find(|i| match i {
                Ok(val) => val.name() == name.to_string(),
                _ => false,
            }) {
            Some(Ok(item)) => Ok(item),
            _ => Err(FoundryError::ItemNotFound),
        }
    }
}
