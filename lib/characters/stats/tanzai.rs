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
pub const TNZ_STRENGTH: &'static str = "strength";
pub const TNZ_DEXTERITY: &'static str = "dexterity";
pub const TNZ_SOCIAL: &'static str = "social";
pub const TNZ_KNOWLEDGE: &'static str = "knowledge";
pub const TNZ_MANA_STATNAME: &'static str = "mana";
pub const TNZ_CORROSION: &'static str = "corrosion";
pub const TNZ_CONSTI: &'static str = "constitution";
pub const TNZ_ARCANA: &'static str = "arcana";
pub const TNZ_NETWORK: &'static str = "network";
pub const TNZ_LIGHTWPS: &'static str = "lightweapons";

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
                TNZ_ARCANA, TNZ_CONSTI, TNZ_CORROSION, TNZ_DEXTERITY, TNZ_KNOWLEDGE, TNZ_LIGHTWPS,
                TNZ_MANA_STATNAME, TNZ_NETWORK, TNZ_SOCIAL, TNZ_STRENGTH,
            },
        },
    };

    #[derive(Debug, Default, Properties)]
    #[properties(wrapper_type=super::TanzaiStatLogic)]
    pub struct TanzaiStatLogic {
        // statistics values
        #[property(get, set)]
        pub strength: RefCell<i32>,
        #[property(get, set)]
        pub dexterity: RefCell<i32>,
        #[property(get, set)]
        pub social: RefCell<i32>,
        #[property(get, set)]
        pub knowledge: RefCell<i32>,
        #[property(get, set)]
        pub mana: RefCell<i32>,
        #[property(get, set)]
        pub corrosion: RefCell<i32>,
        #[property(get, set)]
        pub constitution: RefCell<i32>,
        // specialisations values
        #[property(get, set)]
        pub arcana: RefCell<i32>,
        #[property(get, set)]
        pub network: RefCell<i32>,
        #[property(get, set)]
        pub lightweapons: RefCell<i32>,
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
                (TNZ_STRENGTH.to_string(), self.obj().strength()),
                (TNZ_DEXTERITY.to_string(), self.obj().dexterity()),
                (TNZ_SOCIAL.to_string(), self.obj().social()),
                (TNZ_KNOWLEDGE.to_string(), self.obj().knowledge()),
                (TNZ_MANA_STATNAME.to_string(), self.obj().mana()),
                (TNZ_CORROSION.to_string(), self.obj().corrosion()),
                (TNZ_CONSTI.to_string(), self.obj().constitution()),
            ])
        }

        fn specs(&self) -> HashMap<String, i32> {
            HashMap::from([
                (TNZ_ARCANA.to_string(), self.obj().arcana()),
                (TNZ_NETWORK.to_string(), self.obj().network()),
                (TNZ_LIGHTWPS.to_string(), self.obj().lightweapons()),
            ])
        }

        fn add_pt(&self, _: impl ToString, _: i32) -> FoundryResult<()> {
            todo!("Implement Tanzai logic")
        }
    }
}
