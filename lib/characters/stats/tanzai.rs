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
    use gtk::{glib, subclass::prelude::*};

    use crate::{
        FoundryResult,
        stats::{StatLogic, StatLogicImpl},
    };

    #[derive(Debug, Default)]
    pub struct TanzaiStatLogic {}

    #[glib::object_subclass]
    impl ObjectSubclass for TanzaiStatLogic {
        const NAME: &'static str = "TanzaiStatLogic";
        type Type = super::TanzaiStatLogic;
        type ParentType = StatLogic;
    }

    impl ObjectImpl for TanzaiStatLogic {}

    impl StatLogicImpl for TanzaiStatLogic {
        fn table(&self) -> Vec<(String, i32)> {
            todo!()
        }

        fn add_pt(&self) -> FoundryResult<()> {
            todo!()
        }
    }
}
