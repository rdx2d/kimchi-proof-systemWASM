# Kimchi Verifier Pallet

A Substrate pallet for verifying kimchi zero-knowledge proofs on-chain with WASM and no_std support.

## Overview

This pallet provides the capability to:
- Register verifier indices for different kimchi circuits
- Verify kimchi proofs against registered verifier indices
- Store verification results on-chain
- Support both native and WASM runtime environments

## Architecture

### Dependencies
- `kimchi-nostd`: The core kimchi library with no_std support
- Substrate framework dependencies for pallet functionality

### Storage
- `VerifierIndices`: Stores registered verifier indices by ID
- `NextVerifierIndexId`: Counter for generating unique verifier index IDs

### Events
- `VerifierIndexRegistered`: Emitted when a new verifier index is registered
- `VerifierIndexRemoved`: Emitted when a verifier index is removed
- `ProofVerified`: Emitted when a proof verification is attempted

### Errors
- `VerifierIndexNotFound`: When trying to use a non-existent verifier index
- `VerifierIndexTooLarge`: When a verifier index exceeds size limits
- `ProofTooLarge`: When a proof exceeds size limits
- `VerificationFailed`: When proof verification fails

## Usage

### Registering a Verifier Index
```rust
let verifier_index = VerifierIndex::new(/* parameters */);
let encoded_index = verifier_index.encode();

// Register the verifier index
KimchiVerifier::register_verifier_index(
    RuntimeOrigin::signed(account_id),
    encoded_index.try_into().unwrap(),
)?;
```

### Verifying a Proof
```rust
let proof_data = proof.encode();
let public_inputs = vec![/* public inputs */];

// Verify the proof
KimchiVerifier::verify_proof(
    RuntimeOrigin::signed(account_id),
    verifier_index_id,
    proof_data.try_into().unwrap(),
    public_inputs,
)?;
```

## Configuration

The pallet requires several configuration parameters:
- `MaxProofSize`: Maximum size allowed for proof data
- `MaxVerifierIndexSize`: Maximum size allowed for verifier index data
- `MaxVerifierIndices`: Maximum number of verifier indices that can be stored

## Features

- `std`: Standard library support (enabled by default)
- `runtime-benchmarks`: Benchmarking support for weight calculation
- `try-runtime`: Try-runtime support for testing
- `wasm`: WebAssembly support

## Building

### For development (with std):
```bash
cargo build
```

### For runtime (no_std):
```bash
cargo build --no-default-features
```

### With WASM support:
```bash
cargo build --no-default-features --features wasm
```

## Testing

Run the test suite:
```bash
cargo test
```

## Integration

To integrate this pallet into a Substrate runtime:

1. Add the pallet to your runtime'"'"'s `Cargo.toml`
2. Implement the `Config` trait for your runtime
3. Add the pallet to your runtime'"'"'s `construct_runtime!` macro
4. Configure the pallet parameters in your runtime

## Status

This pallet is currently in development and demonstrates:
-  Complete pallet architecture with storage, events, and errors
-  Integration with kimchi-nostd library
-  WASM and no_std support
-  Comprehensive test suite
-  Benchmarking support
-  Substrate framework compatibility (dependency resolution in progress)

## Future Work

- Resolve Substrate framework dependency conflicts
- Add production-ready error handling
- Implement circuit-specific optimization
- Add batch verification support
- Performance optimization for WASM environments
