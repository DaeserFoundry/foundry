mod imp;

use adw::subclass::prelude::ObjectSubclassIsExt;
use gtk::{
    glib::{self, Object, object::ObjectExt},
    prelude::BoxExt,
};
use stag::{Character, system::TTRPGSystem};

use crate::fragments::{
    BackstoryBlock,
    tanzai::{TanzaiAbilitiesBlock, TanzaiInventoryBlock, TanzaiMiscInfo, TanzaiStatBlock},
};

glib::wrapper! {
    pub struct CharaForm(ObjectSubclass<imp::CharaForm>)
        @extends    gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Root;
}

impl CharaForm {
    /// Custom constructor to keep character infomation in the form
    pub fn new(chara: &Character) -> Self {
        Object::builder().property("character", &chara).build()
    }

    /// Define what fragments to add to the current form
    fn resolve_fragments(&self) {
        match self.system() {
            TTRPGSystem::Tanzai => {
                // Misc info
                let miscinfo = TanzaiMiscInfo::new();
                self.character()
                    .bind_property("info", &miscinfo, "info")
                    .sync_create()
                    .bidirectional()
                    .build();
                self.imp().fragments.append(&miscinfo);
                // stats block
                let statblock = TanzaiStatBlock::new();
                self.character()
                    .bind_property("stats", &statblock, "stats")
                    .sync_create()
                    .bidirectional()
                    .build();
                self.imp().fragments.append(&statblock);
                // adding backstory fragment
                let backstory = BackstoryBlock::new();
                self.character()
                    .bind_property("backstory", &backstory, "story")
                    .bidirectional()
                    .build();
                self.imp().fragments.append(&backstory);
                // adding inventory fragment
                let invblock = TanzaiInventoryBlock::new();
                self.character()
                    .bind_property("inventory", &invblock, "inventory")
                    .bidirectional()
                    .build();
                self.imp().fragments.append(&invblock);
                // abilities fragments
                let abilitiesblock = TanzaiAbilitiesBlock::default();
                self.imp().fragments.append(&abilitiesblock);
            } // TODO more systems later
        }
    }

    /// Loads all relevant binds for the inner objects
    fn set_binds(&self) {
        // bind name_entry text value
        self.imp()
            .name_entry
            .bind_property("text", &self.character(), "name")
            .bidirectional()
            .build();
        self.character()
            .bind_property("rolist", &self.imp().rolistname.get(), "text")
            .bidirectional()
            .sync_create()
            .build();
        self.character()
            .bind_property("notes", &self.imp().notes.get(), "text")
            .bidirectional()
            .sync_create()
            .build();
    }
}
