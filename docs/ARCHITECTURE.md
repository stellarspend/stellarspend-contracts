# Architecture

## Workspace shape

The root `Cargo.toml` defines a Rust 2021 workspace with 39 contract crates.
Each workspace member is intended to compile to native test code and
`wasm32-unknown-unknown`; the pinned SDK dependency is `soroban-sdk = 22.0.0`.
`contracts/shared` holds reusable utilities. Most other crates expose a
contract entry point and keep domain types, storage, validation, and tests
close to that entry point.

The root workspace does not include every Rust source file in the repository.
`contracts/rate-limiter`, `contracts/savings-challenge`, and
`contracts/wallet-status` have source directories without a `Cargo.toml`.
`contracts/tests/chunk_version_test.rs` is outside a Cargo test target.
`contracts/rag/src/chunks.rs` is not declared as a module by the RAG crate.
These files are not validated by `cargo --workspace`; see
[workspace inventory](workspace-inventory.md).

## Main components

| Area | Workspace crates | Role |
|---|---|---|
| Spending policy | `spending-policy`, `spending-rules`, `spending-limits`, `spending-categories` | Store policy/rule state and perform category and amount checks. |
| Planning | `budget`, `budget-allocation`, `savings`, `savings-goals` | Represent budgets and savings-related state. |
| Settlement-related crates | `batch-payment`, `batch-transfer`, `currency-conversion`, `multi-currency-wallet`, `recurring-payment`, `subscription`, `escrow`, `escrow-v2`, `transactions` | Separate crates with varying implementation completeness; some currently expose configuration-only scaffolds. |
| Protocol controls | `access-control`, `audit`, `compliance`, `delegation`, `fee`, `governance`, `multisig`, `pausable`, `timelock`, `token`, `treasury` | Provide independent control and protocol modules. |
| Application records | `activity-feed`, `merchant-tagging`, `notification`, `rag`, `lms` | Store application-facing or retrieval-related data. |
| Shared and verification | `shared`, `cross-contract`, `zk-verifier` | Reusable types/utilities, composition examples, and a fail-closed verifier interface. |

This table describes crate organization, not a fully connected transaction
pipeline. Contract presence does not imply that another crate invokes it.
For example, `batch-payment` currently exposes only an admin-gated stored
value; it does not transfer tokens. The `token` crate's public methods are
stubs. Review source, not crate names or README feature claims, to determine
what is implemented.

## Current cross-contract path

`spending-rules` evaluates a proposed amount by:

1. Rejecting non-positive amounts and loading the user's rule.
2. Requiring a proof above the configured threshold and calling
   `zk-verifier`.
3. Reading weekly category spend and checking the projected sum with checked
   arithmetic.
4. Calling `spending-limits` to check the configured per-asset limit.

The current verifier rejects every submitted proof. An evaluation requiring a
proof therefore fails closed with `ZkProofInvalid`. Rules that do not require a
proof still perform the other checks. Evaluation is read-only: it does not
record the proposed spend or execute a token transfer. An application must not
use a successful evaluation as an atomic payment authorization without a
separate transaction executor that prevents check/use races. Although separate crates
contain token-transfer code, no path was identified that composes those
transfers with spending-rules evaluation and atomic spend recording.

## Storage and authorization

Contracts use Soroban instance, persistent, or temporary storage according to
their own key definitions. There is no single repository-wide storage policy;
each contract's `storage.rs` and public methods must be reviewed for
authorization, TTL extension, and migration behavior. Configuration and
user-record access are not interchangeable trust domains.

Soroban authorization is enforced through host authorization calls such as
`require_auth`. Cross-contract calls are explicit invocation points and
should be treated as trust boundaries. Callers must validate the target
address, expected return type, and failure behavior for their intended
deployment.

## Build and verification

Use the commands in the root [README](../README.md) to check formatting, run
Clippy and tests, and build native/WASM targets. A passing workspace command
does not validate source-only directories or imply successful deployment. The
repository has no deployment scripts or environment configuration.
