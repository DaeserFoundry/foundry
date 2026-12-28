mod imp;

use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct TanzaiAbilitiesBlock(ObjectSubclass<imp::TanzaiAbilitiesBlock>)
        @extends    gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Root;
}

impl Default for TanzaiAbilitiesBlock {
    fn default() -> Self {
        Object::new()
    }
}
