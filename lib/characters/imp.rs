use std::cell::OnceCell;

use gtk::glib::{self, Properties, prelude::*, subclass::prelude::*};

#[derive(Debug, Default, Properties)]
#[properties(wrapper_type=super::Character)]
pub struct Character {
    // TODO add identifier
    #[property(get, set)]
    pub name: OnceCell<String>,
}

#[glib::object_subclass]
impl ObjectSubclass for Character {
    const NAME: &'static str = "Character";
    type Type = super::Character;
}

#[glib::derived_properties]
impl ObjectImpl for Character {}
