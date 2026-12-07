use gtk::{
    CompositeTemplate,
    glib::{self, subclass::InitializingObject, types::StaticTypeExt},
    subclass::prelude::*,
};
use tracing::info;

use crate::fragments::ItemLine;

#[derive(CompositeTemplate, Default)]
#[template(resource = "/daeserfoundry/foundry/fragments/tanzai/inventory.ui")]
pub struct TanzaiInventoryBlock {}

#[glib::object_subclass]
impl ObjectSubclass for TanzaiInventoryBlock {
    const NAME: &'static str = "InventoryBlock";
    type Type = super::TanzaiInventoryBlock;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        ItemLine::ensure_type();
        info!("Loaded row");
        // template init
        klass.bind_template();
        info!("Loaded InventoryBlock template");
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TanzaiInventoryBlock {}

impl BoxImpl for TanzaiInventoryBlock {}

impl WidgetImpl for TanzaiInventoryBlock {}
