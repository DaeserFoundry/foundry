use std::cell::RefCell;

use gtk::{
    CompositeTemplate, ListView, NoSelection, SignalListItemFactory,
    gio::ListStore,
    glib::{self, Properties, subclass::InitializingObject},
    prelude::*,
    subclass::prelude::*,
};
use stag::abilitiesdto::AbilityDTO;
use tracing::info;

use crate::fragments::lines::AbilityLine;

#[derive(CompositeTemplate, Properties)]
#[template(resource = "/daeserfoundry/foundry/fragments/tanzai/abilities.ui")]
#[properties(wrapper_type=super::TanzaiAbilitiesBlock)]
pub struct TanzaiAbilitiesBlock {
    #[template_child]
    pub abilities: TemplateChild<ListView>,
    #[template_child]
    pub factory: TemplateChild<SignalListItemFactory>,
    #[template_child]
    pub model: TemplateChild<NoSelection>,
    // utility properties
    #[property(get, set)]
    pub abilities_list: RefCell<ListStore>,
}

#[glib::object_subclass]
impl ObjectSubclass for TanzaiAbilitiesBlock {
    const NAME: &'static str = "TanzaiAbilitiesBlock";
    type Type = super::TanzaiAbilitiesBlock;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        AbilityLine::ensure_type();
        info!("Checked for utility types for TanzaiAbilitiesBlock");
        klass.bind_template();
        info!("Loaded TanzaiAbilitiesBlock template");
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for TanzaiAbilitiesBlock {
    fn constructed(&self) {
        self.parent_constructed();
        self.obj().set_behavior();
    }
}

impl BoxImpl for TanzaiAbilitiesBlock {}

impl WidgetImpl for TanzaiAbilitiesBlock {}

impl Default for TanzaiAbilitiesBlock {
    fn default() -> Self {
        Self {
            abilities: TemplateChild::default(),
            factory: TemplateChild::default(),
            model: TemplateChild::default(),
            abilities_list: RefCell::new(ListStore::new::<AbilityDTO>()),
        }
    }
}
