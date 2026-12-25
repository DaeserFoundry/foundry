use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct TanzaiMiscInfo(ObjectSubclass<imp::TanzaiMiscInfo>)
        @extends    gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Root;
}

impl TanzaiMiscInfo {
    pub fn new() -> Self {
        Object::builder().build()
    }
}

mod imp {
    use gtk::{
        CompositeTemplate, DropDown,
        glib::{self, subclass::InitializingObject},
        subclass::prelude::*,
    };
    use tracing::info;

    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/daeserfoundry/foundry/fragments/tanzai/miscinfo.ui")]
    pub struct TanzaiMiscInfo {
        #[template_child]
        pub species: TemplateChild<DropDown>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for TanzaiMiscInfo {
        const NAME: &'static str = "TanzaiMiscInfo";
        type Type = super::TanzaiMiscInfo;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            info!("Loaded TanzaiMiscInfo template");
        }

        fn instance_init(obj: &InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for TanzaiMiscInfo {
        fn constructed(&self) {
            self.parent_constructed();
            // TODO load bindings
        }
    }

    impl BoxImpl for TanzaiMiscInfo {}

    impl WidgetImpl for TanzaiMiscInfo {}
}
