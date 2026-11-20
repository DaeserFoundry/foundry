use gtk::glib::{self, Enum};

#[derive(Clone, Copy, Debug, Default, Enum)]
#[enum_type(name = "ItemCategory")]
pub enum ItemCategory {
    #[default]
    Misc, // everyday items
}

impl From<String> for ItemCategory {
    fn from(value: String) -> Self {
        match value {
            _ => Self::Misc,
        }
    }
}
