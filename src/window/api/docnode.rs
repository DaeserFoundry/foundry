use gtk::glib::{self, Object};

use crate::dialogs::choice::EntryChoice;

// Custom GObject tree for our ListView
glib::wrapper! {
    pub struct DocEntry(ObjectSubclass<imp::DocEntry>);
}

impl DocEntry {
    pub fn new(label: impl ToString, category: EntryChoice) -> Self {
        Object::builder()
            .property("label", label.to_string())
            .property("category", category)
            .build()
    }
}

mod imp {
    use std::cell::RefCell;

    use gtk::{
        gio::ListStore,
        glib::{self, Properties, prelude::*, subclass::prelude::*},
    };

    use crate::dialogs::choice::EntryChoice;

    #[derive(Properties)]
    #[properties(wrapper_type=super::DocEntry)]
    pub struct DocEntry {
        #[property(get, set)]
        pub label: RefCell<String>,
        #[property(get, set, builder(EntryChoice::default()))]
        pub category: RefCell<EntryChoice>,
        #[property(get, set)]
        pub children: RefCell<ListStore>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for DocEntry {
        const NAME: &'static str = "DocEntry";
        type Type = super::DocEntry;
    }

    #[glib::derived_properties]
    impl ObjectImpl for DocEntry {}

    impl Default for DocEntry {
        fn default() -> Self {
            Self {
                label: RefCell::new(String::new()),
                category: RefCell::new(EntryChoice::default()),
                children: RefCell::new(ListStore::new::<super::DocEntry>()),
            }
        }
    }
}
