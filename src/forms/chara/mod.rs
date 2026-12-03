mod imp;

use gtk::glib::{self, Object};
use stag::Character;

glib::wrapper! {
    pub struct CharaForm(ObjectSubclass<imp::CharaForm>)
        @extends    gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Root;
}

impl CharaForm {
    /// Custom constructor to keep character infomation in the form
    pub fn new(chara: &Character) -> Self {
        Object::builder().property("character", chara).build()
    }

    /// Loads all relevant binds for the inner objects
    fn set_binds(&self) {}
}
