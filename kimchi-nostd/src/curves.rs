//! Curve abstractions and utilities for different elliptic curves.

use alloc::vec::Vec;
use ark_ec::{AffineRepr, CurveGroup};
use ark_ff::{Field, PrimeField};
use ark_serialize::{CanonicalDeserialize, CanonicalSerialize, Valid};

use crate::{KimchiError, Result};

/// Trait defining the curve interface for kimchi
pub trait KimchiCurve: CurveGroup {
    /// The name of the curve
    const NAME: &'static str;
    /// The security level in bits
    const SECURITY_LEVEL: u32;
    /// Whether this curve supports efficient endomorphisms
    const HAS_ENDOMORPHISM: bool;
    /// Get the curve generator point
    fn generator() -> Self::Affine;
    /// Check if a point is on the curve
    fn is_on_curve(point: &Self::Affine) -> bool;
    /// Hash to curve functionality
    fn hash_to_curve(data: &[u8]) -> Self;
}
