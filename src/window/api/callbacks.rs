use gtk::{SingleSelection, glib::ParamSpec};
use tracing::info;

use crate::window::imp::FoundryWindow;

#[gtk::template_callbacks]
impl FoundryWindow {
    #[template_callback]
    fn docslist_on_notify(&self, _: &ParamSpec, selection: &SingleSelection) {
        if let Some(_) = selection.selected_item() {
            info!("Found a selected item in the TreeList");
            // fetch item and expander status
            // TODO find out what to do with it
            // TODO notify the form's stack
        }
    }
    // TODO callback for the Stack
    // TODO build forms pages
    // TODO add extra properties on forms
}
