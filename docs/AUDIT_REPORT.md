# Initial Repository Assessment

**Assessment date:** 2026-12-08  
**Audited checkout:** `a82a226` (the public
`backup-main-before-rollback-2026-11-12` tip). The local workspace labels this
commit `main`, while the public remote advertises `main` at `729ee77`; the
remote refs were verified independently.  
**Status:** Initial static assessment; remediation and verification status are
recorded below and in [PROJECT_REPORT.md](PROJECT_REPORT.md).

## Executive summary

The repository is a 39-member Rust/Soroban workspace pinned to
`soroban-sdk = 22.0.0`. It contains financial contract building blocks, but
not a complete payment application or an atomic transaction executor.
Documentation overstated the verifier's security properties and some
workspace/source inventories were stale.

The confirmed high-severity issue was the `zk-verifier` implementation: it
compared a public hash commitment supplied by the caller instead of verifying
that a proof satisfied the circuit. A caller could calculate the commitment.
The verifier did not bind the proof to an amount or spending limit. This has
been remediated by disabling proof acceptance and failing closed. As a result,
proof-required evaluations now reject submitted proofs; a sound verifier is
still required before that functionality can be enabled.

Implementation completeness is uneven. For example, `contracts/token/src/lib.rs`
contains placeholder method bodies, while `batch-payment` and `transactions`
currently expose admin-controlled stored-value methods rather than the
token-transfer and transaction-recording behavior described by older docs.
These are not safe to treat as completed financial features.

No live deployment or payment bypass was confirmed. The spending-rules
evaluator is read-only, and no payment executor consuming its result was found
in the repository. Rust validation commands could not be run because the
environment has no Rust toolchain.

## Repository and toolchain

- Language: Rust, edition 2021.
- Soroban dependency: exact `soroban-sdk = 22.0.0`.
- Rust minimum version: not declared; no `rust-toolchain.toml` is tracked.
- Workspace members: 39 contract crates.
- Tracked Cargo manifests: 39 workspace manifests, the root manifest, and an
  additional nested manifest at `contracts/rag/src/Cargo.toml` that is not a
  workspace member.
- `Cargo.lock` contains 229 package entries. The reviewed package sources use
  the crates.io registry or workspace paths; no Cargo git dependency or
  repository `build.rs` was found.
- No Stellar network configuration, deployment scripts, or required
  environment variables were found.

## Architecture and coverage boundaries

Most workspace crates expose a Soroban contract entry point and keep types,
storage, validation, and tests within that crate. The `shared` crate provides
common utilities. The spending-rules evaluator is the clearest active
cross-contract composition: it calls the category, limit, and verifier
contracts. Its checks do not transfer tokens or record the proposed spend.

The following tracked source is outside the root workspace and is not built by
`cargo --workspace`:

- `contracts/rate-limiter/src/lib.rs`
- `contracts/savings-challenge/src/lib.rs`
- `contracts/wallet-status/src/lib.rs` and `src/test.rs`
- `contracts/tests/chunk_version_test.rs`
- `contracts/rag/src/chunks.rs` (not declared as a RAG module)

The first three directories have no `Cargo.toml`; the integration-test
directory has no Cargo target. `contracts/rag/src/chunks.rs` includes Markdown
code fences and is not wired into the active crate. These are inventory and
validation gaps, not evidence that the modules are production-ready.

## Security findings and source-history review

