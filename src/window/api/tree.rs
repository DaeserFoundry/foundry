use adw::subclass::prelude::ObjectSubclassIsExt;
use gtk::{TreeListRow, gio::prelude::ListModelExtManual, glib::object::CastNone};

use crate::{
    dialogs::choice::EntryChoice,
    window::{FoundryWindow, api::docnode::DocEntry},
};

/// Utility function to find the first category node from uproot.
/// This is recursive, main condition is the root ListStore being reached.
fn crawl_up(current: Option<TreeListRow>) -> Option<DocEntry> {
    match current {
        None => None, // recursion condition
        Some(row) => {
            // check existing row
            if let Some(entry) = row.item().and_downcast::<DocEntry>() {
                if entry.category() == EntryChoice::Category {
                    return Some(entry);
                }
            }
            // check parent row
            let store = row.parent().and_downcast::<TreeListRow>()?.children()?;
            for item in store.iter::<DocEntry>().flatten() {
                if item.category() == EntryChoice::Category {
                    return Some(item);
                }
            }
            // didn't find it in this layer
            crawl_up(row.parent())
        }
    }
}

// tree-related implementation
impl FoundryWindow {
    /// Adds a new document in the current doc liststore.
    /// The insertion shall obey one of these rules:
    /// - if nothing is selected: insert at the top of the tree.
    /// - if something is selected: insert under the nearest category.
    pub fn add_doc(&self, title: impl ToString, catego: EntryChoice) -> DocEntry {
        let node = DocEntry::new(title, catego);
        // placement logic
        if let Some(selected) = self
            .imp()
            .docs_select
            .selected_item()
            .and_downcast::<TreeListRow>()
        {
            if let Some(catego) = crawl_up(Some(selected)) {
                catego.children().append(&node); // found insertion point
                tracing::info!("Slotted new document in category");
                return node; // done with the insertion
            }
        }
        // nothing is selected
        self.project().docs_store().append(&node);
        tracing::info!("Added new document at the root of the store");
        node
    }
}
