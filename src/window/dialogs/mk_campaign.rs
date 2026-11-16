use gtk::{glib::Variant, prelude::GtkWindowExt};

use crate::{dialogs::MkCampaignDialog, window::FoundryWindow};

// constant to avoid multiple changes
pub const MK_CAMP_ACTION: &'static str = "win.mkCampaign";

/// Loads the new campaign dialog window and completes the form
pub async fn mk_campaign_dialog(
    caller_window: FoundryWindow,
    _text: String,
    _variant: Option<Variant>,
) {
    let dialog = MkCampaignDialog::new(&caller_window);
    dialog.present();
    // TODO handle results
    // TODO decision
}
