use gtk::glib;

// Custom GObject tree for our ListView
glib::wrapper! {
    pub struct DocEntry(ObjectSubclass<imp::DocEntry>);
}

mod imp {
    use std::cell::RefCell;

    use gtk::{
        gio::ListStore,
        glib::{self, Properties, prelude::*, subclass::prelude::*},
    };

    #[derive(Properties)]
    #[properties(wrapper_type=super::DocEntry)]
    pub struct DocEntry {
        #[property(get, set)]
        pub label: RefCell<String>,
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
                children: RefCell::new(ListStore::new::<super::DocEntry>()),
            }
        }
    }
}
