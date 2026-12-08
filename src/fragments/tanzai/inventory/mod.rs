mod connect;
mod imp;

use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct TanzaiInventoryBlock(ObjectSubclass<imp::TanzaiInventoryBlock>)
        @extends    gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Root;
}

impl TanzaiInventoryBlock {
    pub fn new() -> Self {
        Object::builder().build()
    }
}
