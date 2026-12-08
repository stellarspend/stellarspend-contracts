# Unintegrated Source and Scaffolds

This list records source and contract modules that require validation before
being represented as complete product features. Workspace membership alone
does not imply production readiness.

## Outside the root Cargo workspace

- `contracts/rate-limiter/src/lib.rs`
- `contracts/savings-challenge/src/lib.rs`
- `contracts/wallet-status/src/`
- `contracts/tests/chunk_version_test.rs`

These paths lack a crate manifest or Cargo test target. See
[`docs/workspace-inventory.md`](docs/workspace-inventory.md) before deciding
whether to restore, integrate, or remove them.

## RAG chunk registration

`contracts/rag/src/chunks.rs` is not wired into the active RAG crate and is
surrounded by Markdown fences. It requires an explicit design and tests before
integration; it is not currently a supported contract entry point.

## Workspace crates

The workspace includes many independent contract modules. Their inclusion
does not prove an end-to-end payment flow exists. Review each crate's public
entry points, authorization, storage behavior, tests, and deployment
configuration before describing it as production-ready. In particular,
`zk-verifier` is intentionally fail-closed; proof-gated evaluations reject
submitted proofs until sound verification is implemented.
