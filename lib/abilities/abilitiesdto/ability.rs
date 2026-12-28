use gtk::glib;

glib::wrapper! {
    pub struct AbilityDTO(ObjectSubclass<imp::AbilityDTO>);
}

pub mod dto {
    use serde::{Deserialize, Serialize};

    use crate::abilitiesdto::AbilityDTO;

    #[derive(Deserialize, Serialize)]
    pub struct AbilityDTODTO {
        pub name: String,
    }

    impl From<&AbilityDTO> for AbilityDTODTO {
        fn from(value: &AbilityDTO) -> Self {
            AbilityDTODTO { name: value.name() }
        }
    }
}

mod imp {
    use std::cell::RefCell;

    use gtk::{
        glib::{self, Properties},
        prelude::*,
        subclass::prelude::*,
    };

    #[derive(Debug, Default, Properties)]
    #[properties(wrapper_type=super::AbilityDTO)]
    pub struct AbilityDTO {
        #[property(get, set)]
        pub name: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for AbilityDTO {
        const NAME: &'static str = "AbilityDTO";
        type Type = super::AbilityDTO;
    }

    #[glib::derived_properties]
    impl ObjectImpl for AbilityDTO {}
}
