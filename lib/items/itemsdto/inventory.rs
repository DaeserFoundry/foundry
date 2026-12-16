use gtk::glib::{self, Object};
use serde::{Deserialize, Serialize};

use crate::Item;

glib::wrapper! {
    pub struct ItemInventoryDTO(ObjectSubclass<imp::ItemInventoryDTO>);
}

impl From<Item> for ItemInventoryDTO {
    fn from(value: Item) -> Self {
        Object::builder()
            .property("name", value.name())
            .property("quantity", 0)
            .build()
    }
}

impl Default for ItemInventoryDTO {
    fn default() -> Self {
        Object::builder()
            .property("name", String::default())
            .property("quantity", 0)
            .build()
    }
}

/// A Serializable DTO for our DTO, because DTOCeption is always a good thing.
#[derive(Deserialize, Serialize)]
pub struct InventoryDTODTO {
    pub name: String,
    pub quantity: i32,
}

impl From<&ItemInventoryDTO> for InventoryDTODTO {
    fn from(value: &ItemInventoryDTO) -> Self {
        Self {
            name: value.name(),
            quantity: value.quantity(),
        }
    }
}

mod imp {
    use std::cell::RefCell;

    use gtk::glib::{self, Properties, prelude::*, subclass::prelude::*};

    #[derive(Debug, Default, Properties)]
    #[properties(wrapper_type=super::ItemInventoryDTO)]
    pub struct ItemInventoryDTO {
        #[property(get, set)]
        pub name: RefCell<String>,
        #[property(get, set)]
        pub quantity: RefCell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ItemInventoryDTO {
        const NAME: &'static str = "ItemInventoryDTO";
        type Type = super::ItemInventoryDTO;
    }

    #[glib::derived_properties]
    impl ObjectImpl for ItemInventoryDTO {}
}
