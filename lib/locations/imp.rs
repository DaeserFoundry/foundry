use std::cell::RefCell;

use gtk::glib::{self, Properties, prelude::*, subclass::prelude::*};

#[derive(Debug, Default, Properties)]
#[properties(wrapper_type=super::Location)]
pub struct Location {
    #[property(get, set)]
    pub name: RefCell<String>,
}

#[glib::object_subclass]
impl ObjectSubclass for Location {
    const NAME: &'static str = "Location";
    type Type = super::Location;
}

#[glib::derived_properties]
impl ObjectImpl for Location {}
