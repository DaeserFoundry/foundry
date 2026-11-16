use adw::{ActionRow, EntryRow, ToggleGroup, subclass::prelude::*};
use gtk::{
    CompositeTemplate,
    glib::{self, subclass::InitializingObject},
};
use tracing::info;

use crate::dialogs::mk_campaign::fetch::{FETCH_FOLDER_ACT, fetch_folder};

#[derive(CompositeTemplate, Default)]
#[template(resource = "/com/github/daeserfoundry/foundry/mkCampaignPopup.ui")]
pub struct MkCampaignDialog {
    #[template_child]
    pub name_entry: TemplateChild<EntryRow>,
    #[template_child]
    pub location: TemplateChild<ActionRow>,
    #[template_child]
    pub toolkit: TemplateChild<ToggleGroup>,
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
        // extra dialog
        klass.install_action_async(FETCH_FOLDER_ACT, None, fetch_folder);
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
