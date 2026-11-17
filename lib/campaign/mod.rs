mod imp;

use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct Campaign(ObjectSubclass<imp::Campaign>);
}

// public API
impl Campaign {
    pub fn new(name: impl ToString) -> Self {
        Object::builder().property("name", name.to_string()).build()
    }
}
