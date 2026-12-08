# Contributing to StellarSpend Contracts

Thanks for helping improve the Soroban workspace. Follow the
[Code of Conduct](CODE_OF_CONDUCT.md). Keep changes focused,
preserve existing contract interfaces where possible, and describe storage and
authorization consequences in the pull request.

## Development setup

- Install Rust stable and Cargo.
- Add the `wasm32-unknown-unknown` target with
  `rustup target add wasm32-unknown-unknown`.
- Clone the repository and work from its root Cargo workspace.

The workspace pins `soroban-sdk` to `22.0.0`. No Rust minimum version,
deployment environment, secrets, or network configuration is currently
declared.

## Before opening a pull request

Run these commands and include their exact results in the pull request:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check --workspace
cargo build --workspace
cargo build --workspace --target wasm32-unknown-unknown --release
cargo audit
```

The repository's CI performs formatting, Clippy, tests, a WASM build, and a
dependency audit. If a command cannot run in your environment, say so; do not
report it as passing. Root workspace commands do not cover the
source-only/unwired paths documented in
[`docs/workspace-inventory.md`](docs/workspace-inventory.md).

## Contract changes

- Authenticate callers before privileged state changes.
- Validate user-controlled values and use checked arithmetic for amounts,
  limits, counters, and timestamps.
- Treat cross-contract calls and asset identifiers as trust boundaries.
- Explain changes to storage keys, TTL behavior, public methods, events, and
  errors. Do not silently change existing contract data layouts.
- Add focused tests for authorization, failure paths, boundary values, and
  externally observable behavior.
- Do not add credentials, private keys, funded account secrets, or generated
  deployment artifacts.
- Do not represent read-only policy evaluation as an atomic payment or spend
  recording operation.
- Do not enable `zk-verifier` proof acceptance without a sound, independently
  reviewed verifier and tests binding proofs to their public transaction
  inputs.

## Documentation and reporting

Update directly related documentation. Pull requests should list affected
crates, explain the reason for the change, provide exact validation commands
and outcomes, and identify any behavior or compatibility change.

## Ownership map

| Crate | Responsibility |
|---|---|
| spending-policy / spending-rules / spending-limits / spending-categories | Spending policy configuration and checks |
| budget / budget-allocation | Budget periods and allocations |
| savings / savings-goals | Savings state and milestones |
| escrow / escrow-v2 | Conditional and disputed-fund modules |
| multi-currency-wallet / currency-conversion | Asset-related modules |
| transactions / recurring-payment / subscription / batch-payment / batch-transfer | Transaction and payment building blocks |
| rewards / batch-rewards | Rewards modules |
| token / treasury / fee | Protocol economics modules |
| governance / delegation / multisig / timelock | Governance and authorization modules |
| access-control / audit / pausable / compliance | Security and compliance modules |
| merchant-tagging / notification / activity-feed / rag / lms | Application-facing state |
| cross-contract / shared | Composition examples and common utilities |
| zk-verifier | Fail-closed interface; not a sound proof verifier |

This map describes repository organization, not production readiness or
deployment status.
