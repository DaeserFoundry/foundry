use gtk::{ListItem, SignalListItemFactory, TreeExpander, TreeListRow, glib::Object, prelude::*};

pub fn factory_setup(_: &SignalListItemFactory, list_item: &Object) {
    let expander = TreeExpander::new();
    list_item
        .downcast_ref::<ListItem>()
        .expect("Needs to be a ListItem")
        .set_child(Some(&expander));
}

pub fn factory_bind(_: &SignalListItemFactory, item: &Object) {
    let list_item = item
        .downcast_ref::<ListItem>()
        .expect("Needs to be a ListItem");
    // fetch item and expander
    let row = match list_item.item() {
        Some(val) => match val.downcast::<TreeListRow>() {
            Ok(obj) => obj,
            _ => return,
        },
        _ => return, // silent planting
    };
    let expander = list_item
        .child()
        .expect("TreeExpander should be here")
        .downcast::<TreeExpander>()
        .expect("Should be a TreeExpander");
    // update expander
    expander.set_list_row(Some(&row));
}

pub fn factory_unbind(_: &SignalListItemFactory, item: &Object) {
    let expander = item
        .downcast_ref::<ListItem>()
        .expect("Needs to be a ListItem")
        .child()
        .expect("Should be something")
        .downcast::<TreeExpander>()
        .expect("Should be a TreeExpander");
    expander.set_list_row(None);
}
