#![no_std]

mod verification;

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, Bytes, Env};

#[contract]
pub struct ZkVerifierContract;

#[contractimpl]
impl ZkVerifierContract {
    /// Fails closed until a sound zero-knowledge proof verifier is integrated.
    ///
    /// # Arguments
    /// * `env` - The Soroban environment.
    /// * `user` - The user address the proof is bound to.
    /// * `proof` - The serialized UltraHonk proof bytes.
    ///
    /// # Returns
    /// Always returns `false`. The former public-hash check did not verify
    /// circuit satisfaction and must not be used to authorize spending.
    pub fn verify_spending_proof(env: Env, user: soroban_sdk::Address, proof: Bytes) -> bool {
        verification::verify_spending_proof(&env, &user, &proof)
    }
}
