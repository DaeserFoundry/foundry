use gtk::glib::Variant;
use tracing::info;

use crate::{constants::MAIN_SCREEN, dialogs::MkCampaignDialog, window::FoundryWindow};

// constant to avoid multiple changes
pub const MK_CAMP_ACTION: &'static str = "win.mkCampaign";

/// Loads the new campaign dialog window and completes the form
pub async fn mk_campaign_dialog(
    caller_window: FoundryWindow,
    _text: String,
    _variant: Option<Variant>,
) {
    let dialog = MkCampaignDialog::new(&caller_window);
    if let Some(dto) = dialog.run().await {
        info!("Fetched DTO info");
        caller_window.set_project(&dto.into());
        caller_window.set_page(MAIN_SCREEN);
        info!("Loaded Project info");
    }
}
