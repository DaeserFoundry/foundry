mod imp;

use gtk::{gio, glib};

glib::wrapper! {
    pub struct MkCampaignDialog(ObjectSubclass<imp::MkCampaignDialog>)
        @extends    gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible,
                    gtk::Buildable, gtk::ConstraintTarget, gtk::Native,
                    gtk::Root, gtk::ShortcutManager;
}
