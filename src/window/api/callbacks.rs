use gtk::{
    SingleSelection,
    glib::{ParamSpec, object::Cast},
};
use tracing::info;

use crate::{fragments::DocRow, window::imp::FoundryWindow};

#[gtk::template_callbacks]
impl FoundryWindow {
    #[template_callback]
    fn docslist_on_notify(&self, _: &ParamSpec, selection: &SingleSelection) {
        if let Some(item) = selection.selected_item() {
            info!("Found a selected item in the TreeList");
            let docrow = item.downcast::<DocRow>().expect("Should be a DocRow");
            // TODO find out what to do with it
            // TODO notify the form's stack
        }
    }
    // TODO callback for the Stack
    // TODO build forms pages
    // TODO add extra properties on forms
}
