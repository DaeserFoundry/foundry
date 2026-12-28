use gtk::glib::{self, Object};

glib::wrapper! {
    pub struct AbilityLine(ObjectSubclass<imp::AbilityLine>)
        @extends    gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Root;
}

impl Default for AbilityLine {
    fn default() -> Self {
        Object::new()
    }
}

mod imp {
    use gtk::{
        CompositeTemplate, Label, SearchEntry,
        glib::{self, subclass::InitializingObject},
        subclass::prelude::*,
    };
    use tracing::info;

    #[derive(CompositeTemplate, Default)]
    #[template(resource = "/daeserfoundry/foundry/fragments/lines/abilityline.ui")]
    pub struct AbilityLine {
        #[template_child]
        pub name: TemplateChild<SearchEntry>,
        #[template_child]
        pub description: TemplateChild<Label>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for AbilityLine {
        const NAME: &'static str = "AbilityLine";
        type Type = super::AbilityLine;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            info!("Loaded AbilityLine template");
        }

        fn instance_init(obj: &InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for AbilityLine {}

    impl BoxImpl for AbilityLine {}

    impl WidgetImpl for AbilityLine {}
}
