use gtk::glib::{self, subclass::prelude::*};

#[derive(Default)]
pub struct Campaign {}

#[glib::object_subclass]
impl ObjectSubclass for Campaign {
    const NAME: &'static str = "Campaign";
    type Type = super::Campaign;
}

impl ObjectImpl for Campaign {}
