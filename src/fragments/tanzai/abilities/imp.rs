use gtk::{
    CompositeTemplate, ListView, NoSelection, SignalListItemFactory,
    glib::{self, Properties, subclass::InitializingObject},
    subclass::prelude::*,
};
use tracing::info;

#[derive(CompositeTemplate, Default, Properties)]
#[template(resource = "/daeserfoundry/foundry/fragments/tanzai/abilities.ui")]
#[properties(wrapper_type=super::TanzaiAbilitiesBlock)]
pub struct TanzaiAbilitiesBlock {
    #[template_child]
    pub abilities: TemplateChild<ListView>,
    #[template_child]
    pub factory: TemplateChild<SignalListItemFactory>,
    #[template_child]
    pub mode: TemplateChild<NoSelection>,
}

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

#[glib::derived_properties]
impl ObjectImpl for TanzaiAbilitiesBlock {
    fn constructed(&self) {
        self.parent_constructed();
        // TODO extra init
    }
}

impl BoxImpl for TanzaiAbilitiesBlock {}

impl WidgetImpl for TanzaiAbilitiesBlock {}
