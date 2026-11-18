mod campaign;

use cucumber::World;
use stag::Campaign;

#[derive(Debug, World)]
pub struct FoundryWorld {
    campaign: Campaign,
}

impl Default for FoundryWorld {
    fn default() -> Self {
        Self {
            campaign: Campaign::new("default"),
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
