use std::cell::RefCell;

use gtk::{
    gio::ListStore,
    glib::{self, Properties, prelude::*, subclass::prelude::*},
};

use crate::charadto::CharaToChapterDTO;

#[derive(Debug, Properties)]
#[properties(wrapper_type=super::Chapter)]
pub struct Chapter {
    #[property(get, set)]
    pub title: RefCell<String>,
    #[property(get)]
    pub characters: RefCell<ListStore>,
}

#[glib::object_subclass]
impl ObjectSubclass for Chapter {
    const NAME: &'static str = "Chapter";
    type Type = super::Chapter;
}

#[glib::derived_properties]
impl ObjectImpl for Chapter {}

impl Default for Chapter {
    fn default() -> Self {
        Self {
            title: Default::default(),
            characters: RefCell::new(ListStore::new::<CharaToChapterDTO>()),
        }
    }
}
