pub mod tanzai;

use std::collections::HashMap;

use gtk::{
    glib::{
        self, Object,
        object::{Cast, IsA, ObjectExt},
    },
    subclass::prelude::*,
};

use crate::FoundryResult;

glib::wrapper! {
    pub struct StatLogic(ObjectSubclass<imp::StatLogic>);
}

impl Default for StatLogic {
    fn default() -> Self {
        Object::builder().build()
    }
}

/// Export trait to expose outward methods. Mirror of [StatLogicImpl]'s functions.
pub trait StatLogicExt: IsA<StatLogic> {
    fn stats(&self) -> HashMap<String, i32> {
        let this = self.upcast_ref();
        let klass = this.class();
        (klass.as_ref().stats)(this)
    }

    fn specs(&self) -> HashMap<String, i32> {
        let this = self.upcast_ref();
        let klass = this.class();
        (klass.as_ref().specs)(this)
    }

    fn get_stat(&self, stat: impl ToString) -> i32 {
        let this = self.upcast_ref();
        let klass = this.class();
        (klass.as_ref().get_stat)(this, stat.to_string())
    }
}

/// Extra trait to expose subclassing to external types
impl<O: IsA<StatLogic>> StatLogicExt for O {}

/// Derivable trait to handle different TTRPG logics.
pub trait StatLogicImpl: ObjectImpl + ObjectSubclass<Type: IsA<StatLogic>> {
    /// Shows the inner stat table for this StatLogic.
    /// Some implementors may trim the table down depending of needs.
    fn stats(&self) -> HashMap<String, i32>;

    /// Shows the inner bonus table for this StatLogic.
    /// Some implementors may trim this table depending of needs.
    fn specs(&self) -> HashMap<String, i32>;

    /// Fetches the value for a given stat in this system's logic.
    /// If the value can't be found, it should assume it to be 0.
    fn get_stat(&self, stat: impl ToString) -> i32 {
        match self.stats().get(&stat.to_string()) {
            Some(val) => *val,
            None => 0,
        }
    }

    /// Adds a point to a givn stat in that StatLogic implementor.
    /// This may fail due to one or more of the following list:
    /// - the stat doesn't exist
    /// - the stat can't be augmented numerically
    /// - the stat can't be augmented due to rules reason
    fn add_pt(&self, stat: impl ToString, pts: i32) -> FoundryResult<()>;
}

// ensuring function dispatch in GLib table
unsafe impl<T: StatLogicImpl> IsSubclassable<T> for StatLogic {
    fn class_init(class: &mut glib::Class<Self>) {
        Self::parent_class_init::<T>(class);
        let klass = class.as_mut();
        // add functer table
        klass.stats = |obj| {
            let this = unsafe { obj.unsafe_cast_ref::<T::Type>().imp() };
            this.stats()
        };
        klass.specs = |obj| {
            let this = unsafe { obj.unsafe_cast_ref::<T::Type>().imp() };
            this.specs()
        };
        klass.get_stat = |obj, name| {
            let this = unsafe { obj.unsafe_cast_ref::<T::Type>().imp() };
            this.get_stat(name)
        };
        klass.add_pt = |obj, stat, pts| {
            let this = unsafe { obj.unsafe_cast_ref::<T::Type>().imp() };
            this.add_pt(stat, pts)
        };
    }
}

mod imp {
    use std::{collections::HashMap, ops::Deref};

    use gtk::{
        glib::{self, Class, Object, object::ObjectClass},
        subclass::prelude::*,
    };

    use crate::FoundryResult;

    #[repr(C)]
    pub struct StatLogicClass {
        pub parent: ObjectClass,
        pub stats: fn(&super::StatLogic) -> HashMap<String, i32>,
        pub specs: fn(&super::StatLogic) -> HashMap<String, i32>,
        pub get_stat: fn(&super::StatLogic, String) -> i32,
        pub add_pt: fn(&super::StatLogic, String, i32) -> FoundryResult<()>,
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
            klass.stats = |_| unimplemented!("StatLogic is abstract");
            klass.add_pt = |_, _, _| unimplemented!("StatLogic is abstract");
            klass.get_stat = |_, _| unimplemented!("StatLogic is abstract");
            klass.specs = |_| unimplemented!("StatLogic is abstract");
        }
    }

    impl ObjectImpl for StatLogic {}
}
