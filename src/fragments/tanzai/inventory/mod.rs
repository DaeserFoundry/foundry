mod additem;
mod connect;
mod imp;

use gtk::glib::{self, Object, subclass::types::ObjectSubclassIsExt};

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
        self.imp().model_it.set_model(Some(&self.tmp_inv()));
        // TODO find out how to handle duplicates
    }
}
