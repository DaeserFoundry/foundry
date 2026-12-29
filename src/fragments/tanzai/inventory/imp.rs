use std::cell::RefCell;

use gtk::{
    CompositeTemplate, ListView, NoSelection, SignalListItemFactory,
    gio::ListStore,
    glib::{self, Properties, subclass::InitializingObject, types::StaticTypeExt},
    prelude::*,
    subclass::prelude::*,
};
use stag::itemsdto::ItemInventoryDTO;
use tracing::info;

use crate::{
    fragments::{
        lines::ItemLine,
        tanzai::inventory::{
            additem::CharaFormAddItemAct,
            connect::{factory_bind, factory_setup},
        },
    },
    utils::FoundryAction,
};

#[derive(CompositeTemplate, Properties)]
#[template(resource = "/daeserfoundry/foundry/fragments/tanzai/inventory.ui")]
#[properties(wrapper_type=super::TanzaiInventoryBlock)]
pub struct TanzaiInventoryBlock {
    #[template_child]
    pub items: TemplateChild<ListView>,
    #[template_child]
    pub model_it: TemplateChild<NoSelection>,
    #[template_child]
    pub facto_it: TemplateChild<SignalListItemFactory>,
    // list properties
    #[property(get, set)]
    pub inventory: RefCell<ListStore>,
    #[property(get, set)]
    pub tmp_inv: RefCell<ListStore>,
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
        // load action
        klass.install_action(CharaFormAddItemAct.name(), None, |caller, txt, var| {
            CharaFormAddItemAct.handle(caller, txt, var);
        });
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for TanzaiInventoryBlock {
    fn constructed(&self) {
        self.facto_it.connect_setup(factory_setup);
        self.facto_it.connect_bind(factory_bind);
        self.obj().set_behavior();
    }
}

impl BoxImpl for TanzaiInventoryBlock {}

impl WidgetImpl for TanzaiInventoryBlock {}

impl Default for TanzaiInventoryBlock {
    fn default() -> Self {
        Self {
            items: TemplateChild::default(),
            model_it: TemplateChild::default(),
            facto_it: TemplateChild::default(),
            inventory: RefCell::new(ListStore::new::<ItemInventoryDTO>()),
            tmp_inv: RefCell::new(ListStore::new::<ItemInventoryDTO>()),
        }
    }
}
