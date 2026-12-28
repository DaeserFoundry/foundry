use gtk::glib::{self, Object};

use crate::info::MiscInfo;

glib::wrapper! {
    pub struct TanzaiCharaMiscInfo(ObjectSubclass<imp::TanzaiCharaMiscInfo>)
        @implements MiscInfo;
}

impl Default for TanzaiCharaMiscInfo {
    fn default() -> Self {
        Object::builder().build()
    }
}

mod imp {
    use std::cell::RefCell;

    use gtk::{
        glib::{self, Properties},
        prelude::*,
        subclass::prelude::*,
    };

    use crate::info::{
        MiscInfo, MiscInfoImpl, dto::CharaInfoDTO, tanzai::dto::TanzaiCharaMiscInfoDTO,
    };

    #[derive(Debug, Default, Properties)]
    #[properties(wrapper_type=super::TanzaiCharaMiscInfo)]
    pub struct TanzaiCharaMiscInfo {
        #[property(get, set)]
        pub specie: RefCell<u32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for TanzaiCharaMiscInfo {
        const NAME: &'static str = "TanzaiCharaMiscInfo";
        type Type = super::TanzaiCharaMiscInfo;
        type ParentType = MiscInfo;
    }

    #[glib::derived_properties]
    impl ObjectImpl for TanzaiCharaMiscInfo {}

    impl MiscInfoImpl for TanzaiCharaMiscInfo {
        fn export(&self) -> CharaInfoDTO {
            CharaInfoDTO::Tanzai(TanzaiCharaMiscInfoDTO {
                specie: self.obj().specie(),
            })
        }
    }
}

pub mod dto {
    use serde::{Deserialize, Serialize};

    #[derive(Deserialize, Serialize)]
    pub struct TanzaiCharaMiscInfoDTO {
        pub specie: u32,
    }
}
