//! # Kimchi Verifier Pallet
//!
//! A Substrate pallet for verifying kimchi proofs with WASM and no_std support.
//!
//! ## Overview
//!
//! This pallet provides functionality to verify kimchi zk-SNARK proofs on-chain.
//! It supports both std and no_std environments, making it suitable for use in
//! Substrate runtimes compiled to WASM.
//!
//! ## Dispatchable Functions
//!
//! * `verify_proof` - Verify a kimchi proof with given verifier index
//! * `register_verifier_index` - Register a new verifier index for proof verification
//! * `remove_verifier_index` - Remove a verifier index (admin only)

#![cfg_attr(not(feature = "std"), no_std)]

use frame_support::{
    dispatch::{DispatchResult, DispatchResultWithPostInfo},
    pallet_prelude::*,
    traits::{Get, StorageVersion},
};
use frame_system::pallet_prelude::*;
use sp_std::{vec::Vec, boxed::Box};
use parity_scale_codec::{Decode, Encode, MaxEncodedLen};
use scale_info::TypeInfo;

// Re-export pallet items
pub use pallet::*;

// Import our kimchi verifier
use kimchi_nostd::{
    verifier::{KimchiVerifier, MinimalProof, MinimalVerifierIndex},
    KimchiError,
};

/// Current storage version
const STORAGE_VERSION: StorageVersion = StorageVersion::new(1);

/// Maximum size for proof data in bytes
pub const MAX_PROOF_SIZE: u32 = 32_768; // 32KB

/// Maximum size for verifier index data in bytes  
pub const MAX_VERIFIER_INDEX_SIZE: u32 = 65_536; // 64KB

/// Maximum number of verifier indices that can be stored
pub const MAX_VERIFIER_INDICES: u32 = 1000;

#[frame_support::pallet]
pub mod pallet {
    use super::*;

    #[pallet::pallet]
    #[pallet::storage_version(STORAGE_VERSION)]
    pub struct Pallet<T>(_);

    #[pallet::config]
    pub trait Config: frame_system::Config {
        /// The overarching event type.
        type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;

        /// Weight information for extrinsics in this pallet.
        type WeightInfo: WeightInfo;

        /// The maximum proof size allowed
        #[pallet::constant]
        type MaxProofSize: Get<u32>;

        /// The maximum verifier index size allowed
        #[pallet::constant]
        type MaxVerifierIndexSize: Get<u32>;

        /// The maximum number of verifier indices
        #[pallet::constant]
        type MaxVerifierIndices: Get<u32>;
    }

    /// Verifier indices stored on-chain, indexed by a unique ID
    #[pallet::storage]
    #[pallet::getter(fn verifier_indices)]
    pub type VerifierIndices<T: Config> = StorageMap<
        _,
        Blake2_128Concat,
        u32, // Verifier Index ID
        BoundedVec<u8, T::MaxVerifierIndexSize>, // Verifier Index data
        OptionQuery,
    >;

    /// Next available verifier index ID
    #[pallet::storage]
    #[pallet::getter(fn next_verifier_id)]
    pub type NextVerifierId<T: Config> = StorageValue<_, u32, ValueQuery>;

