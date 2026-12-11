pub mod tanzai;

use gtk::{
    glib::{
        self,
        object::{Cast, IsA},
    },
    subclass::prelude::*,
};

use crate::FoundryResult;

glib::wrapper! {
    pub struct StatLogic(ObjectSubclass<imp::StatLogic>);
}

/// Derivable trait to handle different TTRPG logics.
pub trait StatLogicImpl: ObjectImpl + ObjectSubclass<Type: IsA<StatLogic>> {
    /// Shows the inner table for this StatLogic.
    /// Some implementors may trim the table down depending of needs.
    fn table(&self) -> Vec<(String, i32)>;

    /// Adds a point to a givn stat in that StatLogic implementor.
    /// This may fail due to one or more of the following list:
    /// - the stat doesn't exist
    /// - the stat can't be augmented numerically
    /// - the stat can't be augmented due to rules reason
    fn add_pt(&self) -> FoundryResult<()>;
}

// ensuring function dispatch in GLib table
unsafe impl<T: StatLogicImpl> IsSubclassable<T> for StatLogic {
    fn class_init(class: &mut glib::Class<Self>) {
        Self::parent_class_init::<T>(class);
        let klass = class.as_mut();
        // add functer table
        klass.table = |obj| {
            let this = unsafe { obj.unsafe_cast_ref::<T::Type>().imp() };
            this.table()
        };
        klass.add_pt = |obj| {
            let this = unsafe { obj.unsafe_cast_ref::<T::Type>().imp() };
            this.add_pt()
        };
    }
}

mod imp {
    use std::ops::Deref;

    use gtk::{
        glib::{self, Class, Object, object::ObjectClass},
        subclass::prelude::*,
    };

    use crate::FoundryResult;

    #[repr(C)]
    pub struct StatLogicClass {
        pub parent: ObjectClass,
        pub table: fn(&super::StatLogic) -> Vec<(String, i32)>,
        pub add_pt: fn(&super::StatLogic) -> FoundryResult<()>,
    }

    unsafe impl ClassStruct for StatLogicClass {
        type Type = StatLogic;
    }

    impl Deref for StatLogicClass {
        type Target = Class<Object>;
        fn deref(&self) -> &Self::Target {
            unsafe { &*(self as *const _ as *const Self::Target) }
        }
    }

    #[derive(Debug, Default)]
    pub struct StatLogic;

    #[glib::object_subclass]
    impl ObjectSubclass for StatLogic {
        const NAME: &'static str = "StatLogic";
        type Type = super::StatLogic;
        type Class = StatLogicClass;

        fn class_init(klass: &mut Self::Class) {
            klass.table = |_| unimplemented!("StatLogic is abstract");
            klass.add_pt = |_| unimplemented!("StatLogic is abstract");
        }
    }

    impl ObjectImpl for StatLogic {}
}
