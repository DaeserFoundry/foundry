pub mod addchapter;
pub mod addchara;
pub mod additem;
pub mod addlocation;

use crate::{
    utils::FoundryAction,
    window::{
        FoundryWindow,
        actions::{
            addchapter::AddChapterAction, addchara::AddCharaAction, additem::AddItemAction,
            addlocation::AddLocaAction,
        },
    },
};

/// Store all actions in a convenient array for the window
pub fn mk_actions() -> Vec<Box<dyn FoundryAction<FoundryWindow> + Send + Sync>> {
    vec![
        Box::new(AddCharaAction),
        Box::new(AddLocaAction),
        Box::new(AddChapterAction),
        Box::new(AddItemAction),
    ]
}
