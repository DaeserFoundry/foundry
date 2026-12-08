use gtk::{
    ListItem, SignalListItemFactory,
    glib::{Object, object::Cast},
    prelude::ListItemExt,
};

use crate::fragments::ItemLine;

pub fn factory_setup(_: &SignalListItemFactory, list_item: &Object) {
    let row = ItemLine::new();
    // link everything together
    list_item
        .downcast_ref::<ListItem>()
        .expect("Should be a ListItem")
        .set_child(Some(&row));
}

pub fn factory_bind(_: &SignalListItemFactory, list_item: &Object) {
    let item = list_item
        .downcast_ref::<ListItem>()
        .expect("Should be a ListItem");
    // TODO fetch model info
    // TODO edot current ListItem
}
