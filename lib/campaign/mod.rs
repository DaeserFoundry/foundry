mod imp;

use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct Campaign(ObjectSubclass<imp::Campaign>);
}

// public API
impl Campaign {
    pub fn new(name: impl ToString) -> Self {
        Object::builder().build()
    }
}
