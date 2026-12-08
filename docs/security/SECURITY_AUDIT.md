# Security Review

## Status and scope

This is a static review of the StellarSpend Soroban workspace at commit
`a82a226` and its reachable public branch history as fetched on 2026-12-08.
It is not an independent audit, formal verification, or deployment assessment.
No contracts were deployed and no Stellar network was contacted; public GitHub
refs were fetched for history review.

The detailed code review focused on the spending-rules/verifier composition
and representative payment/token modules; workspace manifests and inventory,
the tracked GitHub Actions workflow, current tracked binary/source anomalies,
and available branch history were also inspected. This was not a line-by-line
formal audit of all 39 crates. Build and test execution was not possible in
the review environment because `rustc`, `cargo`, `rustup`, and `rustfmt` are
unavailable.

## Confirmed finding

| # | Severity | Location | Finding | Status |
|---|---|---|---|---|
| 1 | High | `contracts/zk-verifier/src/verification.rs` (old implementation, lines 141-175) | A caller could construct a proof whose public SHA-256 commitment matched attacker-chosen bytes. This was not a proof of circuit satisfaction and did not bind the proof to an amount or spending limit. | Remediated by making verification fail closed; every submitted proof now returns `false`. |
| 2 | High | `public/fonts/fa-solid-500.woff2` (removed; one-line source) | The file was JavaScript rather than a WOFF2 font. Its obfuscated source contains dynamic evaluation, remote-content handling, and detached process creation; no reference to it was found elsewhere in the tree. | Removed from this checkout. It was introduced in merge `875f8747982ee8992756b3d386604c4a94c2fdee` (PR #1418, authored by Uyoxy), absent from both merge parents, present on backup tip `a82a226`, and absent from public `main` tip `729ee77`. This history does not identify who inserted it or prove execution. |

`spending-rules` calls this verifier when a rule requires a proof. It therefore
rejects those evaluations with `ZkProofInvalid`. The repository does not
contain a payment executor that consumes successful evaluations and
atomically records the spend, so a direct in-repository payment bypass was
not confirmed. The former verifier nevertheless violated its advertised
security contract and could not safely authorize any downstream consumer.

**Required follow-up:** integrate a sound, independently reviewed verifier
whose public inputs bind the user, amount, asset, policy, and applicable limit.
Do not re-enable proof acceptance by adding a constant or hash comparison.

## Other review observations

- The root workspace declares Soroban SDK `22.0.0`, Rust edition 2021, and no
  `rust-version`. It has 39 workspace members. Three directories contain
  source without Cargo manifests; the workspace does not compile them.
- `contracts/rag/src/chunks.rs` is a tracked Rust file with Markdown fences and
  is not declared as a module in the active RAG crate.
- The `multisig` test module had syntax corruption introduced by commit
  `4926fec` (including two control bytes); the test source has been repaired.
- An older `wallet-status` revision in history contained a leading backspace;
  a later commit corrected it. The current tracked file is clean.
- The remaining binary assets under `public/fonts/` identify as Font Awesome
  font files or SVG vectors. The mislabeled JavaScript loader was removed.
  Their provenance/license was not independently verified.
- The checked workflow uses read-only build/test operations and now declares
  explicit `contents: read` token permissions.
- No `build.rs` files or Cargo git dependencies were found. Cargo registry
  dependency advisories could not be checked locally without Cargo/cargo-audit.
- Public GitHub refs advertised `main` and
  `backup-main-before-rollback-2026-11-12`; no tags were advertised. No
  unreachable commit objects were available in the fetched clone. This cannot
  reveal commits already deleted or garbage-collected by the hosting service.

## Deployment guidance

Do not use the proof-verifier interface as an authorization control. Review
each contract's authorization and storage/TTL behavior for the exact intended
deployment, and test all cross-contract flows on a local Soroban environment
before considering a network deployment. No testnet or mainnet deployment is
claimed.
