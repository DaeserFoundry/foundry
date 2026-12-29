pub mod abilitiesdto;
mod imp;

use gtk::glib;

glib::wrapper! {
    pub struct Ability(ObjectSubclass<imp::Ability>);
}
