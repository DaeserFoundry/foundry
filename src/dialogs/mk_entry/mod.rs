mod choice;
mod imp;

use std::{cell::RefCell, rc::Rc};

use futures_channel::oneshot;
use gtk::{
    Window, gio,
    glib::{self, Object, object::IsA},
    prelude::GtkWindowExt,
};

use crate::dialogs::mk_entry::choice::EntryChoice;

glib::wrapper! {
    pub struct MkEntryDialog(ObjectSubclass<imp::MkEntryDialog>)
        @extends    gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible,
                    gtk::Buildable, gtk::ConstraintTarget, gtk::Native,
                    gtk::Root, gtk::ShortcutManager;
}

impl MkEntryDialog {
    pub fn new(parent: &impl IsA<Window>) -> Self {
        Object::builder()
            .property("transient_for", parent)
            .property("modal", true)
            .build()
    }

    /// Custom override for open_async. Sends back the chosen option.
    pub async fn run(&self) -> Option<EntryChoice> {
        let (sender, receiver) = oneshot::channel();
        let mv_sender = Rc::new(RefCell::new(Some(sender)));
        // override of window behavior
        self.connect_close_request(|dialog| {
            // TODO check if value picked
            // TODO create value transmission utility
            glib::Propagation::Proceed
        });
        self.present();
        // TODO value callback
        receiver.await.unwrap_or(None)
    }
}
