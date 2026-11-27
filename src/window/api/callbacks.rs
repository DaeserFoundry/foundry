use gtk::{
    ListItem, SingleSelection,
    glib::{ParamSpec, object::Cast},
};

use crate::window::imp::FoundryWindow;

#[gtk::template_callbacks]
impl FoundryWindow {
    #[template_callback]
    fn docslist_on_notify(&self, _: &ParamSpec, selection: &SingleSelection) {
        if let Some(item) = selection.selected_item() {
            let list_item = item
                .downcast_ref::<ListItem>()
                .expect("This should be a ListItem");
            // TODO handle item expansion
            // TODO find out what to do with it
            // TODO notify the form's stack
        }
    }

    // TODO callback for the Stack
    // TODO build forms pages
    // TODO add extra properties on forms
}
