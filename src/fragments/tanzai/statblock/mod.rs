mod imp;

use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct TanzaiStatBlock(ObjectSubclass<imp::TanzaiStatBlock>)
        @extends    gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Root;
}

impl TanzaiStatBlock {
    pub fn new() -> Self {
        Object::builder().build()
    }
}
