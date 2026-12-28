use gtk::{
    CompositeTemplate,
    glib::{self, subclass::InitializingObject},
    subclass::prelude::*,
};
use tracing::info;

#[derive(CompositeTemplate, Default)]
#[template(resource = "/daeserfoundry/foundry/fragments/tanzai/abilities.ui")]
pub struct TanzaiAbilitiesBlock {}

#[glib::object_subclass]
impl ObjectSubclass for TanzaiAbilitiesBlock {
    const NAME: &'static str = "TanzaiAbilitiesBlock";
    type Type = super::TanzaiAbilitiesBlock;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        info!("Loaded TanzaiAbilitiesBlock template");
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TanzaiAbilitiesBlock {}

impl BoxImpl for TanzaiAbilitiesBlock {}

impl WidgetImpl for TanzaiAbilitiesBlock {}
