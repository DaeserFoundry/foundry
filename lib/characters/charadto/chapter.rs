use gtk::glib::{self, Object};

use crate::Character;

glib::wrapper! {
    pub struct CharaToChapterDTO(ObjectSubclass<imp::CharaToChapterDTO>);
}

impl From<Character> for CharaToChapterDTO {
    fn from(value: Character) -> Self {
        Object::builder().property("name", value.name()).build()
    }
}

mod imp {
    use std::cell::RefCell;

    use gtk::glib::{self, Properties, prelude::*, subclass::prelude::*};

    #[derive(Debug, Default, Properties)]
    #[properties(wrapper_type=super::CharaToChapterDTO)]
    pub struct CharaToChapterDTO {
        #[property(get, set)]
        pub name: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for CharaToChapterDTO {
        const NAME: &'static str = "CharaToChapterDTO";
        type Type = super::CharaToChapterDTO;
    }

    #[glib::derived_properties]
    impl ObjectImpl for CharaToChapterDTO {}
}
