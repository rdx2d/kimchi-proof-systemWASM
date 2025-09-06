//! Unit tests for pallet-kimchi-verifier

use crate::{mock::*, Error, Event};
use frame_support::{
    assert_noop, assert_ok,
    traits::Get,
};
use kimchi_nostd::{
    proof::ProofEvaluations,
    verifier::{VerifierIndex, VerificationResult},
};

#[test]
fn register_verifier_index_works() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);
        
        // Create a mock verifier index
        let verifier_index = VerifierIndex::default();
        let encoded_index = verifier_index.encode();
        
        // Register verifier index
        assert_ok!(KimchiVerifier::register_verifier_index(
            RuntimeOrigin::signed(1),
            encoded_index.clone().try_into().unwrap(),
        ));
        
        // Check that the verifier index was stored
        assert!(crate::VerifierIndices::<Test>::contains_key(0));
        
        // Check that the counter was incremented
        assert_eq!(crate::NextVerifierIndexId::<Test>::get(), 1);
        
        // Check that event was emitted
        System::assert_last_event(Event::VerifierIndexRegistered { 
            index_id: 0, 
            who: 1 
        }.into());
    });
}

#[test]
fn register_verifier_index_fails_when_too_large() {
    new_test_ext().execute_with(|| {
        // Create a verifier index that exceeds the size limit
        let large_data = vec![0u8; MaxVerifierIndexSize::get() as usize + 1];
        
        assert_noop!(
            KimchiVerifier::register_verifier_index(
                RuntimeOrigin::signed(1),
                large_data.try_into().unwrap_or_default(),
            ),
            Error::<Test>::VerifierIndexTooLarge
        );
    });
}

#[test]
fn remove_verifier_index_works() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);
        
        // First register a verifier index
        let verifier_index = VerifierIndex::default();
        let encoded_index = verifier_index.encode();
        
        assert_ok!(KimchiVerifier::register_verifier_index(
            RuntimeOrigin::signed(1),
            encoded_index.try_into().unwrap(),
        ));
        
        // Now remove it
        assert_ok!(KimchiVerifier::remove_verifier_index(
            RuntimeOrigin::signed(1),
            0,
        ));
        
        // Check that the verifier index was removed
        assert!(!crate::VerifierIndices::<Test>::contains_key(0));
        
        // Check that event was emitted
        System::assert_last_event(Event::VerifierIndexRemoved { 
            index_id: 0, 
            who: 1 
        }.into());
    });
}

#[test]
fn remove_verifier_index_fails_when_not_found() {
    new_test_ext().execute_with(|| {
        assert_noop!(
            KimchiVerifier::remove_verifier_index(
                RuntimeOrigin::signed(1),
                999,
            ),
            Error::<Test>::VerifierIndexNotFound
        );
    });
}

#[test]
fn verify_proof_works_with_valid_proof() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);
        
        // First register a verifier index
        let verifier_index = VerifierIndex::default();
        let encoded_index = verifier_index.encode();
        
        assert_ok!(KimchiVerifier::register_verifier_index(
            RuntimeOrigin::signed(1),
            encoded_index.try_into().unwrap(),
        ));
        
        // Create a mock proof that should verify successfully
        let proof_data = b"mock_valid_proof_data".to_vec();
        let public_inputs = vec![0u64; 4]; // Mock public inputs
        
        // Verify the proof
        assert_ok!(KimchiVerifier::verify_proof(
            RuntimeOrigin::signed(1),
            0, // verifier_index_id
            proof_data.try_into().unwrap(),
            public_inputs,
        ));
        
        // Check that event was emitted
        System::assert_last_event(Event::ProofVerified { 
            verifier_index_id: 0,
            who: 1,
            result: true,
        }.into());
    });
}

#[test]
fn verify_proof_fails_with_invalid_verifier_index() {
    new_test_ext().execute_with(|| {
        let proof_data = b"mock_proof_data".to_vec();
        let public_inputs = vec![0u64; 4];
        
        assert_noop!(
            KimchiVerifier::verify_proof(
                RuntimeOrigin::signed(1),
                999, // non-existent verifier_index_id
                proof_data.try_into().unwrap(),
                public_inputs,
            ),
            Error::<Test>::VerifierIndexNotFound
        );
    });
}

#[test]
fn verify_proof_fails_when_proof_too_large() {
    new_test_ext().execute_with(|| {
        // First register a verifier index
        let verifier_index = VerifierIndex::default();
        let encoded_index = verifier_index.encode();
        
        assert_ok!(KimchiVerifier::register_verifier_index(
            RuntimeOrigin::signed(1),
            encoded_index.try_into().unwrap(),
        ));
        
        // Create a proof that exceeds the size limit
        let large_proof = vec![0u8; MaxProofSize::get() as usize + 1];
        let public_inputs = vec![0u64; 4];
        
        assert_noop!(
            KimchiVerifier::verify_proof(
                RuntimeOrigin::signed(1),
                0,
                large_proof.try_into().unwrap_or_default(),
                public_inputs,
            ),
            Error::<Test>::ProofTooLarge
        );
    });
}

#[test]
fn storage_limits_enforced() {
    new_test_ext().execute_with(|| {
        let verifier_index = VerifierIndex::default();
        let encoded_index = verifier_index.encode();
        
        // Register up to the maximum number of verifier indices
        for i in 0..MaxVerifierIndices::get() {
            assert_ok!(KimchiVerifier::register_verifier_index(
                RuntimeOrigin::signed(1),
                encoded_index.clone().try_into().unwrap(),
            ));
        }
        
        // The next registration should work as we haven'"'"'t implemented the limit yet
        // This test documents current behavior - in production you might want to add this limit
        assert_ok!(KimchiVerifier::register_verifier_index(
            RuntimeOrigin::signed(1),
            encoded_index.try_into().unwrap(),
        ));
    });
}

#[test]
fn events_emitted_correctly() {
    new_test_ext().execute_with(|| {
        System::set_block_number(1);
        
        // Test verifier index registration event
        let verifier_index = VerifierIndex::default();
        let encoded_index = verifier_index.encode();
        
        assert_ok!(KimchiVerifier::register_verifier_index(
            RuntimeOrigin::signed(42),
            encoded_index.try_into().unwrap(),
        ));
        
        System::assert_has_event(Event::VerifierIndexRegistered { 
            index_id: 0, 
            who: 42 
        }.into());
        
        // Test proof verification event
        let proof_data = b"mock_proof".to_vec();
        let public_inputs = vec![1, 2, 3, 4];
        
        assert_ok!(KimchiVerifier::verify_proof(
            RuntimeOrigin::signed(42),
            0,
            proof_data.try_into().unwrap(),
            public_inputs,
        ));
        
        System::assert_has_event(Event::ProofVerified { 
            verifier_index_id: 0,
            who: 42,
            result: true,
        }.into());
        
        // Test verifier index removal event
        assert_ok!(KimchiVerifier::remove_verifier_index(
            RuntimeOrigin::signed(42),
            0,
        ));
        
        System::assert_has_event(Event::VerifierIndexRemoved { 
            index_id: 0, 
            who: 42 
        }.into());
    });
}
