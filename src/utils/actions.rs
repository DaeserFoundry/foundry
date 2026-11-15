use gtk::glib::Variant;

/// Encapsulation trait for synchronous actions.
pub trait FoundryAction {
    /// The caller's object type
    type InnerCallerType;

    /// The action's name. Please keep the ENTIRE name in there.
    fn name(&self) -> &'static str;

    /// Activation handler for the [FoundryAction].
    /// Keep this as atomic as possible.
    fn handle_activate(
        &self,
        caller_obj: &Self::InnerCallerType,
        text: &str,
        variant: Option<Variant>,
    );
}
