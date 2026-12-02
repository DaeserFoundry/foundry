pub(crate) mod constants;
pub(crate) mod dialogs;
pub(crate) mod forms;
pub(crate) mod fragments;
pub(crate) mod utils;
pub(crate) mod window;

use adw::Application;
use gtk::{
    gio::{
        Resource,
        prelude::{ApplicationExt, ApplicationExtManual},
        resources_register,
    },
    glib,
    prelude::GtkWindowExt,
};
use tracing::info;

use crate::{
    utils::{app_id, load_css, resources_file},
    window::FoundryWindow,
};

fn main() -> glib::ExitCode {
    // logs setup and loader hooks
    tracing_subscriber::fmt().init();
    info!("Setting up logs");

    // building app
    let res = Resource::load(resources_file()).expect("Could not load resource");
    resources_register(&res);
    let app = Application::builder().application_id(app_id()).build();

    // startup watchdog
    app.connect_startup(|_| {
        info!("startup");
        load_css();
        info!("Loaded CSS");
    });

    // activation watchdog
    app.connect_activate(|app| {
        info!("activate");
        let window = FoundryWindow::new(app);
        info!("Loaded main window");
        window.present();
    });

    // launch app
    app.run()
}
