use adw::{prelude::ActionRowExt, subclass::prelude::ObjectSubclassIsExt};
use gtk::{FileDialog, gio::prelude::FileExt, glib::Variant};
use tracing::info;

use crate::dialogs::MkCampaignDialog;

// action name
pub const FETCH_FOLDER_ACT: &'static str = "dialog.fetchfolder";

// action handler
pub async fn fetch_folder(
    caller_window: MkCampaignDialog,
    _text: String,
    _variant: Option<Variant>,
) {
    // folder fetcher popup
    let dialog = FileDialog::builder()
        .title("Select Project folder")
        .accept_label("Choose")
        .modal(true)
        .build();
    // fetch directory
    if let Ok(folder) = dialog.select_folder_future(Some(&caller_window)).await {
        let path = match folder.path() {
            Some(path) => path,
            None => return, // No use continuing
        };
        info!("Fetched project folder");
        if let Some(path_str) = path.to_str() {
            caller_window.imp().location.set_subtitle(path_str);
            info!("Updated MkCampaignDialog location subtitle");
        }
    }
}
