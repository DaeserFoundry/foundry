use gtk::glib::{self, Object};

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
}

mod imp {
    use std::cell::RefCell;

    use gtk::glib::{self, Properties, prelude::*, subclass::prelude::*};
    use stag::Campaign;

    #[derive(Default, Properties)]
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
        pub selection: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Project {
        const NAME: &'static str = "Project";
        type Type = super::Project;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Project {}
}
