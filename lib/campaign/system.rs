use gtk::glib::{self, Enum};

#[derive(Clone, Copy, Default, Enum, Eq, PartialEq)]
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
