mod connect;
mod imp;

use gtk::glib::{self, Object, subclass::types::ObjectSubclassIsExt};

use crate::fragments::tanzai::abilities::connect::{factory_bind, factory_setup};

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

impl TanzaiAbilitiesBlock {
    /// Loads relevant binds
    fn set_behavior(&self) {
        self.imp().factory.connect_setup(factory_setup);
        self.imp().factory.connect_bind(factory_bind);
        self.connect_abilities_list_notify(|obj| {
            obj.imp().model.set_model(Some(&obj.abilities_list()));
        });
    }
}
