use std::cell::RefCell;

use gtk::{
    gio::ListStore,
    glib::{self, Properties, prelude::*, subclass::prelude::*},
};

use crate::characters::Character;

#[derive(Properties)]
#[properties(wrapper_type=super::Campaign)]
pub struct Campaign {
    #[property(get, set)]
    pub name: RefCell<String>,
    // sub-arrays
    #[property(get)]
    pub characters: RefCell<ListStore>,
}

#[glib::object_subclass]
impl ObjectSubclass for Campaign {
    const NAME: &'static str = "Campaign";
    type Type = super::Campaign;
}

#[glib::derived_properties]
impl ObjectImpl for Campaign {}

// default override since ListStore can't be defaulted
impl Default for Campaign {
    fn default() -> Self {
        Self {
            name: RefCell::new(String::new()),
            // arrays
            characters: RefCell::new(ListStore::new::<Character>()),
        }
    }
}
