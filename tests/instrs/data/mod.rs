use stag::system::TTRPGSystem;

pub enum TTRPGSSheets {
    Tanzai,
}

impl From<TTRPGSystem> for TTRPGSSheets {
    fn from(value: TTRPGSystem) -> Self {
        match value {
            TTRPGSystem::Tanzai => Self::Tanzai,
            // TODO add extra systems
        }
    }
}

impl TTRPGSSheets {
    pub fn stats(&self) -> Vec<&str> {
        match self {
            Self::Tanzai => include_str!("./tanzai/stats.txt"),
        }
        .split("\n")
        .collect()
    }

    pub fn specs(&self) -> Vec<&str> {
        match self {
            Self::Tanzai => include_str!("./tanzai/specs.txt"),
        }
        .split("\n")
        .collect()
    }
}
