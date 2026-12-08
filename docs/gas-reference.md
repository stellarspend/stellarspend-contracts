# Gas Benchmarking Notes

This repository does not currently contain measured gas values. Soroban
resource use depends on the protocol version, contract Wasm, storage footprint,
and input size. The earlier qualitative table was not supported by benchmark
results and should not be used to set transaction limits.

## Benchmark before deployment

For each deployed contract and supported call:

1. Record the contract Wasm hash, Soroban protocol version, and tool versions.
2. Measure representative, minimum, maximum, and adversarial input sizes using
   the intended network's transaction simulation.
3. Record CPU instructions, memory, read/write bytes, and ledger footprint.
4. Include cross-contract calls and storage TTL extension in the measurement.
5. Set application limits with headroom and re-run after contract or protocol
   upgrades.

No measured figures or production resource limits are asserted here. Do not
infer cost from the name of a crate or an unverified example.
