use std::cell::RefCell;

use gtk::glib::{self, Properties, prelude::*, subclass::prelude::*};

use crate::characters::Character;

#[derive(Default, Properties)]
#[properties(wrapper_type=super::Campaign)]
pub struct Campaign {
    #[property(get, set)]
    pub name: RefCell<String>,
    #[property(get)]
    pub characters: RefCell<Vec<Character>>,
}

#[glib::object_subclass]
impl ObjectSubclass for Campaign {
    const NAME: &'static str = "Campaign";
    type Type = super::Campaign;
}

#[glib::derived_properties]
impl ObjectImpl for Campaign {}
