mod dto;
mod imp;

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

    /// custom override for open_async. Sends back dialog info
    pub async fn run(&self) -> Option<MkCampaignDTO> {
        let (sender, receiver) = oneshot::channel();
        // override of close request
        self.connect_close_request(|dialog| {
            // TODO send values
            glib::Propagation::Proceed
        });
        self.present();
        // value callback
        receiver.await.unwrap_or(None)
    }
}
