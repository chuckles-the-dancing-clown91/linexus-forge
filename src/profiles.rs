//! Build Profiles
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildProfile {
    pub name: String,
    pub target_triple: String,
    pub features: Vec<String>,
    pub strip_symbols: bool,
    pub static_link: bool,
}

impl BuildProfile {
    pub fn available_profiles() -> Vec<Self> {
        vec![
            Self { name: "Solar Inverter Node".into(), target_triple: "x86_64-unknown-linux-musl".into(), features: vec!["solar".into(), "telemetry".into()], strip_symbols: true, static_link: true },
            Self { name: "Biodigester Controller".into(), target_triple: "aarch64-unknown-linux-musl".into(), features: vec!["biodigester".into(), "telemetry".into()], strip_symbols: true, static_link: true },
            Self { name: "Home Gateway (RPi)".into(), target_triple: "aarch64-unknown-linux-musl".into(), features: vec!["full_agent".into(), "sqlite_cache".into()], strip_symbols: false, static_link: true },
            Self { name: "Network Edge Node".into(), target_triple: "x86_64-unknown-linux-musl".into(), features: vec!["network_monitor".into(), "telemetry".into()], strip_symbols: true, static_link: true },
        ]
    }
}
