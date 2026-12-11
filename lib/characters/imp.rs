use std::cell::{OnceCell, RefCell};

use gtk::{
    gio::ListStore,
    glib::{self, Properties, prelude::*, subclass::prelude::*},
};

use crate::{
    itemsdto::ItemInventoryDTO,
    stats::{StatLogic, tanzai::TanzaiStatLogic},
};

#[derive(Debug, Properties)]
#[properties(wrapper_type=super::Character)]
pub struct Character {
    #[property(get, set)]
    pub name: OnceCell<String>,
    #[property(get, set)]
    pub inventory: RefCell<ListStore>,
    // TODO system-specific fields
    #[property(get, set)]
    pub stats: RefCell<StatLogic>,
}

#[glib::object_subclass]
impl ObjectSubclass for Character {
    const NAME: &'static str = "Character";
    type Type = super::Character;
}

#[glib::derived_properties]
impl ObjectImpl for Character {}

impl Default for Character {
    fn default() -> Self {
        Self {
            name: OnceCell::new(),
            inventory: RefCell::new(ListStore::new::<ItemInventoryDTO>()),
            // TODO system-specific fields
            stats: RefCell::new(TanzaiStatLogic::default()),
        }
    }
}
