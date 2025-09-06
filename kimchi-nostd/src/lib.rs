#![cfg_attr(not(feature = "std"), no_std)]
#![deny(missing_docs)]
#![doc = include_str!("../README.md")]

//! # Kimchi No-Std
//!
//! A `no_std` compatible kimchi verifier library for WASM and embedded environments.
//! This library provides a minimal, dependency-light implementation of the kimchi
//! proof verification system that can run in constrained environments.

extern crate alloc;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

use alloc::{vec::Vec, string::String, format};
use core::fmt;

// Re-export essential types
pub use ark_ec;
pub use ark_ff;
pub use ark_poly;
pub use ark_serialize;

/// Error types for the kimchi-nostd library
#[derive(Debug, Clone)]
pub enum KimchiError {
    /// Verification failed
    VerificationFailed(String),
    /// Invalid proof format
    InvalidProof(String),
    /// Serialization error
    SerializationError(String),
    /// Curve operation error
    CurveError(String),
    /// Invalid input parameters
    InvalidInput(String),
}

impl fmt::Display for KimchiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KimchiError::VerificationFailed(msg) => write!(f, "Proof verification failed: {}", msg),
            KimchiError::InvalidProof(msg) => write!(f, "Invalid proof format: {}", msg),
            KimchiError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            KimchiError::CurveError(msg) => write!(f, "Curve operation error: {}", msg),
            KimchiError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
        }
    }
}

/// Result type for kimchi operations
pub type Result<T> = core::result::Result<T, KimchiError>;

// Public modules
pub mod verifier;
pub mod proof;
pub mod curves;
pub mod commitments;

#[cfg(feature = "wasm")]
pub mod wasm;

#[cfg(feature = "wasm")]
#[wasm_bindgen(start)]
/// Initialize panic hook for WASM
pub fn init_panic_hook() {
    console_error_panic_hook::set_once();
}

/// Initialize the library (no-op for non-WASM targets)
#[cfg(not(feature = "wasm"))]
/// Initialize panic hook for WASM
pub fn init_panic_hook() {
    // No-op for non-WASM targets
}

/// Library version
pub const VERSION: &str = "0.1.0";

/// Initialize the library  
pub fn init() {
    #[cfg(feature = "wasm")]
    {
        console_error_panic_hook::set_once();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let error = KimchiError::InvalidProof("test".into());
        assert!(format!("{}", error).contains("Invalid proof"));
    }
}
