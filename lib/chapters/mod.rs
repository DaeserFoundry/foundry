mod add;
mod imp;

use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct Chapter(ObjectSubclass<imp::Chapter>);
}

impl Chapter {
    pub fn new(title: impl ToString) -> Self {
        Object::builder()
            .property("title", title.to_string())
            .build()
    }
}

impl Default for Chapter {
    fn default() -> Self {
        Object::new()
    }
}
