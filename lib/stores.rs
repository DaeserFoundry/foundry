//! Collection of helper functions with ListStores

use gtk::{
    gio::{ListStore, prelude::ListModelExtManual},
    glib::{Object, object::IsA},
};

/// Turns a [ListStore] into a regular [Vec] of the matching type.
/// This is meant to help with serialization
pub fn dump_store<T, D>(store: &ListStore) -> Vec<D>
where
    T: IsA<Object>,
    for<'a> D: From<&'a T>,
{
    store
        .iter::<T>()
        .filter_map(Result::ok)
        .map(|obj| D::from(&obj))
        .collect()
}
