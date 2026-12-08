# Project Audit and Improvement Report

**Date:** 2026-12-08  
**Audited base:** `a82a226` (`backup-main-before-rollback-2026-11-12`)  
**Scope:** Static repository, source-history, and configuration review plus
targeted remediation. This is not a formal verification or line-by-line audit
of all contracts.

## Executive summary

The checkout is a 39-member Rust/Soroban workspace pinned to `soroban-sdk
= 22.0.0`. It was not ready to be represented as a complete payment
application: the proof verifier accepted a caller-computable public hash
instead of verifying a proof, token contract methods include placeholders,
and several documented payment flows are not implemented. One tracked file
masquerading as a font was obfuscated JavaScript capable of evaluating remote
content and starting a detached Node process if executed.

The verifier now fails closed, the malformed multisig tests were repaired,
the mislabeled JavaScript file was removed, CI token permissions were
restricted, and project documentation was aligned with observed behavior.
No Rust build or test could be verified because the environment lacks the
Rust toolchain. No deployment was attempted.

## Initial condition

- The root workspace declares Rust edition 2021 and exactly pins
  `soroban-sdk = 22.0.0`; it does not declare `rust-version` or track a
  `rust-toolchain.toml`.
- There are 39 workspace members, 39 member manifests, the root manifest,
  and one nested RAG manifest outside the workspace.
- The RAG chunk file is malformed and not included in the active crate.
  Three other source directories and a test file are outside the root
  workspace / have no Cargo targets.
- The old verifier compared a SHA-256 commitment over caller-controlled
  values. It did not establish circuit satisfaction or bind proof inputs to a
  spend amount or limit.
- `contracts/token` contains placeholder method bodies. `batch-payment` and
  `transactions` do not implement the token-transfer / transaction-recording
  flows previously described in documentation.
- A `multisig` test file contained malformed Rust and control bytes.
- The tracked path `public/fonts/fa-solid-500.woff2` contained obfuscated
  JavaScript, not a font.
- The existing workflow did not set explicit token permissions.

## Security findings and remediation

