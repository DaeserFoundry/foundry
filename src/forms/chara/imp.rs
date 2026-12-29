use std::cell::RefCell;

use adw::ToggleGroup;
use gtk::{
    Box, CompositeTemplate, DropDown, Entry, TextView,
    glib::{self, Properties, subclass::InitializingObject},
    prelude::*,
    subclass::prelude::*,
};
use stag::{Character, system::TTRPGSystem};
use tracing::info;

use crate::fragments::{
    BackstoryBlock,
    tanzai::{TanzaiAbilitiesBlock, TanzaiInventoryBlock, TanzaiMiscInfo, TanzaiStatBlock},
};

#[derive(CompositeTemplate, Default, Properties)]
#[properties(wrapper_type=super::CharaForm)]
#[template(resource = "/daeserfoundry/foundry/forms/charaform.ui")]
pub struct CharaForm {
    #[template_child]
    pub name_entry: TemplateChild<Entry>,
    #[template_child]
    pub fragments: TemplateChild<Box>,
    #[template_child]
    pub rolistname: TemplateChild<Entry>,
    #[template_child]
    pub characlass: TemplateChild<DropDown>,
    #[template_child]
    pub charastatus: TemplateChild<ToggleGroup>,
    #[template_child]
    pub notes: TemplateChild<TextView>,
    // utility properties
    #[property(get, set, construct_only)]
    pub character: RefCell<Character>,
    #[property(get, set, builder(TTRPGSystem::default()))]
    pub system: RefCell<TTRPGSystem>,
}

#[glib::object_subclass]
impl ObjectSubclass for CharaForm {
    const NAME: &'static str = "CharaForm";
    type Type = super::CharaForm;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        TanzaiStatBlock::ensure_type();
        TanzaiInventoryBlock::ensure_type();
        TanzaiMiscInfo::ensure_type();
        TanzaiAbilitiesBlock::ensure_type();
        info!("Loaded all Tanzai-specific fragments");
        // generic fragments
        BackstoryBlock::ensure_type();
        info!("Loaded generic template fragments");
        // core templating
        klass.bind_template();
        info!("Loaded CharaForm template");
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for CharaForm {
    fn constructed(&self) {
        // super() call
        self.parent_constructed();
        // load extra info
        self.obj().resolve_fragments();
        self.obj().set_binds();
    }
}

impl WidgetImpl for CharaForm {}

impl BoxImpl for CharaForm {}
