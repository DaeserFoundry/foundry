use gtk::{
    ListItem, SignalListItemFactory,
    glib::{
        Object,
        object::{Cast, CastNone},
    },
    prelude::ListItemExt,
};
use stag::itemsdto::ItemInventoryDTO;

use crate::fragments::lines::ItemLine;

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
    let node = item
        .item()
        .and_downcast::<ItemInventoryDTO>()
        .expect("Should be an ItemInventoryDTO");
    // edit current line
    let row = item
        .child()
        .and_downcast::<ItemLine>()
        .expect("Should be an ItemLine");
    row.set_label(node.name());
    row.set_quantity(node.quantity());
}
