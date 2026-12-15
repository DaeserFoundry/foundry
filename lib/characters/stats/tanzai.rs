use gtk::glib::{self, Object};

use crate::stats::StatLogic;

glib::wrapper! {
    pub struct TanzaiStatLogic(ObjectSubclass<imp::TanzaiStatLogic>)
        @implements StatLogic;
}

impl Default for TanzaiStatLogic {
    fn default() -> Self {
        Object::builder().build()
    }
}

// Tanzai-system related constants
pub const TNZ_STRENGTH: &'static str = "Strength";
pub const TNZ_DEX: &'static str = "Dexterity";
pub const TNZ_SOCIAL: &'static str = "Social";
pub const TNZ_KNOWLEDGE: &'static str = "Knowledge";
pub const TNZ_MANA: &'static str = "Mana";
pub const TNZ_CORROSION: &'static str = "Corrosion";
pub const TNZ_CONSTI: &'static str = "Constitution";
pub const TNZ_ARCANA: &'static str = "Arcana";
pub const TNZ_NETWORK: &'static str = "Network";
pub const TNZ_LIGHTWPS: &'static str = "Light Weapons";

mod imp {
    use std::{cell::RefCell, collections::HashMap};

    use gtk::{
        glib::{self, Properties},
        prelude::*,
        subclass::prelude::*,
    };

    use crate::{
        FoundryResult,
        stats::{
            StatLogic, StatLogicImpl,
            tanzai::{
                TNZ_ARCANA, TNZ_CONSTI, TNZ_CORROSION, TNZ_DEX, TNZ_KNOWLEDGE, TNZ_LIGHTWPS,
                TNZ_MANA, TNZ_NETWORK, TNZ_SOCIAL, TNZ_STRENGTH,
            },
        },
    };

    #[derive(Debug, Default, Properties)]
    #[properties(wrapper_type=super::TanzaiStatLogic)]
    pub struct TanzaiStatLogic {
        // statistics values
        #[property(get, set)]
        pub str: RefCell<i32>,
        #[property(get, set)]
        pub dex: RefCell<i32>,
        #[property(get, set)]
        pub soc: RefCell<i32>,
        #[property(get, set)]
        pub know: RefCell<i32>,
        #[property(get, set)]
        pub mana: RefCell<i32>,
        #[property(get, set)]
        pub corrosion: RefCell<i32>,
        #[property(get, set)]
        pub consti: RefCell<i32>,
        // specialisations values
        #[property(get, set)]
        pub arcana: RefCell<i32>,
        #[property(get, set)]
        pub network: RefCell<i32>,
        #[property(get, set)]
        pub light_wps: RefCell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for TanzaiStatLogic {
        const NAME: &'static str = "TanzaiStatLogic";
        type Type = super::TanzaiStatLogic;
        type ParentType = StatLogic;
    }

    #[glib::derived_properties]
    impl ObjectImpl for TanzaiStatLogic {}

    impl StatLogicImpl for TanzaiStatLogic {
        fn stats(&self) -> HashMap<String, i32> {
            HashMap::from([
                (TNZ_STRENGTH.to_string(), self.obj().str()),
                (TNZ_DEX.to_string(), self.obj().dex()),
                (TNZ_SOCIAL.to_string(), self.obj().soc()),
                (TNZ_KNOWLEDGE.to_string(), self.obj().know()),
                (TNZ_MANA.to_string(), self.obj().mana()),
                (TNZ_CORROSION.to_string(), self.obj().corrosion()),
                (TNZ_CONSTI.to_string(), self.obj().consti()),
            ])
        }

        fn specs(&self) -> HashMap<String, i32> {
            HashMap::from([
                (TNZ_ARCANA.to_string(), self.obj().arcana()),
                (TNZ_NETWORK.to_string(), self.obj().network()),
                (TNZ_LIGHTWPS.to_string(), self.obj().light_wps()),
            ])
        }

        fn add_pt(&self, _: impl ToString, _: i32) -> FoundryResult<()> {
            todo!("Implement Tanzai logic")
        }
    }
}
