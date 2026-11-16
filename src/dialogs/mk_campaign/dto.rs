use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct MkCampaignDTO(ObjectSubclass<imp::MkCampaignDTO>);
}

impl MkCampaignDTO {
    pub fn new(name: impl ToString, system: impl ToString, path: impl ToString) -> Self {
        Object::builder()
            .property("name", name.to_string())
            .property("path", path.to_string())
            .property("system", system.to_string())
            .build()
    }
}

// implementation
mod imp {
    use std::cell::OnceCell;

    use gtk::glib::{self, Properties, prelude::*, subclass::prelude::*};

    #[derive(Default, Properties)]
    #[properties(wrapper_type=super::MkCampaignDTO)]
    pub struct MkCampaignDTO {
        #[property(get, set)]
        pub name: OnceCell<String>,
        #[property(get, set)]
        pub path: OnceCell<String>,
        #[property(get, set)]
        pub system: OnceCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for MkCampaignDTO {
        const NAME: &'static str = "MkCampaignDTO";
        type Type = super::MkCampaignDTO;
    }

    #[glib::derived_properties]
    impl ObjectImpl for MkCampaignDTO {}
}
