mod imp;

use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct CharaForm(ObjectSubclass<imp::CharaForm>)
        @extends    gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Root;
}

impl CharaForm {
    pub fn new() -> Self {
        Object::builder().build() // TODO check how to bind these
    }
}
