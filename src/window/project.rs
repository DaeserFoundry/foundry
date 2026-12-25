use gtk::glib::{self, Object};

use crate::{dialogs::choice::EntryChoice, window::api::docnode::DocEntry};

glib::wrapper! {
    pub struct Project(ObjectSubclass<imp::Project>);
}

// manual default because GObject
impl Default for Project {
    fn default() -> Self {
        Object::builder().build()
    }
}

impl Project {
    /// Increment the number of created unnamed documents in this project.
    pub fn get_ct(&self) -> i32 {
        let val = self.unnamed_ct();
        self.set_unnamed_ct(val + 1);
        val
    }

    /// Prefill default values in the project's ListStore. This includes:
    /// - basic categories
    fn prefill(&self) {
        self.docs_store()
            .append(&DocEntry::new("Characters", EntryChoice::Category));
        // TODO extra categories
    }

    /// Gets the complete path of the project file.
    pub fn filepath(&self) -> String {
        format!("{}/{}.fdry", self.path(), self.name())
    }
}

mod imp {
    use std::cell::RefCell;

    use gtk::{
        gio::ListStore,
        glib::{self, Properties, prelude::*, subclass::prelude::*},
    };
    use stag::Campaign;

    use crate::window::api::docnode::DocEntry;

    #[derive(Properties)]
    #[properties(wrapper_type=super::Project)]
    pub struct Project {
        #[property(get, set)]
        pub campaign: RefCell<Campaign>,
        #[property(get, set)]
        pub path: RefCell<String>,
        #[property(get, set)]
        pub name: RefCell<String>,
        // utility properties
        #[property(get, set)]
        pub unnamed_ct: RefCell<i32>,
        #[property(get, set)]
        pub docs_store: RefCell<ListStore>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Project {
        const NAME: &'static str = "Project";
        type Type = super::Project;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Project {
        fn constructed(&self) {
            self.parent_constructed();
            // setup
            self.obj().prefill();
        }
    }

    impl Default for Project {
        fn default() -> Self {
            Self {
                campaign: RefCell::new(Campaign::default()),
                path: RefCell::new(String::new()),
                name: RefCell::new(String::new()),
                unnamed_ct: RefCell::new(0),
                docs_store: RefCell::new(ListStore::new::<DocEntry>()),
            }
        }
    }
}
