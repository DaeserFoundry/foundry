use std::cell::RefCell;

use gtk::{
    CompositeTemplate, Entry, NoSelection, SignalListItemFactory,
    glib::{self, Properties, subclass::InitializingObject},
    prelude::*,
    subclass::prelude::*,
};
use stag::Chapter;
use tracing::info;

#[derive(CompositeTemplate, Default, Properties)]
#[template(resource = "/daeserfoundry/foundry/forms/chapterform.ui")]
#[properties(wrapper_type=super::ChapterForm)]
pub struct ChapterForm {
    #[template_child]
    pub name_entry: TemplateChild<Entry>,
    #[template_child]
    pub charafactory: TemplateChild<SignalListItemFactory>,
    #[template_child]
    pub charamodel: TemplateChild<NoSelection>,
    #[template_child]
    pub locfactory: TemplateChild<SignalListItemFactory>,
    #[template_child]
    pub locmodel: TemplateChild<NoSelection>,
    // utility properties
    #[property(get, set, construct_only)]
    pub chapter: RefCell<Chapter>,
}

#[glib::object_subclass]
impl ObjectSubclass for ChapterForm {
    const NAME: &'static str = "ChapterForm";
    type Type = super::ChapterForm;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        info!("Loaded ChapterForm template");
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for ChapterForm {
    fn constructed(&self) {
        self.parent_constructed();
        self.obj().set_binds();
    }
}

impl BoxImpl for ChapterForm {}

impl WidgetImpl for ChapterForm {}
