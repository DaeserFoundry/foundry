use gtk::{SignalListItemFactory, glib::Object};

/// Defines how items get created in there
pub fn factory_setup(_: &SignalListItemFactory, _: &Object) {}

pub fn factory_bind(_: &SignalListItemFactory, _: &Object) {}
