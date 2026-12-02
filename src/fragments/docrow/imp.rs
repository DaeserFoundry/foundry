use std::cell::RefCell;

use gtk::{
    CompositeTemplate, Label,
    glib::{self, Properties, subclass::InitializingObject},
    prelude::*,
    subclass::prelude::*,
};
use tracing::info;

#[derive(CompositeTemplate, Default, Properties)]
#[properties(wrapper_type=super::DocRow)]
#[template(resource = "/daeserfoundry/foundry/fragments/docrow.ui")]
pub struct DocRow {
    #[template_child]
    pub row_name: TemplateChild<Label>,
    // utility properties
    #[property(get, set)]
    pub name: RefCell<String>,
}

#[glib::object_subclass]
impl ObjectSubclass for DocRow {
    const NAME: &'static str = "DocRow";
    type Type = super::DocRow;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        info!("Loaded DocRow template");
        // TODO load actions
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for DocRow {
    fn constructed(&self) {
        self.parent_constructed();
        // binding self to label
        self.obj()
            .bind_property::<Label>("name", self.row_name.as_ref(), "label")
            .bidirectional()
            .build();
    }
}

impl BoxImpl for DocRow {}

impl WidgetImpl for DocRow {}
