use std::cell::RefCell;

use adw::{ActionRow, EntryRow, ToggleGroup, subclass::prelude::*};
use gtk::{
    CompositeTemplate,
    glib::{self, Properties, subclass::InitializingObject},
    prelude::*,
};
use tracing::info;

use crate::dialogs::mk_campaign::{
    fetch::{FETCH_FOLDER_ACT, fetch_folder},
    validate::{VALIDATE_ACT_NAME, validate},
};

#[derive(CompositeTemplate, Default, Properties)]
#[properties(wrapper_type=super::MkCampaignDialog)]
#[template(resource = "/com/github/daeserfoundry/foundry/mkCampaignPopup.ui")]
pub struct MkCampaignDialog {
    #[template_child]
    pub name_entry: TemplateChild<EntryRow>,
    #[template_child]
    pub location: TemplateChild<ActionRow>,
    #[template_child]
    pub toolkit: TemplateChild<ToggleGroup>,
    // extra properties
    #[property(get, set)]
    pub validate: RefCell<bool>,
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
        // load actions
        klass.install_action(VALIDATE_ACT_NAME, None, validate);
        klass.install_action_async(FETCH_FOLDER_ACT, None, fetch_folder);
        info!("Linked all actions for MkCampaignDialog");
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template(); // build the window from template
    }
}

// core object override
#[glib::derived_properties]
impl ObjectImpl for MkCampaignDialog {}

// core widget override
impl WidgetImpl for MkCampaignDialog {}

// overriding GtkWindow
impl WindowImpl for MkCampaignDialog {}
