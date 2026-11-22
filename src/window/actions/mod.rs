use crate::{
    utils::FoundryAction,
    window::{FoundryWindow, actions::addentry::AddEntryAction},
};

mod addentry;

/// Loads all synchronous actions into a convenient vector for loading purposes
pub fn mk_actions() -> Vec<Box<dyn FoundryAction<FoundryWindow>>> {
    vec![Box::new(AddEntryAction)]
}
