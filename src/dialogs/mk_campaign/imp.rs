use adw::{EntryRow, subclass::prelude::*};
use gtk::{
    CompositeTemplate,
    glib::{self, subclass::InitializingObject},
};
use tracing::info;

#[derive(CompositeTemplate, Default)]
#[template(resource = "/com/github/daeserfoundry/foundry/mkCampaignPopup.ui")]
pub struct MkCampaignDialog {
    #[template_child]
    pub name_entry: TemplateChild<EntryRow>,
    // path entry widgets
}

// subclassing our window
#[glib::object_subclass]
impl ObjectSubclass for MkCampaignDialog {
    const NAME: &'static str = "MkCampaignDialog";
    type Type = super::MkCampaignDialog;
    type ParentType = gtk::Window;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        info!("Loaded MkCampaignDialog template");
        // TODO load actions
        // TODO load extra dialogs
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template(); // build the window from template
    }
}

// core object override
impl ObjectImpl for MkCampaignDialog {}

// core widget override
impl WidgetImpl for MkCampaignDialog {}

// overriding GtkWindow
impl WindowImpl for MkCampaignDialog {}
