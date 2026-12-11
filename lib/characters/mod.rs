pub mod charadto;
mod imp;
mod items;
pub mod stats;

use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct Character(ObjectSubclass<imp::Character>);
}

impl Character {
    pub fn new(name: impl ToString) -> Self {
        Object::builder().property("name", name.to_string()).build()
    }
}

impl Default for Character {
    fn default() -> Self {
        Self::new(String::new())
    }
}
