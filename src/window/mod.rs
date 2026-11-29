pub mod actions;
mod api;
mod dialogs;
mod imp;
pub mod project;

use adw::{Application, subclass::prelude::ObjectSubclassIsExt};
use gtk::{
    TreeListModel,
    gio::{self, ListModel},
    glib::{self, Object, object::Cast},
};

use crate::{
    constants::{DEFAULT_PAGE, WELCOME_SCREEN},
    dialogs::choice::EntryChoice,
    window::api::{
        connect::{factory_bind, factory_setup, factory_unbind},
        tree::DocEntry,
    },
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

    /// Loads default values for the window's widgets.
    /// This may link or unlink some behavior handlers
    fn set_defaults(&self) {
        let imp = self.imp();
        // simple values
        imp.pages.set_visible_child_name(WELCOME_SCREEN);
        imp.documents.set_visible_child_name(DEFAULT_PAGE);
        // TODO adding the TreeListModel
        imp.docs_select.set_model(Some(&TreeListModel::new(
            self.project().docs_store(),
            false, // passthru
            false, // autoexpand
            |obj| {
                let node = obj
                    .downcast_ref::<DocEntry>()
                    .expect("Should be a DocEntry");
                // turn these into a usable ListModel
                Some(node.children().clone().upcast::<ListModel>())
            },
        )));
    }

    /// Loads default behavior for every subwidget
    fn set_behavior(&self) {
        let imp = self.imp();
        // ListView factory
        imp.docs_factory.connect_setup(factory_setup);
        imp.docs_factory.connect_bind(factory_bind);
        imp.docs_factory.connect_unbind(factory_unbind);
    }

    /// Changes the current displayed page of the window
    pub fn set_page(&self, name: &str) {
        self.imp().pages.set_visible_child_name(name);
    }

    /// Adds a new document to the current project list.
    /// Document structure is not set in stone to facilitate organisation,
    /// so document insertion will follow one of two rules:
    /// - If no category is currently selected
    /// - If a category is currently selected
    pub fn add_doc(&self, title: impl ToString, category: EntryChoice) {
        let node = DocEntry::new(title, category);
        // TODO find out what insetion rules we use
    }
}
