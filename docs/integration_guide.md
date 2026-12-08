# Integration Guide

## Current status

This repository does not include a frontend client, deployed contract IDs,
network configuration, or deployment scripts. The example below describes a
local Soroban test interaction, not a production payment flow.

The `spending-rules` contract evaluates a proposed amount but does not transfer
tokens or record the spend. The `transactions` crate currently exposes
configuration methods rather than transaction recording. Do not treat a
successful evaluation as an atomic payment authorization.

## Local test interaction

The crate tests register and initialize contracts in a Soroban test
environment, then use generated clients. The `setup_full` helper and
`payment_under_all_thresholds_passes_without_proof` test in
`contracts/spending-rules/src/test.rs` show the complete setup. The central
assertion is:

```rust
let result = rules_client.try_evaluate(&user, &groceries(&env), &50, &None);
assert_eq!(result, Ok(Ok(())));
```

Run this test with:

```bash
cargo test -p spending_rules payment_under_all_thresholds_passes_without_proof
```

This call passes only with the rule and spending-limit configuration set up by
the test. It verifies policy evaluation, not a token transfer or spend record.

## Proof-gated evaluations

The `zk-verifier` interface currently returns `false` for every submitted
proof. If a rule requires a proof, `spending-rules` returns
`ZkProofInvalid`. Do not configure production policy on the assumption that a
proof can be verified; see the [verifier security status](../contracts/zk-verifier/README.md).

## Before a network integration

Before deploying or building a client, maintainers must define and verify:

- Network and RPC endpoint selection.
- Deployed Wasm hashes and contract IDs.
- Asset contract addresses and issuer validation.
- Authorization and signer requirements for each method.
- Atomic policy-check, transfer, and spend-record semantics.
- Storage TTL, initialization, upgrade, and recovery procedures.
- Transaction simulation, resource limits, signing, and error handling.

No testnet or mainnet deployment is claimed by this guide.
