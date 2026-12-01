use gtk::{
    Label, ListItem, SignalListItemFactory,
    glib::{
        Object,
        object::{Cast, CastNone},
    },
    prelude::ListItemExt,
};

pub fn factory_setup(_: &SignalListItemFactory, list_item: &Object) {
    let lbl = Label::new(None);
    // fetch ListItem info
    list_item
        .downcast_ref::<ListItem>()
        .expect("Should be ListItem")
        .set_child(Some(&lbl));
}

pub fn factory_bind(_: &SignalListItemFactory, list_item: &Object) {
    tracing::info!("bind");
    // extract node model
    let item = list_item.downcast_ref::<ListItem>().unwrap();
    let lbl = item.child().and_downcast::<Label>().unwrap();
    lbl.set_label("TODO");
}

pub fn factory_unbind(_: &SignalListItemFactory, list_item: &Object) {}
