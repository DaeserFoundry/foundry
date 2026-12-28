use gtk::glib;

glib::wrapper! {
    pub struct AbilityDTO(ObjectSubclass<imp::AbilityDTO>);
}

pub mod dto {
    use serde::{Deserialize, Serialize};

    #[derive(Deserialize, Serialize)]
    pub struct AbilityDTODTO {}
}

mod imp {
    use gtk::{
        glib::{self, Properties},
        subclass::prelude::*,
    };

    #[derive(Debug, Default, Properties)]
    #[properties(wrapper_type=super::AbilityDTO)]
    pub struct AbilityDTO {}

    #[glib::object_subclass]
    impl ObjectSubclass for AbilityDTO {
        const NAME: &'static str = "AbilityDTO";
        type Type = super::AbilityDTO;
    }

    #[glib::derived_properties]
    impl ObjectImpl for AbilityDTO {}
}
