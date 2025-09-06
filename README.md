# Kimchi Verifier System

A complete zero-knowledge proof verification system for Substrate blockchains, featuring a no_std-compatible kimchi library and a Substrate pallet for on-chain proof verification.

##  Features

- **kimchi-nostd**: A no_std-compatible kimchi verification library
  -  WASM support for runtime execution
  -  no_std compatibility for embedded environments  
  -  arkworks integration for elliptic curve operations
  -  Comprehensive test suite

- **pallet-kimchi-verifier**: A Substrate pallet for on-chain proof verification
  -  Register and manage verifier indices
  -  Verify kimchi proofs on-chain
  -  Event emission for off-chain monitoring
  -  Configurable storage limits and weights

##  Repository Structure

```
kimchi-verifier-system/
 kimchi-nostd/              # Core verification library (no_std)
 pallet-kimchi-verifier/    # Substrate pallet
 Cargo.toml                 # Workspace configuration
 README.md                  # This file
```

##  Quick Start

### Building the Library

```bash
# Build in no_std mode
cargo build --package kimchi-nostd --no-default-features

# Build with WASM support
cargo build --package kimchi-nostd --no-default-features --features wasm

# Build with std support
cargo build --package kimchi-nostd
```

### Testing

```bash
# Run all tests
cargo test

# Test individual packages
cargo test --package kimchi-nostd
cargo test --package pallet-kimchi-verifier
```

##  Usage

### Using the Library

```rust
use kimchi_nostd::{
    verifier::{KimchiVerifier, VerifierIndex},
    proof::KimchiProof,
};

// Create a verifier
let verifier = KimchiVerifier::new();

// Load verifier index and proof
let verifier_index = VerifierIndex::default();
let proof = KimchiProof::default();
let public_inputs = vec![/* your public inputs */];

// Verify the proof
let result = verifier.verify(&verifier_index, &proof, &public_inputs);
```

### Using the Pallet

```rust
// In your runtime configuration
impl pallet_kimchi_verifier::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type WeightInfo = ();
    type MaxProofSize = MaxProofSize;
    type MaxVerifierIndexSize = MaxVerifierIndexSize;
    type MaxVerifierIndices = MaxVerifierIndices;
}

// Register a verifier index
KimchiVerifier::register_verifier_index(
    RuntimeOrigin::signed(account_id),
    encoded_verifier_index,
)?;

// Verify a proof
KimchiVerifier::verify_proof(
    RuntimeOrigin::signed(account_id),
    verifier_index_id,
    proof_data,
    public_inputs,
)?;
```

##  Integration

### In a Substrate Runtime

1. Add to your runtime'"'"'s `Cargo.toml`:
```toml
pallet-kimchi-verifier = { path = "path/to/pallet-kimchi-verifier", default-features = false }
kimchi-nostd = { path = "path/to/kimchi-nostd", default-features = false }
```

2. Add to your runtime'"'"'s `std` feature:
```toml
"pallet-kimchi-verifier/std",
"kimchi-nostd/std",
```

3. Configure in your runtime:
```rust
parameter_types! {
    pub const MaxProofSize: u32 = 32_768;
    pub const MaxVerifierIndexSize: u32 = 65_536;
    pub const MaxVerifierIndices: u32 = 1000;
}

impl pallet_kimchi_verifier::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type WeightInfo = ();
    type MaxProofSize = MaxProofSize;
    type MaxVerifierIndexSize = MaxVerifierIndexSize;
    type MaxVerifierIndices = MaxVerifierIndices;
}
```

##  Testing

The system includes comprehensive test suites:

- **Unit tests**: Core functionality testing
- **Integration tests**: Cross-component testing  
- **Mock runtime**: Substrate pallet testing environment
- **Benchmarks**: Performance and weight calculation

##  Documentation

- [kimchi-nostd Documentation](./kimchi-nostd/README.md)
- [pallet-kimchi-verifier Documentation](./pallet-kimchi-verifier/README.md)

##  Contributing

Contributions are welcome! Please ensure:

1. All tests pass: `cargo test`
2. Code builds in all modes: `cargo build --no-default-features` and `cargo build`
3. Documentation is updated for new features
4. Follow Rust and Substrate best practices

##  License

This project is licensed under the Apache-2.0 License - see the [LICENSE](LICENSE) file for details.

##  Acknowledgments

- Built using the [arkworks](https://arkworks.rs/) cryptographic library ecosystem
- Integrates with the [Substrate](https://substrate.io/) blockchain framework
- Implements [kimchi](https://github.com/o1-labs/proof-systems) zero-knowledge proof system
