use gtk::glib::Variant;

use crate::{dialogs::MkEntryDialog, window::FoundryWindow};

// action name
pub const ADDENTRY_ACT: &'static str = "win.addentry";

// action handler
pub async fn addentry(caller: FoundryWindow, _: String, _: Option<Variant>) {
    let dialog = MkEntryDialog::new(&caller);
    if let Some(choice) = dialog.run().await {
        // TODO decide what to do with the choice
        // TODO update project
        // TODO update window
    }
}
