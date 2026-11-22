use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, glib};
use tracing::info;

#[derive(CompositeTemplate, Default)]
#[template(resource = "/com/github/daeserfoundry/foundry/mkEntry.ui")]
pub struct MkEntryDialog {}

#[glib::object_subclass]
impl ObjectSubclass for MkEntryDialog {
    const NAME: &'static str = "MkEntryDialog";
    type Type = super::MkEntryDialog;
    type ParentType = gtk::Window;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        info!("Loaded MkEntryDialog template");
        // TODO load actions
    }
}

impl ObjectImpl for MkEntryDialog {}

impl WidgetImpl for MkEntryDialog {}

impl WindowImpl for MkEntryDialog {}
