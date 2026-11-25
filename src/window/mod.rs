pub mod actions;
mod dialogs;
mod imp;
pub mod project;

use adw::{Application, subclass::prelude::ObjectSubclassIsExt};
use gtk::{
    gio,
    glib::{self, Object},
};

use crate::constants::{DEFAULT_PAGE, WELCOME_SCREEN};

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

    /// Loads default values for the window's widgets.
    /// This may link or unlink some behavior handlers
    fn set_defaults(&self) {
        let imp = self.imp();
        // simple values
        imp.pages.set_visible_child_name(WELCOME_SCREEN);
        imp.documents.set_visible_child_name(DEFAULT_PAGE);
    }

    /// Changes the current displayed page of the window
    pub fn set_page(&self, name: &str) {
        self.imp().pages.set_visible_child_name(name);
    }
}
