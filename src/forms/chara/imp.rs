use gtk::{
    CompositeTemplate,
    {
        glib::{self, subclass::InitializingObject},
        subclass::prelude::*,
    },
};
use tracing::info;

#[derive(CompositeTemplate, Default)]
#[template(resource = "/daeserfoundry/foundry/forms/charaform.ui")]
pub struct CharaForm {}

#[glib::object_subclass]
impl ObjectSubclass for CharaForm {
    const NAME: &'static str = "CharaForm";
    type Type = super::CharaForm;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        info!("Loaded CharaForm template");
        // TODO load actions
        // TODO load extra dialogs
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for CharaForm {
    fn constructed(&self) {
        // super() call
        self.parent_constructed();
    }
}

impl WidgetImpl for CharaForm {}

impl BoxImpl for CharaForm {}
