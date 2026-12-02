use gtk::{
    CompositeTemplate,
    glib::{self, subclass::InitializingObject},
    subclass::prelude::*,
};
use tracing::info;

#[derive(CompositeTemplate, Default)]
#[template(resource = "/daeserfoundry/foundry/fragments/docrow.ui")]
pub struct DocRow {}

#[glib::object_subclass]
impl ObjectSubclass for DocRow {
    const NAME: &'static str = "DocRow";
    type Type = super::DocRow;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        info!("Loaded DocRow template");
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for DocRow {
    fn constructed(&self) {
        self.parent_constructed();
    }
}

impl BoxImpl for DocRow {}

impl WidgetImpl for DocRow {}
