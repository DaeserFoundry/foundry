use std::cell::RefCell;

use gtk::glib::{self, Properties, prelude::*, subclass::prelude::*};

#[derive(Debug, Default, Properties)]
#[properties(wrapper_type=super::Chapter)]
pub struct Chapter {
    #[property(get, set)]
    pub title: RefCell<String>,
}

#[glib::object_subclass]
impl ObjectSubclass for Chapter {
    const NAME: &'static str = "Chapter";
    type Type = super::Chapter;
}

#[glib::derived_properties]
impl ObjectImpl for Chapter {}
