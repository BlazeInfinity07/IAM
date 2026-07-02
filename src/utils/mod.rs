use rand::{RngCore, thread_rng};
use sha2::{Sha256, Digest};
use base64::{Engine as _, engine::general_purpose};

pub fn generate_api_key() -> (String, String, String) {
    // Generate random 32-byte key
    let mut raw_bytes = [0u8; 32];
    thread_rng().fill_bytes(&mut raw_bytes);
    let raw_key = general_purpose::STANDARD.encode(raw_bytes);

    // Prefix = first 8 chars
    let prefix = raw_key[..8].to_string();

    // Hash full key
    let mut hasher = Sha256::new();
    hasher.update(&raw_key);
    let hashed = format!("{:x}", hasher.finalize());

    (raw_key, prefix, hashed)
}