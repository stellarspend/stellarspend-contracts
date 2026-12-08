//! Fail-closed proof verification.
//!
//! The previous implementation checked a public SHA-256 commitment supplied
//! by the proof itself. That check does not establish circuit satisfaction,
//! so proofs must not authorize spending until a sound verifier is integrated.

use soroban_sdk::{Address, Bytes, Env};

/// Returns `false` until a sound proof verifier is implemented and audited.
pub fn verify_spending_proof(_env: &Env, _user: &Address, _proof: &Bytes) -> bool {
    false
}