| # | Severity | Finding | Evidence / status |
|---|---|---|---|
| 1 | High | Forged proof data could satisfy the old verifier's public-hash check. | The old implementation at `contracts/zk-verifier/src/verification.rs:141-175` hashed attacker-controlled proof bytes, an address, and a public constant, then compared the result to a caller-supplied commitment. It did not verify circuit satisfaction or bind proof inputs to a transaction amount/limit. Fixed by returning `false` for every proof and adding a forged-proof regression test. |
| 2 | Medium | Test source in `multisig` was syntactically corrupted. | Commit `4926fec` introduced malformed Rust tokens and two control bytes in `contracts/multisig/src/test.rs`. The test source has been repaired; it still needs execution with a Rust toolchain. |
| 3 | Low | RAG chunk source is malformed and not part of the compiled crate. | `contracts/rag/src/chunks.rs` begins/ends with Markdown fences and has no module declaration in the active crate. Recorded for a separately scoped integration decision. |
| 4 | Informational | A historic `wallet-status` revision had a control byte. | The old blob was corrected in commit `654f535`; the current file at the audited checkout is clean. |
| 5 | Informational | Feature documentation overstated implemented behavior. | The `batch-payment` README described token transfers that are absent from its public contract methods; `transactions-architecture.md` described a write-after-policy-check flow not implemented by `transactions`. Both documents now state the actual status. |
| 6 | High | A file named `public/fonts/fa-solid-500.woff2` contained an obfuscated JavaScript loader rather than a font. | Static inspection found dynamic `eval`, retrieval of remote content, and detached process creation; no repository reference to the file was found. It was introduced in merge commit `875f8747982ee8992756b3d386604c4a94c2fdee` (PR #1418, authored by Uyoxy), and is absent from both merge-parent trees. It is present at backup tip `a82a226` and absent at public `main` tip `729ee77`. The file has been removed from this checkout. This does not establish who inserted it or whether it was executed. |

The previously supplied marker strings (`rmcej%otb%`, `Cot%3t=shtP`,
`_$_1e42`) were absent from all 604 unique blobs reachable from the fetched
remote branches. The fetched clone was not shallow and had 287 reachable commits across the two
advertised branch tips. No tags or unreachable objects were available. This
cannot inspect deleted server-side or already garbage-collected commits.

The current checkout contains Font Awesome assets under `public/fonts/`.
After removal of the mislabeled JavaScript file above, the remaining checked
EOT/TTF/WOFF/WOFF2 and SVG files identify as font/vector formats. Their
provenance and license were not independently verified. No suspicious
`setup.js`, `api.js`, `.lfk`, `.llf`, or workflow-injected script was found in
the inspected history. There is no evidence in this review that the removed
file was automatically executed; determine whether it was run before treating
any affected build or developer environment as compromised.

## Dependencies and CI

The manifest pins Soroban SDK `22.0.0` and `ed25519-dalek = 2.2.0`.
Transitive dependencies are locked in `Cargo.lock`. No `build.rs` or git
dependency was found. A dependency advisory check was not completed because
Cargo and `cargo-audit` are unavailable in the environment.

The sole workflow, `.github/workflows/contract-ci.yml`, runs formatting,
Clippy, workspace tests, a WASM build, and `cargo audit`. Its action references
use version tags, and it previously lacked explicit token permissions. The
workflow now grants only `contents: read`; action tags have not been replaced
with commit SHAs because their revisions were not verified.

## Documentation and project hygiene

- Root docs described the fake hash-binding verifier as cryptographic proof
  verification. This has been corrected to state the verifier is disabled.
- `docs/workspace-inventory.md` inaccurately described `wallet-status` as a
  crate with its own manifest; the actual source-only directories are listed
  above.
- The repository declares MIT in Cargo metadata but had no tracked `LICENSE`.
- No tracked `SECURITY.md` or `CODE_OF_CONDUCT.md` existed.
- `docs/UPGRADE_GOVERNANCE.md` and `docs/hash-security.md` contain
  ProofStell-specific or unverified descriptions that need reconciliation
  with this Soroban repository.

## Verification limitations

The following could not be executed because `rustc`, `cargo`, `rustfmt`, and
`rustup` are not installed:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo check --workspace`
- `cargo build --workspace`
- `cargo build --workspace --target wasm32-unknown-unknown --release`
- `cargo audit`

No testnet or mainnet deployment was attempted. See
[PROJECT_REPORT.md](PROJECT_REPORT.md) for completed work, exact validation
results, and remaining tasks.
