mod connect;
mod imp;

use adw::subclass::prelude::ObjectSubclassIsExt;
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

    /// Loads extra behavior info to ensure correct ListStore
    fn set_behavior(&self) {
        self.connect_inventory_notify(|inv| {
            inv.imp().model_it.set_model(Some(&inv.inventory()));
        });
    }
}
