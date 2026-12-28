use std::cell::RefCell;

use gtk::{
    glib::{self, Properties},
    prelude::*,
    subclass::prelude::*,
};

#[derive(Debug, Default, Properties)]
#[properties(wrapper_type=super::Ability)]
pub struct Ability {
    #[property(get, set)]
    pub name: RefCell<String>,
}

#[glib::object_subclass]
impl ObjectSubclass for Ability {
    const NAME: &'static str = "Ability";
    type Type = super::Ability;
}

#[glib::derived_properties]
impl ObjectImpl for Ability {}
