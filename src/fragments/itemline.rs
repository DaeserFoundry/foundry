use gtk::glib::{self, Object};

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
}

mod imp {
    use gtk::{
        CompositeTemplate,
        glib::{
            self,
            subclass::{InitializingObject, prelude::*},
        },
        subclass::prelude::*,
    };
    use tracing::info;

    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/daeserfoundry/foundry/fragments/itemline.ui")]
    pub struct ItemLine {
        // TODO add labelling info
        // TODO quantity button info
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ItemLine {
        const NAME: &'static str = "ItemLine";
        type Type = super::ItemLine;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            info!("Loaded ItemLine template");
        }

        fn instance_init(obj: &InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for ItemLine {}

    impl BoxImpl for ItemLine {}

    impl WidgetImpl for ItemLine {}
}
