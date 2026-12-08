# `zk-verifier`

## Security status: disabled

The public `verify_spending_proof` interface currently returns `false` for
every input. This is intentional fail-closed behavior; this crate does **not**
currently implement sound zero-knowledge proof verification and must not be
used to authorize spending.

The previous implementation compared a SHA-256 hash of attacker-controlled
proof bytes, a user address, and a public constant with a commitment supplied
in the proof. Anyone could calculate that value. It did not establish that the
Noir circuit was satisfied, nor did it bind the proof to an amount or spending
limit. That construction has been removed.

Consequently, `spending-rules` rejects every submitted proof with
`ZkProofInvalid` whenever a rule requires a proof. Rules configured with
`zk_required_above = i128::MAX` do not require a proof and continue through the
other configured checks. Those checks are read-only; this repository does not
include a payment executor that atomically records an approved spend.

## Public interface

```rust
pub fn verify_spending_proof(env: Env, user: Address, proof: Bytes) -> bool
```

The signature is retained for compatibility. Until an audited verifier is
implemented and its public inputs are bound to the user, transaction amount,
and applicable limit, the function always returns `false`.

## Work required before enabling verification

- Select a proof system and verifier implementation supported by Soroban, or
  use a well-reviewed verifier contract with a clearly documented trust model.
- Define public inputs that bind the proof to the user, amount, asset, policy,
  and relevant limit.
- Verify the proof against a pinned verifying key generated from the reviewed
  circuit; do not treat a hash commitment as proof verification.
- Add adversarial tests for forged proofs, replay across users and transactions,
  altered public inputs, and invalid circuit witnesses.
- Obtain independent cryptographic review before changing the fail-closed
  behavior.

The Noir circuit in `circuits/spending_proof` is not currently connected to a
sound on-chain verifier. No testnet or mainnet deployment is claimed.