    /// Count of registered verifier indices
    #[pallet::storage]
    #[pallet::getter(fn verifier_count)]
    pub type VerifierCount<T: Config> = StorageValue<_, u32, ValueQuery>;

    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        /// Proof verification succeeded
        ProofVerified {
            /// The verifier index ID used
            verifier_id: u32,
            /// Account that submitted the proof
            verifier: T::AccountId,
        },
        /// Proof verification failed
        ProofVerificationFailed {
            /// The verifier index ID used
            verifier_id: u32,
            /// Account that submitted the proof
            verifier: T::AccountId,
            /// Error details
            error: Vec<u8>,
        },
        /// New verifier index registered
        VerifierIndexRegistered {
            /// The new verifier index ID
            verifier_id: u32,
            /// Account that registered the index
            registrar: T::AccountId,
        },
        /// Verifier index removed
        VerifierIndexRemoved {
            /// The removed verifier index ID
            verifier_id: u32,
            /// Account that removed the index
            admin: T::AccountId,
        },
    }

    #[pallet::error]
    pub enum Error<T> {
        /// Verifier index not found
        VerifierIndexNotFound,
        /// Invalid proof data
        InvalidProofData,
        /// Invalid verifier index data
        InvalidVerifierIndexData,
        /// Proof verification failed
        ProofVerificationFailed,
        /// Too many verifier indices registered
        TooManyVerifierIndices,
        /// Proof size exceeds maximum allowed
        ProofTooLarge,
        /// Verifier index size exceeds maximum allowed
        VerifierIndexTooLarge,
        /// Serialization/deserialization error
        SerializationError,
        /// Internal kimchi error
        KimchiError,
    }

    impl<T> From<KimchiError> for Error<T> {
        fn from(error: KimchiError) -> Self {
            match error {
                KimchiError::InvalidProof(_) => Error::InvalidProofData,
                KimchiError::SerializationError(_) => Error::SerializationError,
                _ => Error::KimchiError,
            }
        }
    }

    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// Verify a kimchi proof using a registered verifier index
        ///
        /// # Parameters
        /// * `origin` - The origin of the call
        /// * `verifier_id` - ID of the registered verifier index to use
        /// * `proof_data` - The serialized proof data to verify
        ///
        /// # Events
        /// * `ProofVerified` if verification succeeds
        /// * `ProofVerificationFailed` if verification fails
        #[pallet::call_index(0)]
        #[pallet::weight(T::WeightInfo::verify_proof())]
        pub fn verify_proof(
            origin: OriginFor<T>,
            verifier_id: u32,
            proof_data: Vec<u8>,
        ) -> DispatchResultWithPostInfo {
            let who = ensure_signed(origin)?;

            // Check proof size
            ensure!(
                proof_data.len() <= T::MaxProofSize::get() as usize,
                Error::<T>::ProofTooLarge
            );

            // Get the verifier index
            let verifier_index_data = Self::verifier_indices(verifier_id)
                .ok_or(Error::<T>::VerifierIndexNotFound)?;

            // Perform verification
            match Self::verify_proof_internal(&proof_data, &verifier_index_data) {
                Ok(true) => {
                    Self::deposit_event(Event::ProofVerified {
                        verifier_id,
                        verifier: who,
                    });
                    Ok(().into())
                }
                Ok(false) => {
                    Self::deposit_event(Event::ProofVerificationFailed {
                        verifier_id,
                        verifier: who,
                        error: b"Verification returned false".to_vec(),
                    });
                    Err(Error::<T>::ProofVerificationFailed.into())
                }
                Err(e) => {
                    let error_msg = format!("{:?}", e).into_bytes();
                    Self::deposit_event(Event::ProofVerificationFailed {
                        verifier_id,
                        verifier: who,
                        error: error_msg,
                    });
                    Err(Error::<T>::from(e).into())
                }
            }
        }

        /// Register a new verifier index for proof verification
        ///
        /// # Parameters
        /// * `origin` - The origin of the call (must be signed)
        /// * `verifier_index_data` - The serialized verifier index data
        ///
        /// # Returns
        /// The ID of the newly registered verifier index
        #[pallet::call_index(1)]
        #[pallet::weight(T::WeightInfo::register_verifier_index())]
        pub fn register_verifier_index(
            origin: OriginFor<T>,
            verifier_index_data: Vec<u8>,
        ) -> DispatchResultWithPostInfo {
            let who = ensure_signed(origin)?;

            // Check verifier index size
            ensure!(
                verifier_index_data.len() <= T::MaxVerifierIndexSize::get() as usize,
                Error::<T>::VerifierIndexTooLarge
            );

            // Check if we can register more verifier indices
            let current_count = Self::verifier_count();
            ensure!(
                current_count < T::MaxVerifierIndices::get(),
                Error::<T>::TooManyVerifierIndices
            );

            // Validate the verifier index data by attempting to deserialize it
            Self::validate_verifier_index(&verifier_index_data)?;

            // Get next available ID
            let verifier_id = Self::next_verifier_id();

            // Convert to bounded vec
            let bounded_data: BoundedVec<u8, T::MaxVerifierIndexSize> = 
                verifier_index_data.try_into()
                    .map_err(|_| Error::<T>::VerifierIndexTooLarge)?;

            // Store the verifier index
            VerifierIndices::<T>::insert(&verifier_id, &bounded_data);
            NextVerifierId::<T>::put(verifier_id + 1);
            VerifierCount::<T>::put(current_count + 1);

            Self::deposit_event(Event::VerifierIndexRegistered {
                verifier_id,
                registrar: who,
            });

            Ok(().into())
        }

        /// Remove a verifier index (admin only)
        ///
        /// # Parameters
        /// * `origin` - The origin of the call (must be root)
        /// * `verifier_id` - ID of the verifier index to remove
        #[pallet::call_index(2)]
        #[pallet::weight(T::WeightInfo::remove_verifier_index())]
        pub fn remove_verifier_index(
            origin: OriginFor<T>,
            verifier_id: u32,
        ) -> DispatchResultWithPostInfo {
            ensure_root(origin)?;

            // Check if verifier index exists
            ensure!(
                VerifierIndices::<T>::contains_key(&verifier_id),
                Error::<T>::VerifierIndexNotFound
            );

            // Remove the verifier index
            VerifierIndices::<T>::remove(&verifier_id);
            let current_count = Self::verifier_count();
            if current_count > 0 {
                VerifierCount::<T>::put(current_count - 1);
            }

            // Note: we don't have the admin account here since it's root origin
            // In a real implementation, you might want to track this differently
            Self::deposit_event(Event::VerifierIndexRemoved {
                verifier_id,
                admin: 1u32.into() // TODO: Use proper account ID, // Placeholder
            });

            Ok(().into())
        }
    }

    impl<T: Config> Pallet<T> {
        /// Internal proof verification logic
        fn verify_proof_internal(
            proof_data: &[u8], 
            verifier_index_data: &[u8]
        ) -> Result<bool, KimchiError> {
            // Deserialize the proof
            let proof = MinimalProof::default(); // TODO: Implement proper deserialization
            
            // Deserialize the verifier index
            let verifier_index = MinimalVerifierIndex::default(); // TODO: Implement proper deserialization
            
            // Create verifier and verify the proof
            let verifier = MinimalVerifier::new(verifier_index);
            verifier.verify(&proof)
        }

        /// Validate verifier index data by attempting to deserialize it
        fn validate_verifier_index(data: &[u8]) -> Result<(), Error<T>> {
            Ok(MinimalVerifierIndex::default()) // TODO: Implement proper deserialization
                .map_err(|_| Error::<T>::InvalidVerifierIndexData)?;
            Ok(())
        }
    }
}

/// Weight functions needed for benchmarking
pub trait WeightInfo {
    fn verify_proof() -> Weight;
    fn register_verifier_index() -> Weight;
    fn remove_verifier_index() -> Weight;
}

/// Default weight implementation
impl WeightInfo for () {
    fn verify_proof() -> Weight {
        Weight::from_parts(1_000_000, 0)
    }
    
    fn register_verifier_index() -> Weight {
        Weight::from_parts(100_000, 0)
    }
    
    fn remove_verifier_index() -> Weight {
        Weight::from_parts(50_000, 0)
    }
}

#[cfg(test)]
mod mock;

#[cfg(test)]
mod tests;
