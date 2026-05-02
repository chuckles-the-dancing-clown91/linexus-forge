//! Binary Signing for OTA
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedArtifact {
    pub artifact_id: Uuid, pub profile_name: String, pub binary_hash_sha256: String,
    pub signature: String, pub signed_at: u64, pub binary_size_bytes: u64,
}

pub struct SigningService;

impl SigningService {
    pub fn sign_artifact(profile_name: &str, binary_hash: &str, binary_size: u64, timestamp: u64) -> SignedArtifact {
        SignedArtifact { artifact_id: Uuid::new_v4(), profile_name: profile_name.into(), binary_hash_sha256: binary_hash.into(), signature: format!("placeholder_sig_{}", binary_hash), signed_at: timestamp, binary_size_bytes: binary_size }
    }
}
