use gtk::glib;

glib::wrapper! {
    pub struct TanzaiStatLogic(ObjectSubclass<imp::TanzaiStatLogic>);
}

mod imp {
    use gtk::{glib, subclass::prelude::*};

    #[derive(Debug, Default)]
    pub struct TanzaiStatLogic;

    #[glib::object_subclass]
    impl ObjectSubclass for TanzaiStatLogic {
        const NAME: &'static str = "";
        type Type = super::TanzaiStatLogic;
    }

    impl ObjectImpl for TanzaiStatLogic {}
}
