mod campaign;

use cucumber::World;
use stag::Campaign;

#[derive(Debug, Default, World)]
pub struct FoundryWorld {
    campaign: Option<Campaign>,
}

#[tokio::main]
async fn main() {
    FoundryWorld::cucumber()
        .init_tracing()
        .run("tests/instrs/features")
        .await;
}
