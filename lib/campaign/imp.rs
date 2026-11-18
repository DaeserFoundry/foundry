use std::cell::OnceCell;

use gtk::glib::{self, Properties, prelude::*, subclass::prelude::*};

#[derive(Default, Properties)]
#[properties(wrapper_type=super::Campaign)]
pub struct Campaign {
    #[property(get, set)]
    pub name: OnceCell<String>,
    #[property(get)]
    pub characters: OnceCell<Vec<String>>,
}

#[glib::object_subclass]
impl ObjectSubclass for Campaign {
    const NAME: &'static str = "Campaign";
    type Type = super::Campaign;
}

#[glib::derived_properties]
impl ObjectImpl for Campaign {}
