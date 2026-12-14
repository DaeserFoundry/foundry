use gtk::glib::{self, Object};

use crate::stats::StatLogic;

glib::wrapper! {
    pub struct TanzaiStatLogic(ObjectSubclass<imp::TanzaiStatLogic>)
        @implements StatLogic;
}

impl Default for TanzaiStatLogic {
    fn default() -> Self {
        Object::builder().build()
    }
}

mod imp {
    use std::collections::HashMap;

    use gtk::{
        glib::{self, Properties},
        subclass::prelude::*,
    };

    use crate::{
        FoundryResult,
        stats::{StatLogic, StatLogicImpl},
    };

    #[derive(Debug, Default, Properties)]
    #[properties(wrapper_type=super::TanzaiStatLogic)]
    pub struct TanzaiStatLogic {
        // TODO stats values
        // TODO specs values
    }

    #[glib::object_subclass]
    impl ObjectSubclass for TanzaiStatLogic {
        const NAME: &'static str = "TanzaiStatLogic";
        type Type = super::TanzaiStatLogic;
        type ParentType = StatLogic;
    }

    #[glib::derived_properties]
    impl ObjectImpl for TanzaiStatLogic {}

    impl StatLogicImpl for TanzaiStatLogic {
        fn stats(&self) -> HashMap<String, i32> {
            HashMap::new()
        }

        fn specs(&self) -> HashMap<String, i32> {
            HashMap::new()
        }

        fn add_pt(&self) -> FoundryResult<()> {
            todo!("Implement Tanzai logic")
        }
    }
}
