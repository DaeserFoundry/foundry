use gtk::{SpinButton, glib::object::ObjectExt};

/// Checks if the inserted text is or is not an integer.
/// This is meant to prevent some joking people to mess with values.
pub fn check_isint(btn: &SpinButton, text: &str, _: &mut i32) {
    // TODO check for integer
    // TODO truncate integer
}

/// Checks if the entered text is an integer lower than 0 or equal to it.
/// This will run subchecks functions.
pub fn check_write(btn: &SpinButton, text: &str, int: &mut i32) {
    check_isint(btn, text, int);
    if text.contains('-') {
        btn.stop_signal_emission_by_name("insert-text");
    }
}
