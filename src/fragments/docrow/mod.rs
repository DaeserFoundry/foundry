mod imp;

use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct DocRow(ObjectSubclass<imp::DocRow>)
        @extends    gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Root;
}

impl DocRow {
    /// Creates a new custom ListRow with the name as label value.
    pub fn new(name: impl ToString) -> Self {
        Object::builder().property("name", name.to_string()).build()
    }
}

impl Default for DocRow {
    fn default() -> Self {
        Self::new(String::default())
    }
}
