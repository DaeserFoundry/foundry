mod tanzai;

use gtk::{glib, subclass::prelude::*};

use crate::FoundryResult;

glib::wrapper! {
    pub struct StatLogic(ObjectSubclass<imp::StatLogic>);
}

/// Derivable trait to handle different TTRPG logics.
/// Provided function implementations are fallbacks that may panic, please
/// implement them yourself if you're subclassing this.
pub trait StatLogicImpl: ObjectImpl {
    /// Shows the inner table for this StatLogic.
    /// Some implementors may trim the table down depending of needs.
    fn table(&self) -> Vec<(String, i32)> {
        panic!("This is abstract !");
    }

    /// Adds a point to a givn stat in that StatLogic implementor.
    /// This may fail due to one or more of the following list:
    /// - the stat doesn't exist
    /// - the stat can't be augmented numerically
    /// - the stat can't be augmented due to rules reason
    fn add_pt(&self) -> FoundryResult<()> {
        panic!("This is abstract !");
    }
}

mod imp {
    use gtk::{glib, subclass::prelude::*};

    #[derive(Debug, Default)]
    pub struct StatLogic;

    #[glib::object_subclass]
    impl ObjectSubclass for StatLogic {
        const NAME: &'static str = "StatLogic";
        type Type = super::StatLogic;
    }

    impl ObjectImpl for StatLogic {}
}
