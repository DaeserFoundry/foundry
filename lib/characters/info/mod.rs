pub mod tanzai;

use gtk::glib::{
    self, Object,
    object::{Cast, IsA, ObjectExt},
    subclass::prelude::*,
};

use crate::info::dto::CharaInfoDTO;

glib::wrapper! {
    pub struct MiscInfo(ObjectSubclass<imp::MiscInfo>);
}

impl Default for MiscInfo {
    fn default() -> Self {
        Object::new()
    }
}

/// Exposed trait for outer structs usage
pub trait MiscInfoExt: IsA<MiscInfo> {
    fn export(&self) -> CharaInfoDTO {
        let this = self.upcast_ref();
        let klass = this.class();
        (klass.as_ref().export)(this)
    }
}

impl<O: IsA<MiscInfo>> MiscInfoExt for O {}

/// Inner implementation trait, only for subclasses
pub trait MiscInfoImpl: ObjectImpl + ObjectSubclass<Type: IsA<MiscInfo>> {
    /// Turns the current [MiscInfo] object into its DTO version.
    fn export(&self) -> CharaInfoDTO;
}

/// Dispatching class info
unsafe impl<T: MiscInfoImpl> IsSubclassable<T> for MiscInfo {
    fn class_init(class: &mut glib::Class<Self>) {
        Self::parent_class_init::<T>(class);
        let klass = class.as_mut();
        // functer table
        klass.export = |obj| {
            let this = unsafe { obj.unsafe_cast_ref::<T::Type>().imp() };
            this.export()
        };
    }
}

mod imp {
    use std::ops::Deref;

    use gtk::{
        glib::{self, Class, Object, object::ObjectClass},
        subclass::prelude::*,
    };

    use crate::info::dto::CharaInfoDTO;

    #[repr(C)]
    pub struct MiscInfoClass {
        pub parent: ObjectClass,
        pub export: fn(&super::MiscInfo) -> CharaInfoDTO,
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

        fn class_init(klass: &mut Self::Class) {
            klass.export = |_| unimplemented!("MiscInfo is abstract");
        }
    }

    impl ObjectImpl for MiscInfo {}
}

pub mod dto {
    use serde::{Deserialize, Serialize};

    use crate::info::tanzai::dto::TanzaiCharaMiscInfoDTO;

    #[derive(Deserialize, Serialize)]
    #[serde(tag = "type", content = "data")]
    pub enum CharaInfoDTO {
        Tanzai(TanzaiCharaMiscInfoDTO),
    }
}
