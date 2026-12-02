mod imp;

use gtk::glib;

glib::wrapper! {
    pub struct DocRow(ObjectSubclass<imp::DocRow>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Root;
}
