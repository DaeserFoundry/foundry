use adw::Application;
use gtk::{
    gio,
    glib::{self, Object},
};

mod imp;

glib::wrapper! {
    pub struct FoundryWindow(ObjectSubclass<imp::FoundryWindow>)
        @extends    adw::ApplicationWindow, gtk::ApplicationWindow,
                    gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible,
                    gtk::Buildable, gtk::ConstraintTarget, gtk::Native,
                    gtk::Root, gtk::ShortcutManager;
}

impl FoundryWindow {
    /// Custom constructor so we always have the app loaded
    pub fn new(app: &Application) -> Self {
        Object::builder().property("application", app).build()
    }
}
