pub mod addcategory;
pub mod addchapter;
pub mod addchara;
pub mod additem;
pub mod addlocation;
pub mod save;

use crate::{
    utils::FoundryAction,
    window::{
        FoundryWindow,
        actions::{
            addcategory::AddCategoryAction, addchapter::AddChapterAction, addchara::AddCharaAction,
            additem::AddItemAction, addlocation::AddLocaAction, save::SaveAction,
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
        Box::new(AddCategoryAction),
        Box::new(SaveAction),
    ]
}
