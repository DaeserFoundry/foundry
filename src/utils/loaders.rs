use gtk::{
    CssProvider, STYLE_PROVIDER_PRIORITY_APPLICATION, gdk::Display,
    style_context_add_provider_for_display,
};

/// Loads all CSS stylesheets from pkgdatadir.
/// If it fails, crashes the whole app.
pub fn load_css() {
    let provider = CssProvider::new();
    provider.load_from_resource("/com/github/daeserfoundry/foundry/main.css");
    // insert data into the app provider
    style_context_add_provider_for_display(
        &Display::default().expect("Could not get access to a display"),
        &provider,
        STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}
