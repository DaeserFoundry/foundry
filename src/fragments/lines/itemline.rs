use adw::subclass::prelude::ObjectSubclassIsExt;
use gtk::{
    glib::{self, Object},
    prelude::EditableExt,
};

glib::wrapper! {
    pub struct ItemLine(ObjectSubclass<imp::ItemLine>)
        @extends    gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Root;
}

impl ItemLine {
    pub fn new() -> Self {
        Object::builder().build()
    }

    /// Changes the ItemLine leftmost field text as a label
    pub fn set_label(&self, lbl: impl ToString) {
        self.imp().name.set_text(&lbl.to_string());
    }

    /// Changes the Itemline rightmost entry field as a quantity
    pub fn set_quantity(&self, nb: i32) {
        self.imp().quantity.set_text(&nb.to_string());
    }
}

mod imp {
    use gtk::{
        CompositeTemplate, Entry, SearchEntry,
        glib::{
            self,
            subclass::{InitializingObject, prelude::*},
        },
        subclass::prelude::*,
    };
    use tracing::info;

    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/daeserfoundry/foundry/fragments/lines/itemline.ui")]
    pub struct ItemLine {
        #[template_child]
        pub name: TemplateChild<SearchEntry>,
        #[template_child]
        pub quantity: TemplateChild<Entry>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ItemLine {
        const NAME: &'static str = "ItemLine";
        type Type = super::ItemLine;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            info!("Loaded ItemLine template");
            // load closing action
            klass.install_action("box.delitemline", None, |_line, _, _| {
                // TODO find out how to delete this widget
                // TODO ensure data is passed up
            });
            info!("Loaded closing action");
        }

        fn instance_init(obj: &InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for ItemLine {}

    impl BoxImpl for ItemLine {}

    impl WidgetImpl for ItemLine {}
}
