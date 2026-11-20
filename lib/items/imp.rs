use std::cell::RefCell;

use gtk::glib::{self, Properties, prelude::*, subclass::prelude::*};

use crate::category::ItemCategory;

#[derive(Debug, Default, Properties)]
#[properties(wrapper_type=super::Item)]
pub struct Item {
    #[property(get, set)]
    pub name: RefCell<String>,
    #[property(get, set, builder(ItemCategory::Misc))]
    pub category: RefCell<ItemCategory>,
}

#[glib::object_subclass]
impl ObjectSubclass for Item {
    const NAME: &'static str = "Item";
    type Type = super::Item;
}

#[glib::derived_properties]
impl ObjectImpl for Item {}
