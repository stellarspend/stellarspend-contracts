# `batch-payment`

## Current implementation status

Despite the earlier feature description, this crate does **not** implement
batch token transfers. Its current contract exposes only administrator
initialization, an administrator-controlled non-negative stored value, and a
read method. It does not define a payment list, call a token contract, or emit
payment events.

Do not use this crate to transfer tokens or represent a completed payment.
See `src/lib.rs` for the implemented interface. A real batch-payment feature
requires an explicit design, token integration, batch-size limits, authorization
and atomicity tests, and reviewed event semantics.

## Current public interface

- `initialize(admin)`: records the administrator and initializes the stored
  value to zero. The administrator must authorize the call.
- `set_value(admin, value)`: updates the stored value. The administrator must
  authorize the call, must match the configured administrator, and `value`
  must be non-negative.
- `get_value()`: returns the stored value, or zero when not initialized.

## Testing

Run the crate tests from the workspace root with:

```bash
cargo test -p batch_payment
```

Passing these tests does not establish token-transfer functionality; none is
currently implemented.
