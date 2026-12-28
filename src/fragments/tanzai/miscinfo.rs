use gtk::{
    StringList,
    glib::{self, Object, object::ObjectExt, subclass::types::ObjectSubclassIsExt},
};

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

    /// Preloads values into the matching widgets
    fn prefill(&self) {
        self.imp().species.set_model(Some(&StringList::new(&[
            "(None)",
            "Tartempion",
            "Faerie",
            "Test2",
        ])));
    }

    /// Links components together
    fn set_binds(&self) {
        self.info()
            .bind_property("specie", &self.imp().species.get(), "selected")
            .bidirectional()
            .sync_create()
            .build();
    }
}

mod imp {
    use std::cell::RefCell;

    use gtk::{
        CompositeTemplate, DropDown,
        glib::{self, Properties, subclass::InitializingObject},
        prelude::*,
        subclass::prelude::*,
    };
    use stag::info::tanzai::TanzaiCharaMiscInfo;
    use tracing::info;

    #[derive(CompositeTemplate, Default, Properties)]
    #[template(resource = "/daeserfoundry/foundry/fragments/tanzai/miscinfo.ui")]
    #[properties(wrapper_type=super::TanzaiMiscInfo)]
    pub struct TanzaiMiscInfo {
        #[template_child]
        pub species: TemplateChild<DropDown>,
        // utility properties
        #[property(get, set)]
        pub info: RefCell<TanzaiCharaMiscInfo>,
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

    #[glib::derived_properties]
    impl ObjectImpl for TanzaiMiscInfo {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().prefill();
            self.obj().connect_info_notify(|obj| obj.set_binds());
        }
    }

    impl BoxImpl for TanzaiMiscInfo {}

    impl WidgetImpl for TanzaiMiscInfo {}
}
