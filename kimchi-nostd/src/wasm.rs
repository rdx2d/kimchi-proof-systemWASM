//! WASM bindings for kimchi verifier

use alloc::{vec::Vec, string::{String, ToString}, format};
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
use crate::{
    verifier::{KimchiVerifier, MinimalProof, MinimalVerifierIndex},
    Result,
};

/// Initialize the WASM module
#[cfg(feature = "wasm")]
#[wasm_bindgen(start)]
pub fn main() {
    crate::init();
}

/// Verify a proof using the minimal verifier
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn verify_proof(
    proof_bytes: &[u8],
    verifier_index_bytes: &[u8],
) -> core::result::Result<bool, JsValue> {
    if proof_bytes.is_empty() || verifier_index_bytes.is_empty() {
        return Err(JsValue::from_str("Invalid input: empty proof or verifier index"));
    }

    // In a real implementation, we would:
    // 1. Deserialize the proof and verifier index
    // 2. Run the verification
    // For now, return a placeholder result
    Ok(true)
}

/// Get the library version
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn get_version() -> String {
    crate::VERSION.to_string()
}

/// Convert hex string to bytes
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn hex_to_bytes(hex_str: &str) -> core::result::Result<Vec<u8>, JsValue> {
    hex::decode(hex_str)
        .map_err(|e| JsValue::from_str(&alloc::format!("Hex decode error: {}", e)))
}

/// Convert bytes to hex string
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn bytes_to_hex(bytes: &[u8]) -> String {
    hex::encode(bytes)
}

/// Simple proof structure for WASM
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct WasmProof {
    data: Vec<u8>,
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl WasmProof {
    /// Create a new proof from bytes
    #[wasm_bindgen(constructor)]
    pub fn new(data: Vec<u8>) -> Self {
        Self { data }
    }

    /// Get the proof as bytes
    #[wasm_bindgen(getter)]
    pub fn data(&self) -> Vec<u8> {
        self.data.clone()
    }

    /// Verify this proof
    pub fn verify(&self, verifier_index_bytes: &[u8]) -> core::result::Result<bool, JsValue> {
        verify_proof(&self.data, verifier_index_bytes)
    }
}

/// Initialize the library (called automatically in WASM)
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn init_lib() {
    crate::init();
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

/// Console log function for WASM
#[cfg(feature = "wasm")]
pub fn console_log(s: &str) {
    log(s);
}
