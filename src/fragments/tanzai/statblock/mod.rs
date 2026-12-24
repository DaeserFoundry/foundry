mod edits;
mod imp;

use gtk::{
    glib::{self, Object, object::ObjectExt, subclass::types::ObjectSubclassIsExt},
    prelude::EditableExtManual,
};
use stag::stats::tanzai::TNZ_STRENGTH;

use crate::fragments::tanzai::statblock::edits::{check_isint, check_write};

// Remembering the correct value for the buttons property
const SPINBTN_TEXTVALUE_PROPERTY: &'static str = "value";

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

    /// Loads adjustment binds for the statblock
    fn set_adjustments(&self) {
        self.imp().strength.connect_insert_text(check_write);
        self.imp().dex.connect_insert_text(check_write);
        self.imp().social.connect_insert_text(check_write);
        self.imp().know.connect_insert_text(check_write);
        self.imp().mana.connect_insert_text(check_write);
        self.imp().corrosion.connect_insert_text(check_write);
        self.imp().consti.connect_insert_text(check_write);
        self.imp().ac.connect_insert_text(check_write);
        self.imp().mc.connect_insert_text(check_write);
        // simpler checks
        self.imp().arcana.connect_insert_text(check_isint);
        self.imp().network.connect_insert_text(check_isint);
        self.imp().lghtwps.connect_insert_text(check_isint);
    }

    /// Loads all bindings from inner StatLogic to widgets
    fn set_binds(&self) {
        self.stats()
            .bind_property(
                TNZ_STRENGTH,
                &self.imp().strength.get(),
                SPINBTN_TEXTVALUE_PROPERTY,
            )
            .sync_create()
            .bidirectional()
            .build();
    }
}
