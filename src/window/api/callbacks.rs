use gtk::{
    ListItem, SingleSelection, TreeExpander,
    glib::{ParamSpec, object::Cast},
    prelude::ListItemExt,
};
use tracing::info;

use crate::window::imp::FoundryWindow;

#[gtk::template_callbacks]
impl FoundryWindow {
    #[template_callback]
    fn docslist_on_notify(&self, _: &ParamSpec, selection: &SingleSelection) {
        if let Some(item) = selection.selected_item() {
            info!("Found a selected item in the TreeList");
            // fetch item and expander status
            let list_item = item
                .downcast_ref::<ListItem>()
                .expect("This should be a ListItem");
            let expander = match list_item.child() {
                None => return, // this is no expanded widget
                Some(value) => value
                    .downcast::<TreeExpander>()
                    .expect("The fuck is this ?"),
            };
            // TODO handle item expansion
            // TODO find out what to do with it
            // TODO notify the form's stack
        }
    }

    // TODO callback for the Stack
    // TODO build forms pages
    // TODO add extra properties on forms
}
