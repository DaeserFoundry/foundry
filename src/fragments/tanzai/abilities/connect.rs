use gtk::{
    ListItem, SignalListItemFactory,
    glib::{
        Object,
        object::{Cast, CastNone},
        subclass::types::ObjectSubclassIsExt,
    },
    prelude::{EditableExt, ListItemExt},
};
use stag::abilitiesdto::AbilityDTO;

use crate::fragments::lines::AbilityLine;

/// Defines how items get created in there
pub fn factory_setup(_: &SignalListItemFactory, list_item: &Object) {
    let row = AbilityLine::default();
    // link row to item
    list_item
        .downcast_ref::<ListItem>()
        .expect("Should be a ListItem")
        .set_child(Some(&row));
}

/// Defines what happens when we add an item to the list
pub fn factory_bind(_: &SignalListItemFactory, list_item: &Object) {
    let item = list_item
        .downcast_ref::<ListItem>()
        .expect("Should be a ListItem");
    let node = item
        .item()
        .and_downcast::<AbilityDTO>()
        .expect("Should be an AbilityDTO");
    // edit current line
    let row = item
        .child()
        .and_downcast::<AbilityLine>()
        .expect("Should be an AbilityLine");
    row.imp().name.set_text(&node.name());
}
