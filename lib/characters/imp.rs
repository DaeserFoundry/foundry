use std::cell::RefCell;

use gtk::{
    gio::ListStore,
    glib::{self, Properties, prelude::*, subclass::prelude::*},
};

use crate::{
    abilitiesdto::AbilityDTO,
    info::{MiscInfo, tanzai::TanzaiCharaMiscInfo},
    itemsdto::ItemInventoryDTO,
    stats::{StatLogic, tanzai::TanzaiStatLogic},
};

#[derive(Debug, Properties)]
#[properties(wrapper_type=super::Character)]
pub struct Character {
    #[property(get, set)]
    pub name: RefCell<String>,
    #[property(get, set)]
    pub rolist: RefCell<String>,
    #[property(get, set)]
    pub notes: RefCell<String>,
    #[property(get, set)]
    pub backstory: RefCell<String>,
    #[property(get, set)]
    pub inventory: RefCell<ListStore>,
    #[property(get, set)]
    pub abilities: RefCell<ListStore>,
    // system-specific fields
    #[property(get, set)]
    pub stats: RefCell<StatLogic>,
    #[property(get, set)]
    pub info: RefCell<MiscInfo>,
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
            name: RefCell::new(String::default()),
            rolist: RefCell::new(String::default()),
            notes: RefCell::new(String::default()),
            backstory: RefCell::new(String::default()),
            inventory: RefCell::new(ListStore::new::<ItemInventoryDTO>()),
            abilities: RefCell::new(ListStore::new::<AbilityDTO>()),
            // system-specific fields
            stats: RefCell::new(TanzaiStatLogic::default().upcast()),
            info: RefCell::new(TanzaiCharaMiscInfo::default().upcast()),
        }
    }
}
