# Workspace Inventory

The root `Cargo.toml` declares 39 workspace members. The checked-in source
tree also contains modules and manifests that are not part of that workspace.
They are not built or tested by root `cargo --workspace` commands.

| Path | Current state | Follow-up |
|---|---|---|
| `contracts/rate-limiter/src/lib.rs` | Rust source only; no crate manifest. | Decide whether to remove as obsolete or define a crate and tests. |
| `contracts/savings-challenge/src/lib.rs` | Rust source only; no crate manifest. | Decide whether to remove as obsolete or define a crate and tests. |
| `contracts/wallet-status/src/` | Rust source and tests only; no crate manifest. | Decide whether to restore as a workspace crate or remove as obsolete. |
| `contracts/tests/chunk_version_test.rs` | Integration-test source without a Cargo target. | Move into an owning crate's test target or create a deliberate integration-test crate. |
| `contracts/rag/src/Cargo.toml` | Nested manifest outside the root workspace; duplicates the `rag` package name. | Remove or document only after confirming intended build ownership. |
| `contracts/rag/src/chunks.rs` | Not declared by the active RAG crate; file is wrapped in Markdown fences. | Decide whether to complete and integrate the chunk module, or remove it. |

These findings do not establish that the source-only modules are correct,
deployable, or safe. Avoid adding them to the workspace without resolving
package identity, interfaces, storage, and tests.

## Verification

Workspace membership and tracked manifests were compared against the root
manifest. Cargo metadata and compilation were unavailable because the current
environment does not contain Cargo or rustc.
