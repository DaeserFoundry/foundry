use std::cell::RefCell;

use gtk::{
    CompositeTemplate, SpinButton,
    glib::{self, Properties, subclass::InitializingObject},
    prelude::*,
    subclass::prelude::*,
};
use stag::stats::{StatLogic, StatLogicExt, tanzai::TNZ_STRENGTH};
use tracing::info;

#[derive(CompositeTemplate, Default, Properties)]
#[template(resource = "/daeserfoundry/foundry/fragments/tanzai/statblock.ui")]
#[properties(wrapper_type=super::TanzaiStatBlock)]
pub struct TanzaiStatBlock {
    #[template_child]
    pub strength: TemplateChild<SpinButton>,
    #[template_child]
    pub dex: TemplateChild<SpinButton>,
    #[template_child]
    pub social: TemplateChild<SpinButton>,
    #[template_child]
    pub know: TemplateChild<SpinButton>,
    #[template_child]
    pub mana: TemplateChild<SpinButton>,
    #[template_child]
    pub corrosion: TemplateChild<SpinButton>,
    #[template_child]
    pub consti: TemplateChild<SpinButton>,
    // proficiencies
    #[template_child]
    pub arcana: TemplateChild<SpinButton>,
    #[template_child]
    pub network: TemplateChild<SpinButton>,
    #[template_child]
    pub lghtwps: TemplateChild<SpinButton>,
    // protections
    #[template_child]
    pub ac: TemplateChild<SpinButton>,
    #[template_child]
    pub mc: TemplateChild<SpinButton>,
    // utilities
    #[property(get, set)]
    pub stats: RefCell<StatLogic>,
}

#[glib::object_subclass]
impl ObjectSubclass for TanzaiStatBlock {
    const NAME: &'static str = "TanzaiStatBlock";
    type Type = super::TanzaiStatBlock;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        info!("Loaded TanzaiStatBlock template");
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for TanzaiStatBlock {
    fn constructed(&self) {
        self.parent_constructed();
        self.obj().set_adjustments();
        // tweak template fields with stat block info
        self.obj().connect_stats_notify(|block| {
            block
                .imp()
                .strength
                .set_value(block.stats().get_stat(TNZ_STRENGTH) as f64);
        });
    }
}

impl BoxImpl for TanzaiStatBlock {}

impl WidgetImpl for TanzaiStatBlock {}
