use gtk::glib::{self, Enum};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Deserialize, Enum, Eq, PartialEq, Serialize)]
#[enum_type(name = "TTRPGSystem")]
pub enum TTRPGSystem {
    #[default]
    Tanzai,
}

impl From<String> for TTRPGSystem {
    fn from(value: String) -> Self {
        match value {
            // TODO other possibilities
            _ => Self::Tanzai,
        }
    }
}
