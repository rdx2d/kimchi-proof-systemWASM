# Kimchi No-Std

A 
o_std compatible kimchi verifier library for WASM and embedded environments.

## Overview

This library provides a minimal, dependency-light implementation of the kimchi proof verification system that can run in constrained environments such as:

- WebAssembly (WASM) applications
- Embedded systems without standard library
- Blockchain runtime environments (like Substrate pallets)
- Resource-constrained environments

## Features

- **
o_std Compatible**: Works without the Rust standard library
- **WASM Support**: Can be compiled to WebAssembly for browser/JavaScript environments
- **Minimal Dependencies**: Carefully selected dependencies that support 
o_std
- **Flexible Curves**: Support for multiple elliptic curves (Pallas, Vesta, BN254)
- **Batch Verification**: Efficient verification of multiple proofs
- **Serialization**: Compact proof and verifier index serialization

## Getting Started

### Prerequisites

- Rust 1.70+ with 
o_std support
- For WASM: wasm-pack or similar WASM build tools

### Basic Usage

`ust
use kimchi_nostd::{
    verifier::{DefaultVerifier, KimchiVerifier},
    proof::MinimalProof,
    curves::KimchiCurve,
};

// Create a verifier instance
let verifier = DefaultVerifier::new();

// Verify a proof (placeholder - implement actual verification)
let result = verifier.verify(&verifier_index, &proof, &public_inputs);
`

### Feature Flags

- std (default): Enable standard library support
- wasm: Enable WebAssembly bindings
- n254: Enable BN254 curve support
- parallel: Enable parallel operations (when std is available)

### Building for Different Targets

#### Standard Build
`ash
cargo build --features std
`

#### No-Std Build
`ash
cargo build --no-default-features
`

#### WASM Build
`ash
cargo build --target wasm32-unknown-unknown --features wasm --no-default-features
`

## Architecture

The library is structured into several key modules:

- **erifier**: Core verification logic and traits
- **proof**: Proof data structures and serialization
- **curves**: Curve abstractions and utilities
- **commitments**: Polynomial commitment scheme abstractions
- **wasm**: WebAssembly bindings (when wasm feature is enabled)

## WASM Usage

When compiled to WASM, the library exposes JavaScript-friendly interfaces:

`javascript
import init, { WasmKimchiVerifier, WasmUtils } from './pkg/kimchi_nostd.js';

await init();

const verifier = new WasmKimchiVerifier();
const result = verifier.verify(proofBytes, verifierIndexBytes, publicInputsBytes);
`

## Substrate Pallet Integration

This library is designed to be easily integrated into Substrate pallets:

`ust
use kimchi_nostd::{verifier::DefaultVerifier, KimchiVerifier};

#[pallet::call]
impl<T: Config> Pallet<T> {
    pub fn verify_proof(
        origin: OriginFor<T>,
        proof: Vec<u8>,
        verifier_index: Vec<u8>,
        public_inputs: Vec<u8>,
    ) -> DispatchResult {
        let verifier = DefaultVerifier::new();
        // Deserialize and verify...
        Ok(())
    }
}
`

## Development Status

 **This library is currently in development**

-  Basic structure and 
o_std compatibility
-  WASM bindings framework
-  Proof data structures
-  **TODO**: Actual verification logic implementation
-  **TODO**: Integration with existing kimchi codebase
-  **TODO**: Comprehensive test suite
-  **TODO**: Performance optimizations

## Roadmap

1. **Phase 1**: Complete core verification logic
2. **Phase 2**: Integration with existing kimchi proof generation
3. **Phase 3**: Substrate pallet template and examples
4. **Phase 4**: Performance optimization and benchmarking
5. **Phase 5**: Production readiness and security audit

## Contributing

Contributions are welcome! Please see the main [proof-systems repository](https://github.com/o1-labs/proof-systems) for contribution guidelines.

## License

Licensed under the Apache License, Version 2.0. See the [LICENSE](../LICENSE) file for details.

## Security

This library is currently in development and should not be used in production environments without proper security review and testing.
