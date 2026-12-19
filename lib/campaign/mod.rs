mod add;
pub mod dto;
mod get;
mod imp;
mod put;
pub mod system;

use gtk::glib::{self, Object};

use crate::system::TTRPGSystem;

glib::wrapper! {
    pub struct Campaign(ObjectSubclass<imp::Campaign>);
}

// public construction methods
impl Campaign {
    /// Builds a new campaign with nothing in it
    pub fn new(name: impl ToString, system: Option<TTRPGSystem>) -> Self {
        Object::builder()
            .property("name", name.to_string())
            .property("system", system.unwrap_or_default())
            .build()
    }
}

impl Default for Campaign {
    fn default() -> Self {
        Self::new(String::new(), None)
    }
}