| # | Severity | Finding | Action and residual risk |
|---|---|---|---|
| 1 | High | The old ZK verifier accepted a caller-calculable hash commitment as proof validation. It did not verify a circuit or bind proof inputs to transaction parameters. | Replaced acceptance with fail-closed `false`; added a forged-commitment regression test and updated dependent proof-required behavior and documentation. This intentionally disables proof-required successful evaluations until a sound verifier is independently reviewed. |
| 2 | High | `public/fonts/fa-solid-500.woff2` was an obfuscated JavaScript loader containing dynamic evaluation, remote-content handling, and detached process creation. | Removed from this checkout. The file first appears in merge `875f8747982ee8992756b3d386604c4a94c2fdee` (PR #1418, authored by Uyoxy); absent from both merge parents; present at backup tip `a82a226`, absent at public `main` tip `729ee77`. No repository reference or automatic execution path was found. This does not establish who inserted it or whether it was executed. Check build/developer environments for execution before considering credential rotation. |
| 3 | Medium | Corrupted `multisig` test source included malformed tokens and control bytes. | Repaired the test source. It still requires compilation and test execution. |
| 4 | Low | RAG chunk source is malformed and not compiled. | Documented as an out-of-workspace follow-up; no speculative implementation added. |
| 5 | Informational | Documentation overstated verifier, transaction, and payment capabilities. | Corrected descriptions and documented implementation limits. |

No evidence established a live payment bypass or deployment compromise. The
spending-rules contract is an evaluator, and no atomic payment executor
consuming its result was found. There is no evidence that the removed loader
was run. Do not infer malicious intent or attribution from a merge author
alone.

The provided malware markers were absent from the 604 unique blobs reachable
from the two fetched public branch tips. The fetched history contained 287
reachable commits. No tags or unreachable objects were available. This
cannot inspect deleted or garbage-collected server-side history. The
available public snapshots differed: public `main` was at `729ee77`, while
the backup branch was at `a82a226`; the audit checkout was based on the
backup snapshot.

## Improvements completed

- Disabled unsound proof acceptance and added a regression test for the
  caller-computable commitment.
- Updated spending-rules behavior and docs to make proof-required evaluation
  fail closed.
- Repaired malformed multisig test code.
- Removed the misleading JavaScript `.woff2` file.
- Restricted `.github/workflows/contract-ci.yml` to `contents: read`.
- Rewrote README and contract/developer documentation to match actual
  functionality and state limitations.
- Added audit and issue reports, architecture documentation, contribution,
  security, and code-of-conduct guidance; added an MIT license consistent
  with the Cargo metadata.
- Updated issue templates and the pull-request template.

## Files created, modified, and removed

**Created:** `CODE_OF_CONDUCT.md`, `LICENSE`, `SECURITY.md`,
`docs/AUDIT_REPORT.md`, `docs/ISSUES.md`, `docs/PROJECT_REPORT.md`.

**Modified:** `.github/ISSUE_TEMPLATE/bug_report.md`,
`.github/ISSUE_TEMPLATE/feature_request.md`,
`.github/pull_request_template.md`, `.github/workflows/contract-ci.yml`,
`CONTRIBUTING.md`, `DEAD_CODE_TICKETS.md`, `README.md`,
`contracts/batch-payment/README.md`, `contracts/batch-payment/src/lib.rs`,
`contracts/multisig/src/test.rs`,
`contracts/spending-rules/src/engine.rs`,
`contracts/spending-rules/src/lib.rs`,
`contracts/spending-rules/src/test.rs`,
`contracts/spending-rules/src/types.rs`,
`contracts/zk-verifier/README.md`, `contracts/zk-verifier/src/lib.rs`,
`contracts/zk-verifier/src/test.rs`,
`contracts/zk-verifier/src/verification.rs`, `docs/ARCHITECTURE.md`,
`docs/STELLAR_RESILIENCE.md`, `docs/UPGRADE_GOVERNANCE.md`,
`docs/gas-reference.md`, `docs/hash-security.md`,
`docs/integration_guide.md`, `docs/security/SECURITY_AUDIT.md`,
`docs/transactions-architecture.md`, `docs/workspace-inventory.md`,
`public/fonts/README.md`.

**Removed:** `public/fonts/fa-solid-500.woff2` (obfuscated JavaScript
masquerading as a font).

The pre-existing untracked `scan-copy/` clone was left untouched and is not
part of the project changes.

## Validation and actual results

| Command / check | Result |
|---|---|
| Marker scan across fetched refs and reachable blobs | Passed; none of the three supplied strings found in 604 unique blobs. |
| Branch/tag/reachability inspection | Two branch tips inspected; no tags or unreachable objects available in the fetched clone. |
| Static asset inspection | Identified the mislabeled JavaScript file; it has been removed. No execution or remote URL fetch was performed. |
| `git diff --check` | Passed after final report and removal edits; no whitespace errors. |
| Markdown relative-link check | Focused check of the audit/report documents passed. A repository-wide scan surfaced unresolved relative links in `contracts/access-control/QUICKSTART.md` and `contracts/batch-rewards/INDEX.md`; these pre-existing documentation issues are unrelated and were not changed. |
| `cargo fmt --all -- --check` | Not run successfully: `cargo: command not found` (exit 127). |
| `cargo clippy --workspace --all-targets -- -D warnings` | Not run successfully: `cargo: command not found` (exit 127). |
| `cargo test --workspace` | Not run successfully: `cargo: command not found` (exit 127). |
| `cargo check --workspace` | Not run successfully: `cargo: command not found` (exit 127). |
| `cargo build --workspace` | Not run successfully: `cargo: command not found` (exit 127). |
| `cargo build --workspace --target wasm32-unknown-unknown --release` | Not run successfully: `cargo: command not found` (exit 127). |
| `cargo audit` | Not run successfully: `cargo: command not found` (exit 127). |
| Testnet/mainnet deployment | Not attempted. |

No test coverage percentage is claimed. Rust compilation, formatting,
Clippy, tests, WASM compatibility, and dependency advisories remain
unverified.

## Completion checklist

- [x] Inspect manifests, workspace structure, contract sources, tests,
  workflow, docs, and available branch history.
- [x] Search the supplied markers across reachable history.
- [x] Fail closed on the confirmed unsound proof-verification behavior.
- [x] Remove the mislabeled obfuscated script from this checkout.
- [x] Repair the corrupted multisig test source.
- [x] Restrict workflow token permissions.
- [x] Correct key documentation and add requested project reports/guidance.
- [ ] Run Rust formatting, Clippy, tests, native build/check, WASM build, and
  dependency audit in an environment with the required toolchain.
- [ ] Implement and independently review sound proof verification before
  re-enabling proof acceptance.
- [ ] Decide whether source-only modules and incomplete token/payment
  contracts should be implemented, integrated, or explicitly retired.
- [ ] Establish whether the removed loader was ever executed in CI or
  developer environments.
- [ ] Perform deployment-specific review and test only after local build and
  integration tests pass.

## Recommended next steps

1. Install/use the project-compatible Rust and Soroban toolchain and execute
   every blocked command above; fix compilation failures before any appeal.
2. Resolve the divergent `main` and backup snapshots with maintainers before
   proposing or applying changes to the intended upstream branch.
3. Keep proof-required spending disabled until a sound verifier binds all
   required public inputs and has adversarial tests and independent review.
4. Investigate loader execution in CI/developer environments; rotate
   credentials only if exposure or execution warrants it.
5. Scope the genuine follow-up tasks in `docs/ISSUES.md`, especially atomic
   settlement, token implementation, and workspace coverage.
6. Reassess Soroban SDK/toolchain support, dependency advisories, asset
   provenance, and deployment configuration before requesting Drips Wave
   reconsideration. No testnet or mainnet deployment is claimed.
