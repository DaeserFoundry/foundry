mod campaign;

use cucumber::World;
use stag::{Campaign, FoundryError};

#[derive(Debug, World)]
pub struct FoundryWorld {
    campaign: Campaign,
    // utilities
    error: Option<FoundryError>,
}

impl Default for FoundryWorld {
    fn default() -> Self {
        Self {
            campaign: Campaign::new("default", None),
            error: None,
        }
    }
}

#[tokio::main]
async fn main() {
    FoundryWorld::cucumber()
        .init_tracing()
        .run("tests/instrs/features")
        .await;
}
