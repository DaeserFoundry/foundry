use adw::subclass::prelude::ObjectSubclassIsExt;
use gtk::{
    glib::Variant,
    prelude::{EditableExt, GtkWindowExt},
};

use crate::dialogs::MkCampaignDialog;

// action name
pub const VALIDATE_ACT_NAME: &'static str = "win.validate";

// action handler
pub fn validate(caller: &MkCampaignDialog, _: &str, _: Option<&Variant>) {
    let caller_implementation = caller.imp();
    caller.set_validate(
        caller_implementation.name_entry.text() != ""
            && caller_implementation.toolkit.active_name() != None,
    );
    // close request
    if caller.validate() {
        caller.close();
    }
}
