use gtk::glib::Variant;

use crate::window::FoundryWindow;

// async action name
pub const SAVE_ACT_NAME: &'static str = "win.save";

// action handler
pub async fn save_campaign_dialog(
    caller_window: FoundryWindow,
    _text: String,
    _variant: Option<Variant>,
) {
    // TODO project logic
    // TODO swap window property
}
