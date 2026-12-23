use gtk::{
    glib::{self, Object, object::ObjectExt, subclass::types::ObjectSubclassIsExt},
    prelude::TextViewExt,
};
use tracing::info;

glib::wrapper! {
    pub struct BackstoryBlock(ObjectSubclass<imp::BackstoryBlock>)
        @extends    gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Root;
}

impl BackstoryBlock {
    pub fn new() -> Self {
        Object::builder().build()
    }

    /// Loads all binds between widgets and properties.
    fn set_binds(&self) {
        self.bind_property("story", &self.imp().editor.buffer(), "text")
            .bidirectional()
            .build();
        info!("Loaded all binds for BackstoryBlock");
    }
}

mod imp {
    use std::cell::RefCell;

    use gtk::{
        CompositeTemplate, TextView,
        glib::{self, Properties, subclass::InitializingObject},
        prelude::*,
        subclass::prelude::*,
    };
    use tracing::info;

    #[derive(CompositeTemplate, Default, Properties)]
    #[template(resource = "/daeserfoundry/foundry/fragments/backstoryblock.ui")]
    #[properties(wrapper_type=super::BackstoryBlock)]
    pub struct BackstoryBlock {
        #[template_child]
        pub editor: TemplateChild<TextView>,
        #[property(get, set)]
        pub story: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for BackstoryBlock {
        const NAME: &'static str = "BackstoryBlock";
        type Type = super::BackstoryBlock;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            info!("Loaded BackstoryBlock template");
        }

        fn instance_init(obj: &InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for BackstoryBlock {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().set_binds();
        }
    }

    impl BoxImpl for BackstoryBlock {}

    impl WidgetImpl for BackstoryBlock {}
}
