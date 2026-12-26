pub mod tanzai;

use gtk::glib::{
    self, Object,
    object::IsA,
    subclass::{
        object::ObjectImpl,
        types::{IsSubclassable, ObjectSubclass},
    },
};

glib::wrapper! {
    pub struct MiscInfo(ObjectSubclass<imp::MiscInfo>);
}

impl Default for MiscInfo {
    fn default() -> Self {
        Object::new()
    }
}

/// Exposed trait for outer structs usage
pub trait MiscInfoExt: IsA<MiscInfo> {}

impl<O: IsA<MiscInfo>> MiscInfoExt for O {}

/// Inner implementation trait, only for subclasses
pub trait MiscInfoImpl: ObjectImpl + ObjectSubclass<Type: IsA<MiscInfo>> {}

/// Dispatching class info
unsafe impl<T: MiscInfoImpl> IsSubclassable<T> for MiscInfo {}

mod imp {
    use std::ops::Deref;

    use gtk::{
        glib::{self, Class, Object, object::ObjectClass},
        subclass::prelude::*,
    };

    #[repr(C)]
    pub struct MiscInfoClass {
        pub parent: ObjectClass,
    }

    unsafe impl ClassStruct for MiscInfoClass {
        type Type = MiscInfo;
    }

    impl Deref for MiscInfoClass {
        type Target = Class<Object>;
        fn deref(&self) -> &Self::Target {
            unsafe { &*(self as *const _ as *const Self::Target) }
        }
    }

    #[derive(Debug, Default)]
    pub struct MiscInfo;

    #[glib::object_subclass]
    impl ObjectSubclass for MiscInfo {
        const NAME: &'static str = "MiscInfo";
        type Type = super::MiscInfo;
        type Class = MiscInfoClass;

        fn class_init(_: &mut Self::Class) {}
    }

    impl ObjectImpl for MiscInfo {}
}
