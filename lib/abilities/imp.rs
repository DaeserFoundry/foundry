use gtk::{
    glib::{self, Properties},
    subclass::prelude::*,
};

#[derive(Debug, Default, Properties)]
#[properties(wrapper_type=super::Ability)]
pub struct Ability {}

#[glib::object_subclass]
impl ObjectSubclass for Ability {
    const NAME: &'static str = "Ability";
    type Type = super::Ability;
}

#[glib::derived_properties]
impl ObjectImpl for Ability {}
