use gtk::{gio::prelude::ActionGroupExt, glib::Variant};
use tracing::info;

use crate::{
    dialogs::{MkEntryDialog, choice::EntryChoice},
    window::{
        FoundryWindow,
        actions::{
            addchapter::ADDCHAPTER_ACTION, addchara::ADDCHARA_ACTION, additem::ADDITEM_ACTION,
            addlocation::ADDLOCATION_ACTION,
        },
    },
};

// action name
pub const ADDENTRY_ACT: &'static str = "win.addentry";

// action handler
pub async fn addentry(caller: FoundryWindow, _: String, _: Option<Variant>) {
    let dialog = MkEntryDialog::new(&caller);
    if let Some(choice) = dialog.run().await {
        info!("Fetched document choice");
        dialog.activate_action(
            match choice {
                EntryChoice::Character => ADDCHARA_ACTION,
                EntryChoice::Location => ADDLOCATION_ACTION,
                EntryChoice::Chapter => ADDCHAPTER_ACTION,
                EntryChoice::Item => ADDITEM_ACTION,
            },
            None,
        );
    }
}
