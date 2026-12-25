mod edits;
mod imp;

use gtk::{
    glib::{self, Object, object::ObjectExt, subclass::types::ObjectSubclassIsExt, value::ToValue},
    prelude::EditableExtManual,
};
use stag::stats::tanzai::{
    TNZ_ARCANA, TNZ_CORROSION, TNZ_DEXTERITY, TNZ_KNOWLEDGE, TNZ_LIGHTWPS, TNZ_MANA_STATNAME,
    TNZ_NETWORK, TNZ_SOCIAL, TNZ_STRENGTH,
};

use crate::fragments::tanzai::statblock::edits::check_write;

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
    }

    /// Loads all bindings from inner StatLogic to widgets
    fn set_binds(&self) {
        self.stats()
            .bind_property(
                TNZ_STRENGTH,
                &self.imp().strength.get(),
                SPINBTN_TEXTVALUE_PROPERTY,
            )
            .transform_to(|_, val: i32| Some((val as f64).to_value()))
            .transform_from(|_, val: f64| Some((val.round() as i32).to_value()))
            .sync_create()
            .bidirectional()
            .build();
        self.stats()
            .bind_property(
                TNZ_DEXTERITY,
                &self.imp().dex.get(),
                SPINBTN_TEXTVALUE_PROPERTY,
            )
            .transform_to(|_, val: i32| Some((val as f64).to_value()))
            .transform_from(|_, val: f64| Some((val.round() as i32).to_value()))
            .sync_create()
            .bidirectional()
            .build();
        self.stats()
            .bind_property(
                TNZ_SOCIAL,
                &self.imp().social.get(),
                SPINBTN_TEXTVALUE_PROPERTY,
            )
            .transform_to(|_, val: i32| Some((val as f64).to_value()))
            .transform_from(|_, val: f64| Some((val.round() as i32).to_value()))
            .sync_create()
            .bidirectional()
            .build();
        self.stats()
            .bind_property(
                TNZ_KNOWLEDGE,
                &self.imp().know.get(),
                SPINBTN_TEXTVALUE_PROPERTY,
            )
            .transform_to(|_, val: i32| Some((val as f64).to_value()))
            .transform_from(|_, val: f64| Some((val.round() as i32).to_value()))
            .sync_create()
            .bidirectional()
            .build();
        self.stats()
            .bind_property(
                TNZ_MANA_STATNAME,
                &self.imp().mana.get(),
                SPINBTN_TEXTVALUE_PROPERTY,
            )
            .transform_to(|_, val: i32| Some((val as f64).to_value()))
            .transform_from(|_, val: f64| Some((val.round() as i32).to_value()))
            .sync_create()
            .bidirectional()
            .build();
        self.stats()
            .bind_property(
                TNZ_CORROSION,
                &self.imp().corrosion.get(),
                SPINBTN_TEXTVALUE_PROPERTY,
            )
            .transform_to(|_, val: i32| Some((val as f64).to_value()))
            .transform_from(|_, val: f64| Some((val.round() as i32).to_value()))
            .sync_create()
            .bidirectional()
            .build();
        self.stats()
            .bind_property(
                TNZ_NETWORK,
                &self.imp().network.get(),
                SPINBTN_TEXTVALUE_PROPERTY,
            )
            .transform_to(|_, val: i32| Some((val as f64).to_value()))
            .transform_from(|_, val: f64| Some((val.round() as i32).to_value()))
            .sync_create()
            .bidirectional()
            .build();
        self.stats()
            .bind_property(
                TNZ_ARCANA,
                &self.imp().arcana.get(),
                SPINBTN_TEXTVALUE_PROPERTY,
            )
            .transform_to(|_, val: i32| Some((val as f64).to_value()))
            .transform_from(|_, val: f64| Some((val.round() as i32).to_value()))
            .sync_create()
            .bidirectional()
            .build();
        self.stats()
            .bind_property(
                TNZ_LIGHTWPS,
                &self.imp().lghtwps.get(),
                SPINBTN_TEXTVALUE_PROPERTY,
            )
            .transform_to(|_, val: i32| Some((val as f64).to_value()))
            .transform_from(|_, val: f64| Some((val.round() as i32).to_value()))
            .sync_create()
            .bidirectional()
            .build();
    }
}
