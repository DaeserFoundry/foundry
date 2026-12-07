use gtk::glib::{self, Object};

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
}

mod imp {
    use gtk::{
        CompositeTemplate, TextView,
        glib::{self, subclass::InitializingObject},
        subclass::prelude::*,
    };
    use tracing::info;

    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/daeserfoundry/foundry/fragments/backstoryblock.ui")]
    pub struct BackstoryBlock {
        #[template_child]
        pub story: TemplateChild<TextView>,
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

    impl ObjectImpl for BackstoryBlock {}

    impl BoxImpl for BackstoryBlock {}

    impl WidgetImpl for BackstoryBlock {}
}
