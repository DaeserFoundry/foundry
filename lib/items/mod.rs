mod imp;

use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct Item(ObjectSubclass<imp::Item>);
}

impl Item {
    pub fn new(name: impl ToString) -> Self {
        Object::builder().property("name", name.to_string()).build()
    }
}
