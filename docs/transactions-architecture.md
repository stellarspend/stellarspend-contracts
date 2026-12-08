# Transaction Flow Status

## Current implementation

The earlier version of this document described a transaction-recording flow
that the current contract code does not implement. At the audited revision,
`contracts/transactions/src/lib.rs` exposes only admin initialization,
an admin-gated non-negative stored value, and a getter. It does not record
transactions or call `spending-rules`.

The `spending-rules` contract performs read-only policy and limit checks. It
does not transfer tokens, record a transaction, or atomically consume a
spending allowance. Separate token-transfer code in other crates is not
connected to this evaluation path.

## Required design before describing a complete flow

An implemented transaction flow should define and test, in one Soroban
transaction:

1. Caller and token authorization.
2. Asset and issuer validation.
3. Policy, category, and limit evaluation.
4. Transfer behavior and failure/rollback semantics.
5. Spend and transaction-record updates.
6. Event semantics and replay/idempotency behavior.

Until that integration exists and is covered by cross-contract tests, treat
transaction architecture and payment features described in older crate
documentation as proposals rather than implemented behavior.
