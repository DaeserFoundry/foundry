use gtk::{
    CompositeTemplate, Entry,
    glib::{self, subclass::InitializingObject},
    subclass::prelude::*,
};
use tracing::info;

#[derive(CompositeTemplate, Default)]
#[template(resource = "/daeserfoundry/foundry/fragments/tanzai/statblock.ui")]
pub struct TanzaiStatBlock {
    // stats widgets
    #[template_child]
    pub strength: TemplateChild<Entry>,
    #[template_child]
    pub dex: TemplateChild<Entry>,
    #[template_child]
    pub social: TemplateChild<Entry>,
    #[template_child]
    pub knowledge: TemplateChild<Entry>,
    #[template_child]
    pub mana: TemplateChild<Entry>,
    #[template_child]
    pub corrosion: TemplateChild<Entry>,
    #[template_child]
    pub constitution: TemplateChild<Entry>,
    // proficiencies
    #[template_child]
    pub arcana_proc: TemplateChild<Entry>,
    #[template_child]
    pub network: TemplateChild<Entry>,
    #[template_child]
    pub lwps: TemplateChild<Entry>,
    // protections
    #[template_child]
    pub ac: TemplateChild<Entry>,
    #[template_child]
    pub mgc: TemplateChild<Entry>,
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

impl ObjectImpl for TanzaiStatBlock {
    fn constructed(&self) {
        self.parent_constructed();
        // TODO add extra registration
    }
}

impl BoxImpl for TanzaiStatBlock {}

impl WidgetImpl for TanzaiStatBlock {}
