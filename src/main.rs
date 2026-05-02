//! # Linexus Forge — The Build Server

mod profiles;
mod signing;

use tracing_subscriber;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().with_target(true).init();
    tracing::info!("=== LINEXUS FORGE — Build Server ===");
    tracing::info!("Supply Chain Security: ACTIVE");
    let profiles = profiles::BuildProfile::available_profiles();
    for p in &profiles {
        tracing::info!("Profile: {} (target: {})", p.name, p.target_triple);
    }
}
