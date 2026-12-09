pub mod category;
pub mod itemsdto;
mod imp;

use gtk::glib::{self, Object};

use crate::category::ItemCategory;

glib::wrapper! {
    pub struct Item(ObjectSubclass<imp::Item>);
}

impl Item {
    pub fn new(name: impl ToString, ttype: ItemCategory) -> Self {
        Object::builder()
            .property("name", name.to_string())
            .property("category", ttype)
            .build()
    }
}
