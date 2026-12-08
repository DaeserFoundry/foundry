use gtk::{
    CompositeTemplate, ListView, NoSelection, SignalListItemFactory,
    glib::{self, subclass::InitializingObject, types::StaticTypeExt},
    subclass::prelude::*,
};
use tracing::info;

use crate::fragments::{
    ItemLine,
    tanzai::inventory::connect::{factory_bind, factory_setup},
};

#[derive(CompositeTemplate, Default)]
#[template(resource = "/daeserfoundry/foundry/fragments/tanzai/inventory.ui")]
pub struct TanzaiInventoryBlock {
    #[template_child]
    pub items: TemplateChild<ListView>,
    #[template_child]
    pub model_it: TemplateChild<NoSelection>,
    #[template_child]
    pub facto_it: TemplateChild<SignalListItemFactory>,
}

#[glib::object_subclass]
impl ObjectSubclass for TanzaiInventoryBlock {
    const NAME: &'static str = "TanzaiInventoryBlock";
    type Type = super::TanzaiInventoryBlock;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        ItemLine::ensure_type();
        info!("Loaded matching row template");
        // template init
        klass.bind_template();
        info!("Loaded InventoryBlock template");
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TanzaiInventoryBlock {
    fn constructed(&self) {
        self.facto_it.connect_setup(factory_bind);
        self.facto_it.connect_bind(factory_setup);
        // TODO extra links
    }
}

impl BoxImpl for TanzaiInventoryBlock {}

impl WidgetImpl for TanzaiInventoryBlock {}
