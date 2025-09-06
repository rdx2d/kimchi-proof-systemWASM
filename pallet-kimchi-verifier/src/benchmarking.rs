//! Benchmarking setup for pallet-kimchi-verifier

use super::*;

#[allow(unused)]
use crate::Pallet as KimchiVerifier;
use frame_benchmarking::v2::*;
use frame_system::RawOrigin;
use sp_std::vec;

#[benchmarks]
mod benchmarks {
    use super::*;

    #[benchmark]
    fn verify_proof() {
        // Setup: Register a verifier index first
        let verifier_index_data = vec![0u8; 1000]; // Mock verifier index data
        let proof_data = vec![0u8; 500]; // Mock proof data
        
        let caller: T::AccountId = whitelisted_caller();
        
        // Register verifier index
        let _ = KimchiVerifier::<T>::register_verifier_index(
            RawOrigin::Signed(caller.clone()).into(),
            verifier_index_data
        );
        
        let verifier_id = 0u32;

        #[extrinsic_call]
        verify_proof(RawOrigin::Signed(caller), verifier_id, proof_data);

        // Verification would normally happen here, but we''re just benchmarking
    }

    #[benchmark]
    fn register_verifier_index() {
        let caller: T::AccountId = whitelisted_caller();
        let verifier_index_data = vec![0u8; 1000]; // Mock verifier index data

        #[extrinsic_call]
        register_verifier_index(RawOrigin::Signed(caller), verifier_index_data);

        assert_eq!(KimchiVerifier::<T>::verifier_count(), 1);
    }

    #[benchmark]
    fn remove_verifier_index() {
        // Setup: Register a verifier index first
        let caller: T::AccountId = whitelisted_caller();
        let verifier_index_data = vec![0u8; 1000];
        
        let _ = KimchiVerifier::<T>::register_verifier_index(
            RawOrigin::Signed(caller).into(),
            verifier_index_data
        );
        
        let verifier_id = 0u32;

        #[extrinsic_call]
        remove_verifier_index(RawOrigin::Root, verifier_id);

        assert_eq!(KimchiVerifier::<T>::verifier_count(), 0);
    }

    impl_benchmark_test_suite!(KimchiVerifier, crate::mock::new_test_ext(), crate::mock::Test);
}
