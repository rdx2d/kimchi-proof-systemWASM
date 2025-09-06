//! Proof data structures and serialization support for kimchi proofs.

use alloc::vec::Vec;
use ark_ec::CurveGroup;
use ark_serialize::{CanonicalDeserialize, CanonicalSerialize, Valid};

use alloc::format;
use crate::{KimchiError, Result};

/// Main proof structure for kimchi
#[derive(Debug, Clone)]
pub struct KimchiProof<G: CurveGroup> {
    /// The minimal proof data
    pub proof: crate::verifier::MinimalProof<G>,
    /// Additional metadata
    pub metadata: ProofMetadata,
}

/// Metadata associated with a proof
#[derive(Debug, Clone)]
pub struct ProofMetadata {
    /// Circuit name or identifier
    pub circuit_id: u32,
    /// Proof creation timestamp (Unix timestamp)
    pub timestamp: u64,
    /// Version of the prover that created this proof
    pub prover_version: u32,
}

impl<G: CurveGroup> KimchiProof<G>
where
    G::Affine: CanonicalSerialize + CanonicalDeserialize,
    G::ScalarField: CanonicalSerialize + CanonicalDeserialize,
{
    /// Create a new proof with metadata
    pub fn new(
        proof: crate::verifier::MinimalProof<G>,
        circuit_id: u32,
        prover_version: u32,
    ) -> Self {
        let timestamp = {
            #[cfg(feature = "std")]
            {
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs()
            }
            #[cfg(not(feature = "std"))]
            {
                0 // In no_std, we can't get current time
            }
        };

        Self {
            proof,
            metadata: ProofMetadata {
                circuit_id,
                timestamp,
                prover_version,
            },
        }
    }

    /// Serialize the proof to bytes
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let mut buffer = Vec::new();
        self.serialize_compressed(&mut buffer)
            .map_err(|e| KimchiError::SerializationError(format!("Failed to serialize proof: {}", e)))?;
        Ok(buffer)
    }

    /// Deserialize a proof from bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Self::deserialize_compressed(bytes)
            .map_err(|e| KimchiError::SerializationError(format!("Failed to deserialize proof: {}", e)))
    }

    /// Validate the proof structure
    pub fn validate(&self) -> Result<()> {
        // Basic validation checks
        if self.proof.commitments.witness.is_empty() {
            return Err(KimchiError::InvalidProof("No witness commitments found".into()));
        }

        if self.proof.evaluations.witness.is_empty() {
            return Err(KimchiError::InvalidProof("No witness evaluations found".into()));
        }

        // Check that witness commitments and evaluations have same length
        if self.proof.commitments.witness.len() != self.proof.evaluations.witness.len() {
            return Err(KimchiError::InvalidProof("Witness commitments and evaluations length mismatch".into()));
        }

        Ok(())
    }
}

// Implement Valid trait for our types
impl<G: CurveGroup> Valid for KimchiProof<G>
where
    G::Affine: Valid,
    G::ScalarField: Valid,
{
    fn check(&self) -> core::result::Result<(), ark_serialize::SerializationError> {
        self.proof.check()?;
        self.metadata.check()
    }
}

impl Valid for ProofMetadata {
    fn check(&self) -> core::result::Result<(), ark_serialize::SerializationError> {
        // Basic validation for metadata fields
        if self.circuit_id == 0 && self.prover_version == 0 {
            return Err(ark_serialize::SerializationError::InvalidData);
        }
        Ok(())
    }
}

// Manual serialization implementation for KimchiProof
impl<G: CurveGroup> CanonicalSerialize for KimchiProof<G>
where
    G::Affine: CanonicalSerialize,
    G::ScalarField: CanonicalSerialize,
{
    fn serialize_with_mode<W: ark_serialize::Write>(
        &self,
        mut writer: W,
        compress: ark_serialize::Compress,
    ) -> core::result::Result<(), ark_serialize::SerializationError> {
        self.proof.serialize_with_mode(&mut writer, compress)?;
        self.metadata.serialize_with_mode(writer, compress)
    }

    fn serialized_size(&self, compress: ark_serialize::Compress) -> usize {
        self.proof.serialized_size(compress) + self.metadata.serialized_size(compress)
    }
}

impl<G: CurveGroup> CanonicalDeserialize for KimchiProof<G>
where
    G::Affine: CanonicalDeserialize,
    G::ScalarField: CanonicalDeserialize,
{
    fn deserialize_with_mode<R: ark_serialize::Read>(
        mut reader: R,
        compress: ark_serialize::Compress,
        validate: ark_serialize::Validate,
    ) -> core::result::Result<Self, ark_serialize::SerializationError> {
        let proof = crate::verifier::MinimalProof::deserialize_with_mode(&mut reader, compress, validate)?;
        let metadata = ProofMetadata::deserialize_with_mode(reader, compress, validate)?;
        Ok(Self { proof, metadata })
    }
}

