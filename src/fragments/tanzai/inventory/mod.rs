mod additem;
mod connect;
mod imp;

use adw::subclass::prelude::ObjectSubclassIsExt;
use gtk::{
    gio::prelude::ListModelExtManual,
    glib::{self, Object},
};
use stag::itemsdto::ItemInventoryDTO;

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
            // merge both lists information
            for inv_item in inv.inventory().iter::<ItemInventoryDTO>() {
                let item = inv_item.expect("Should be an ItemInventoryDTO");
                match inv.tmp_inv().iter::<ItemInventoryDTO>().find(|i| match i {
                    Ok(val) => val.name() == item.name(),
                    _ => false,
                }) {
                    Some(Ok(v)) => v.set_quantity(v.quantity() + item.quantity()),
                    _ => inv.tmp_inv().append(&item),
                }
            }
            inv.imp().model_it.set_model(Some(&inv.tmp_inv()));
        });
    }
}
