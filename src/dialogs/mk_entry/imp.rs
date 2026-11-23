use adw::{ToggleGroup, subclass::prelude::*};
use gtk::{
    CompositeTemplate,
    glib::{self, object::Cast, subclass::InitializingObject},
    prelude::{GtkWindowExt, WidgetExt},
};
use tracing::info;

#[derive(CompositeTemplate, Default)]
#[template(resource = "/com/github/daeserfoundry/foundry/mkEntry.ui")]
pub struct MkEntryDialog {
    #[template_child]
    pub category: TemplateChild<ToggleGroup>,
}

#[glib::object_subclass]
impl ObjectSubclass for MkEntryDialog {
    const NAME: &'static str = "MkEntryDialog";
    type Type = super::MkEntryDialog;
    type ParentType = gtk::Window;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        info!("Loaded MkEntryDialog template");
        // TODO load actions
    }

    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template(); // load templte data
    }
}

// GObject logic and overrides
impl ObjectImpl for MkEntryDialog {
    fn constructed(&self) {
        // attributes setup
        self.parent_constructed();
        self.category.set_active_name(None);
        // link click to closing window
        self.category.connect_active_name_notify(move |toggle| {
            if let Some(root) = toggle.root() {
                if let Ok(win) = root.downcast::<super::MkEntryDialog>() {
                    win.close(); // closing window
                }
            }
        });
    }
}

// any widget overrides
impl WidgetImpl for MkEntryDialog {}

// window overrides
impl WindowImpl for MkEntryDialog {}
