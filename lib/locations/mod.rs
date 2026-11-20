mod imp;

use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct Location(ObjectSubclass<imp::Location>);
}

impl Location {
    pub fn new(name: impl ToString) -> Self {
        Object::builder().property("name", name.to_string()).build()
    }
}
