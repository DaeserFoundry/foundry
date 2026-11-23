use gtk::{gio::prelude::ActionGroupExt, glib::Variant};
use tracing::info;

use crate::{
    dialogs::MkEntryDialog,
    window::{FoundryWindow, actions::addchara::ADDCHARA_ACTION},
};

// action name
pub const ADDENTRY_ACT: &'static str = "win.addentry";

// action handler
pub async fn addentry(caller: FoundryWindow, _: String, _: Option<Variant>) {
    let dialog = MkEntryDialog::new(&caller);
    if let Some(choice) = dialog.run().await {
        info!("Fetched document choice");
        caller.activate_action(ADDCHARA_ACTION, None);
    }
}
