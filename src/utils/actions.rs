use gtk::glib::Variant;

/// Encapsulation trait for synchronous actions.
pub trait FoundryAction<T> {
    /// The action's name. Please keep the ENTIRE name in there.
    fn name(&self) -> &'static str;

    /// Activation handler for the [FoundryAction].
    /// Keep this as atomic as possible.
    fn handle(&self, caller: &T, txt: &str, var: Option<&Variant>);
}
