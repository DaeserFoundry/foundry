use gtk::{SpinButton, glib::object::ObjectExt};

/// Checks if the entered text is an integer lower than 0 or equal to it.
/// This will run subchecks functions.
pub fn check_write(btn: &SpinButton, text: &str, _: &mut i32) {
    if text.contains('-') {
        btn.stop_signal_emission_by_name("insert-text");
    }
}
