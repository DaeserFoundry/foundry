mod imp;

use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct BackstoryBlock(ObjectSubclass<imp::BackstoryBlock>)
        @extends    gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Root;
}

impl BackstoryBlock {
    pub fn new() -> Self {
        Object::builder().build()
    }
}
