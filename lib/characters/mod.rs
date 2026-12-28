pub mod charadto;
mod imp;
pub mod info;
mod items;
pub mod stats;

use gtk::glib::{self, Object, object::Cast};

use crate::{
    info::tanzai::TanzaiCharaMiscInfo, stats::tanzai::TanzaiStatLogic, system::TTRPGSystem,
};

glib::wrapper! {
    pub struct Character(ObjectSubclass<imp::Character>);
}

impl Character {
    pub fn new(name: impl ToString) -> Self {
        Object::builder().property("name", name.to_string()).build()
    }

    /// Changes the currently loaded system-specific info blocks.
    /// This also resets any previously stored value and previously stored data.
    /// Hopefully, this method isn't to be called often.
    pub fn set_system(&self, system: TTRPGSystem) {
        match system {
            TTRPGSystem::Tanzai => {
                self.set_stats(&TanzaiStatLogic::default().upcast());
                self.set_info(&TanzaiCharaMiscInfo::default().upcast());
            } // TODO extra systems later
        }
    }
}

impl Default for Character {
    fn default() -> Self {
        Self::new(String::new())
    }
}
