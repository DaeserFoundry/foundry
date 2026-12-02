use gtk::{
    Label, ListItem, SignalListItemFactory, TreeExpander, TreeListRow,
    glib::{
        Object,
        object::{Cast, CastNone},
    },
    prelude::ListItemExt,
};

use crate::{fragments::DocRow, window::api::docnode::DocEntry};

// is triggered when the seletcion model is created
pub fn factory_setup(_: &SignalListItemFactory, list_item: &Object) {
    let expander = DocRow::default();
    // adding to the ListItem
    list_item
        .downcast_ref::<ListItem>()
        .expect("Needs to be a ListItem")
        .set_child(Some(&expander));
}

// is triggered when when a new element is added to the underlying ListStore
pub fn factory_bind(_: &SignalListItemFactory, list_item: &Object) {
    let item = list_item
        .downcast_ref::<ListItem>()
        .expect("Should be a ListItem");
    // fetch model information
    let node = item
        .item()
        .and_downcast::<TreeListRow>()
        .expect("Should be a TreeListRow")
        .item()
        .and_downcast::<DocEntry>()
        .expect("Should be a DocEntry");
    // edit current ListItem
    item.child()
        .and_downcast_ref::<DocRow>()
        .expect("There should be a DocRow")
        .set_name(node.label());
}
