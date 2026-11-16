mod dto;
mod fetch;
mod imp;

use std::{cell::RefCell, rc::Rc};

use adw::subclass::prelude::ObjectSubclassIsExt;
use futures_channel::oneshot;
use gtk::{
    Window, gio,
    glib::{self, Object, object::IsA},
    prelude::GtkWindowExt,
};

use crate::dialogs::mk_campaign::dto::MkCampaignDTO;

glib::wrapper! {
    pub struct MkCampaignDialog(ObjectSubclass<imp::MkCampaignDialog>)
        @extends    gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible,
                    gtk::Buildable, gtk::ConstraintTarget, gtk::Native,
                    gtk::Root, gtk::ShortcutManager;
}

// public dialog API
impl MkCampaignDialog {
    pub fn new(parent: &impl IsA<Window>) -> Self {
        Object::builder()
            .property("transient_for", parent)
            .property("modal", true)
            .build()
    }

    /// custom override for open_async. Sends back dialog infor
    pub async fn run(&self) -> Option<MkCampaignDTO> {
        let (sender, receiver) = oneshot::channel();
        let mv_sender = Rc::new(RefCell::new(Some(sender)));
        // override of close request
        self.connect_close_request(move |dialog| {
            // value check
            // movability hack
            if let Some(s) = mv_sender.borrow_mut().take() {
                let imp = dialog.imp();
                let _ = s.send(Some(MkCampaignDTO::new("", "", "")));
            }
            glib::Propagation::Proceed
        });
        self.present();
        // value callback
        receiver.await.unwrap_or(None)
    }
}
