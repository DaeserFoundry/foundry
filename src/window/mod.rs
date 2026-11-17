mod dialogs;
mod imp;

use adw::{Application, subclass::prelude::ObjectSubclassIsExt};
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

    /// Loads default values for the window's widgets
    fn set_defaults(&self) {
        let imp = self.imp();
        imp.pages.set_visible_child_name("main-screen");
        imp.documents.set_visible_child_name("default");
    }
}