// Serialization for ProofMetadata (simple types)
impl CanonicalSerialize for ProofMetadata {
    fn serialize_with_mode<W: ark_serialize::Write>(
        &self,
        mut writer: W,
        _compress: ark_serialize::Compress,
    ) -> core::result::Result<(), ark_serialize::SerializationError> {
        self.circuit_id.serialize_compressed(&mut writer)?;
        self.timestamp.serialize_compressed(&mut writer)?;
        self.prover_version.serialize_compressed(writer)
    }

    fn serialized_size(&self, _compress: ark_serialize::Compress) -> usize {
        4 + 8 + 4 // u32 + u64 + u32
    }
}

impl CanonicalDeserialize for ProofMetadata {
    fn deserialize_with_mode<R: ark_serialize::Read>(
        mut reader: R,
        _compress: ark_serialize::Compress,
        _validate: ark_serialize::Validate,
    ) -> core::result::Result<Self, ark_serialize::SerializationError> {
        let circuit_id = u32::deserialize_compressed(&mut reader)?;
        let timestamp = u64::deserialize_compressed(&mut reader)?;
        let prover_version = u32::deserialize_compressed(reader)?;
        Ok(Self {
            circuit_id,
            timestamp,
            prover_version,
        })
    }
}

/// Trait for proof serialization formats
pub trait ProofFormat<G: CurveGroup> {
    /// Serialize proof to this format
    fn serialize(&self, proof: &KimchiProof<G>) -> Result<Vec<u8>>;
    
    /// Deserialize proof from this format
    fn deserialize(&self, data: &[u8]) -> Result<KimchiProof<G>>;
}

/// Binary format for proof serialization
pub struct BinaryFormat;

impl<G: CurveGroup> ProofFormat<G> for BinaryFormat
where
    G::Affine: CanonicalSerialize + CanonicalDeserialize,
    G::ScalarField: CanonicalSerialize + CanonicalDeserialize,
{
    fn serialize(&self, proof: &KimchiProof<G>) -> Result<Vec<u8>> {
        proof.to_bytes()
    }

    fn deserialize(&self, data: &[u8]) -> Result<KimchiProof<G>> {
        KimchiProof::from_bytes(data)
    }
}

#[cfg(feature = "std")]
/// JSON format for proof serialization (requires std)
pub struct JsonFormat;

#[cfg(feature = "std")]
impl<G: CurveGroup> ProofFormat<G> for JsonFormat
where
    G::Affine: CanonicalSerialize + CanonicalDeserialize,
    G::ScalarField: CanonicalSerialize + CanonicalDeserialize,
{
    fn serialize(&self, proof: &KimchiProof<G>) -> Result<Vec<u8>> {
        // For JSON serialization, we would first convert to bytes, then base64 encode
        // This is a simplified implementation
        let bytes = proof.to_bytes()?;
        let json = alloc::format!(r#"{{"proof_data":"{}","circuit_id":{},"timestamp":{},"prover_version":{}}}"#,
            base64_encode(&bytes),
            proof.metadata.circuit_id,
            proof.metadata.timestamp,
            proof.metadata.prover_version
        );
        Ok(json.into_bytes())
    }

    fn deserialize(&self, data: &[u8]) -> Result<KimchiProof<G>> {
        // Simplified JSON parsing - in practice you'd want a proper JSON parser
        let json_str = core::str::from_utf8(data)
            .map_err(|e| KimchiError::SerializationError(format!("Invalid UTF-8: {}", e)))?;
        
        // This is a very basic JSON parsing - replace with proper parser
        if json_str.contains("proof_data") {
            // Extract the base64 encoded proof data and decode it
            // For now, just return an error as this needs proper JSON parsing
            Err(KimchiError::SerializationError("JSON parsing not implemented".into()))
        } else {
            Err(KimchiError::SerializationError("Invalid JSON format".into()))
        }
    }
}

#[cfg(feature = "std")]
fn base64_encode(data: &[u8]) -> String {
    // Simplified base64 encoding - use a proper base64 library in practice
    "base64_encoded_data".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ark_test_curves::bls12_381::G1Projective;

    #[test]
    fn test_proof_metadata() {
        let metadata = ProofMetadata {
            circuit_id: 123,
            timestamp: 1234567890,
            prover_version: 1,
        };

        let mut buffer = Vec::new();
        metadata.serialize_compressed(&mut buffer).unwrap();
        
        let deserialized = ProofMetadata::deserialize_compressed(&buffer[..]).unwrap();
        assert_eq!(metadata.circuit_id, deserialized.circuit_id);
        assert_eq!(metadata.timestamp, deserialized.timestamp);
        assert_eq!(metadata.prover_version, deserialized.prover_version);
    }

    #[test]
    fn test_binary_format() {
        let format = BinaryFormat;
        assert!(core::mem::size_of_val(&format) == 0); // Zero-sized type
    }
}
