mod imp;

use gtk::glib::{self, Object, object::ObjectExt, subclass::types::ObjectSubclassIsExt};
use stag::Chapter;

glib::wrapper! {
    pub struct ChapterForm(ObjectSubclass<imp::ChapterForm>)
        @extends    gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Root;
}

impl ChapterForm {
    pub fn new(chapter: &Chapter) -> Self {
        Object::builder().property("chapter", chapter).build()
    }

    /// Links properties and widgets together
    fn set_binds(&self) {
        self.chapter()
            .bind_property("title", &self.imp().name_entry.get(), "text")
            .bidirectional()
            .sync_create()
            .build();
    }
}
