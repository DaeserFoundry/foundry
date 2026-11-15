mod imp;
mod dialogs;

use adw::Application;
use gtk::{
    gio,
    glib::{self, Object},
};

// main window public struct
glib::wrapper! {
    pub struct FoundryWindow(ObjectSubclass<imp::FoundryWindow>)
        @extends    adw::ApplicationWindow, gtk::ApplicationWindow,
                    gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible,
                    gtk::Buildable, gtk::ConstraintTarget, gtk::Native,
                    gtk::Root, gtk::ShortcutManager;
}

// exposed window API
impl FoundryWindow {
    /// Custom constructor so we always have the app loaded
    pub fn new(app: &Application) -> Self {
        Object::builder().property("application", app).build()
    }
}
