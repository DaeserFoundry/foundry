use adw::subclass::prelude::*;
use gtk::{
    CompositeTemplate,
    glib::{self, subclass::InitializingObject},
};
use tracing::info;

#[derive(CompositeTemplate, Default)]
#[template(resource = "/com/github/daeserfoundry/foundry/window.ui")]
pub struct FoundryWindow {}

// subclassing the window
#[glib::object_subclass]
impl ObjectSubclass for FoundryWindow {
    const NAME: &'static str = "FoundryWindow";
    type Type = super::FoundryWindow;
    type ParentType = adw::ApplicationWindow;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        info!("Loaded FoundryWindow template");
        // TODO load actions
        // TODO load dialogs
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template(); // build the window from template
    }
}

// GObject core trait
impl ObjectImpl for FoundryWindow {
    fn constructed(&self) {
        // call parent first
        self.parent_constructed();
        // inner setup
    }
}

impl WidgetImpl for FoundryWindow {}

// window shared trait
impl WindowImpl for FoundryWindow {
    fn close_request(&self) -> glib::Propagation {
        // TODO save
        self.parent_close_request()
    }
}

impl ApplicationWindowImpl for FoundryWindow {}

impl AdwApplicationWindowImpl for FoundryWindow {}
