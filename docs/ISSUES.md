# Contributor-Friendly Development Tasks

These are proposed repository tasks based on the current assessment. They are
not GitHub issues and are not claims that the work is already in progress.

## 1. Integrate a sound ZK verifier

**Problem:** `zk-verifier` currently fails closed because its former public-hash
check did not prove circuit satisfaction.  
**Proposed solution:** Select a Soroban-compatible, reviewed proof system and
implement verification against a pinned verifying key. Define public inputs
binding the proof to the user, transaction amount, asset, policy, and limit.  
**Acceptance criteria:**

- An independent cryptographic review approves the design and implementation.
- Adversarial tests reject forged proofs and replay across users, amounts,
  assets, policies, and limits.
- No production path accepts proofs before verification succeeds.
- Resource/gas limits and verifier-key provenance are documented.

**Labels:** `security`, `rust`, `stellar`, `soroban`, `testing`  
**Difficulty:** Hard

## 2. Add an atomic payment execution flow

**Problem:** Spending-rule evaluation is read-only and does not transfer tokens
or record the proposed spend, so a successful check is not an atomic payment
authorization.  
**Proposed solution:** Design an executor that composes policy checks, token
transfer, and spend recording in one Soroban invocation/transaction, with
explicit rollback and authorization semantics.  
**Acceptance criteria:**

- A repeated or concurrent invocation cannot spend beyond the configured cap.
- Insufficient-balance, unauthorized, and downstream-contract failures leave
  no partial spend record.
- Integration tests cover success, failure, and boundary cases.
- Asset issuer and authorization assumptions are documented.

**Labels:** `security`, `rust`, `stellar`, `soroban`, `testing`  
**Difficulty:** Hard

## 3. Resolve source directories outside the workspace

**Problem:** `rate-limiter`, `savings-challenge`, and `wallet-status` contain
source without crate manifests; `contracts/tests` has no Cargo test target.  
**Proposed solution:** For each path, decide whether it is supported. Add a
manifest and meaningful tests only when its API and ownership are clear;
otherwise remove it through a separately reviewed change.  
**Acceptance criteria:**

- Every retained source module is built and tested by an intentional target.
- The root workspace and documentation accurately list supported crates.
- No duplicate crate names or accidental nested package manifests remain.

**Labels:** `help wanted`, `rust`, `testing`, `documentation`  
**Difficulty:** Medium

## 4. Integrate or retire RAG chunk registration

**Problem:** `contracts/rag/src/chunks.rs` is not wired into the active crate
and contains Markdown fences; a nested `Cargo.toml` duplicates the `rag`
package name.  
**Proposed solution:** Decide whether chunk registration is a supported API.
If so, clean the source, wire it intentionally, validate ownership/version
checks, and add tests; otherwise remove the dead source and nested manifest.  
**Acceptance criteria:**

- Exactly one intentional RAG crate manifest is used by the workspace.
- The module compiles and has tests for authorization, duplicate chunks,
  missing/revoked documents, version mismatch, and metadata bounds.
- Any public interface/storage impact is documented.

**Labels:** `rust`, `soroban`, `testing`, `help wanted`  
**Difficulty:** Medium

## 5. Add storage TTL and expiration coverage

**Problem:** Storage use varies by contract and the repository has no
workspace-wide evidence that persistent entries are extended or expire as
intended.  
**Proposed solution:** Inventory persistent/temporary storage keys and add
targeted Soroban tests for their TTL/expiration lifecycle.  
**Acceptance criteria:**

- Each persistent user/config record has an explicit lifecycle policy.
- Tests cover expiration, extension, and access after expiry where applicable.
- Documentation describes migration and recovery expectations.

**Labels:** `stellar`, `soroban`, `testing`, `security`  
**Difficulty:** Medium

## 6. Replace token-contract stubs with a supported token integration

**Problem:** `contracts/token/src/lib.rs` contains placeholder method bodies
for initialization, metadata, mint, burn, and transfer; these methods do not
implement token behavior.  
**Proposed solution:** Decide whether StellarSpend will use this custom token
contract or the standard Stellar Asset Contract interface. Implement only the
selected model, with issuer/admin policy and checked supply/balance handling.  
**Acceptance criteria:**

- No placeholder body remains in a method presented as token functionality.
- Tests cover mint/burn authorization, zero/negative amounts, insufficient
  balance, successful transfers, and total-supply invariants.
- Integration tests cover the selected token interface without live-network
  funds.
- Asset issuer and trust assumptions are documented.

**Labels:** `stellar`, `soroban`, `rust`, `testing`  
**Difficulty:** Hard

## 7. Pin and document the CI toolchain and actions

**Problem:** The workflow uses floating action tags and the repository does
not declare a minimum Rust version.  
**Proposed solution:** Select a supported Rust toolchain and pin third-party
actions to reviewed full commit SHAs with readable version comments.  
**Acceptance criteria:**

- `rust-version` or a `rust-toolchain.toml` records the supported compiler.
- Every third-party action reference uses a verified full commit SHA.
- CI still runs formatting, Clippy, tests, audit, and the WASM build.
- Workflow permissions remain least-privilege.

**Labels:** `help wanted`, `rust`, `security`  
**Difficulty:** Medium

## 8. Publish contract interface and storage compatibility references

**Problem:** Public entry points, error codes, events, and storage-key changes
are not summarized in one versioned interface reference.  
**Proposed solution:** Document each workspace contract's methods, auth
requirements, events, errors, storage keys, TTL, and compatibility policy.  
**Acceptance criteria:**

- The reference is generated or checked against the source to avoid drift.
- Breaking ABI/storage changes require explicit migration notes.
- CI detects stale interface artifacts or documentation.

**Labels:** `documentation`, `rust`, `soroban`, `help wanted`  
**Difficulty:** Medium

## 9. Document a reproducible local and testnet deployment process

**Problem:** The repository has no deployment scripts or network-specific
configuration instructions.  
**Proposed solution:** Document safe local deployment first, then a testnet
process using externally supplied credentials and clearly separated
configuration.  
**Acceptance criteria:**

- Instructions identify prerequisites, network, contract order, initialization,
  and post-deployment checks.
- Secrets are supplied externally and never committed or printed.
- A testnet claim is made only after recording verifiable transaction and
  contract identifiers.
- Mainnet instructions are gated on independent review and explicit approval.

**Labels:** `documentation`, `stellar`, `soroban`, `help wanted`  
**Difficulty:** Medium
