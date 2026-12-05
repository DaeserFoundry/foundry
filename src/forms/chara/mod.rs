mod imp;

use adw::subclass::prelude::ObjectSubclassIsExt;
use gtk::{
    glib::{self, Object},
    prelude::BoxExt,
};
use stag::{Character, system::TTRPGSystem};

use crate::fragments::tanzai::TanzaiStatBlock;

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

    /// DEfine what fragments to add to the current form
    fn resolve_fragments(&self) {
        match self.system() {
            TTRPGSystem::Tanzai => {
                self.imp().fragments.append(&TanzaiStatBlock::new());
                // TODO add extra fragments
            } // TODO more systems later
        }
    }

    /// Loads all relevant binds for the inner objects
    fn set_binds(&self) {
        // TODO find out how to do transitivity on properties
        // TODO bind field properties values
    }
}
