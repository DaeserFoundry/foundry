mod add;
mod get;
mod imp;
pub mod system;

use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct Campaign(ObjectSubclass<imp::Campaign>);
}

// public construction methods
impl Campaign {
    /// Builds a new campaign with nothing in it
    pub fn new(name: impl ToString) -> Self {
        Object::builder().property("name", name.to_string()).build()
    }
}

impl Default for Campaign {
    fn default() -> Self {
        Self::new(String::new())
    }
}
