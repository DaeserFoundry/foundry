use std::cell::RefCell;

use adw::{SplitButton, WindowTitle, subclass::prelude::*};
use gtk::{
    Button, CompositeTemplate, ListView, SignalListItemFactory, SingleSelection, Stack,
    StackSwitcher,
    glib::{self, Properties, prelude::*, subclass::InitializingObject, types::StaticTypeExt},
};
use tracing::info;

use crate::{
    dialogs::{MkCampaignDialog, MkEntryDialog},
    forms::CharaForm,
    fragments::DocRow,
    window::{actions::mk_actions, dialogs::*, project::Project},
};

#[derive(CompositeTemplate, Default, Properties)]
#[template(resource = "/daeserfoundry/foundry/window.ui")]
#[properties(wrapper_type=super::FoundryWindow)]
pub struct FoundryWindow {
    #[template_child]
    pub app_title: TemplateChild<WindowTitle>,
    #[template_child]
    pub pages: TemplateChild<Stack>,
    // buttons references
    #[template_child]
    pub open_btn: TemplateChild<SplitButton>,
    #[template_child]
    pub addentry_btn: TemplateChild<Button>,
    #[template_child]
    pub params_btn: TemplateChild<Button>,
    #[template_child]
    pub undo_btn: TemplateChild<Button>,
    #[template_child]
    pub redo_btn: TemplateChild<Button>,
    // main screen widgets
    #[template_child]
    pub doc_switcher: TemplateChild<StackSwitcher>,
    #[template_child]
    pub documents: TemplateChild<Stack>,
    #[template_child]
    pub entries: TemplateChild<ListView>,
    #[template_child]
    pub docs_select: TemplateChild<SingleSelection>,
    // utilit non-displayed
    #[template_child]
    pub docs_factory: TemplateChild<SignalListItemFactory>,
    // utility properties
    #[property(get, set)]
    pub project: RefCell<Project>,
}

// subclassing the window
#[glib::object_subclass]
impl ObjectSubclass for FoundryWindow {
    const NAME: &'static str = "FoundryWindow";
    type Type = super::FoundryWindow;
    type ParentType = adw::ApplicationWindow;

    // load class generic info and behavior
    fn class_init(klass: &mut Self::Class) {
        // loading form templates
        CharaForm::ensure_type();
        info!("Ensured forms are available");
        // loading fragments
        DocRow::ensure_type();
        info!("Fragments are available");
        // loading dialog templates
        MkCampaignDialog::ensure_type();
        MkEntryDialog::ensure_type();
        info!("Ensured dialog windows are available");
        // window template setup
        klass.bind_template();
        klass.bind_template_callbacks();
        info!("Loaded FoundryWindow template");
        // load actions
        for action in mk_actions() {
            let name = action.name();
            klass.install_action(name, None, move |caller, txt, var| {
                action.handle(caller, txt, var); // load callback
            });
            info!("Installed action {}", name);
        }
        // load dialogs
        klass.install_action_async(MK_CAMP_ACTION, None, mk_campaign_dialog);
        klass.install_action_async(ADDENTRY_ACT, None, addentry);
        info!("Loaded dialogs");
    }

    // init specific instance
    fn instance_init(obj: &InitializingObject<Self>) {
        obj.init_template(); // build the window from template
    }
}

// GObject core trait
#[glib::derived_properties]
impl ObjectImpl for FoundryWindow {
    fn constructed(&self) {
        // call parent first
        self.parent_constructed();
        // inner setup
        let obj = self.obj();
        obj.set_defaults();
        obj.set_behavior();
    }
}

// core widget trait override
impl WidgetImpl for FoundryWindow {}

// window shared trait
impl WindowImpl for FoundryWindow {
    fn close_request(&self) -> glib::Propagation {
        // TODO save
        self.parent_close_request()
    }
}

// window override
impl ApplicationWindowImpl for FoundryWindow {}

// Libadwaita override
impl AdwApplicationWindowImpl for FoundryWindow {}
