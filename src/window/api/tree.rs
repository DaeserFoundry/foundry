use adw::subclass::prelude::ObjectSubclassIsExt;
use gtk::{TreeListRow, glib::object::CastNone};

use crate::{
    dialogs::choice::EntryChoice,
    window::{FoundryWindow, api::docnode::DocEntry},
};

/// Utility function to find the first category node from uproot.
/// This is recursive, main condition is the root ListStore being reached.
fn crawl_up() -> Option<i32> {
    todo!()
}

// tree-related implementation
impl FoundryWindow {
    /// Adds a new document in the current doc liststore.
    /// The insertion shall obey one of these rules:
    /// - if nothing is selected: insert at the top of the tree.
    /// - if something is selected: insert under the nearest category.
    pub fn add_doc(&self, title: impl ToString, category: EntryChoice) {
        let node = DocEntry::new(title, category);
        // placement logic
        if let Some(selected) = self
            .imp()
            .docs_select
            .selected_item()
            .and_downcast::<TreeListRow>()
        {
            let catego = crawl_up();
            return; // done with the insertion
        }
        // nothing is selected
        self.project().docs_store().append(&node);
    }
}
