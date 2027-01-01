# Competing takeover model

Run `rustc --edition 2021 --test models/fabric_epochs.rs -o epochs && ./epochs --nocapture`.

Three candidates, four transfers, one fixed input. Exhaustively enumerate the reachable states of the atomic step model. A takeover needs an observation of the exact parent epoch and owner. A crash clears the local observation. A negative control disables guard enforcement and must produce a stale takeover.

Separately, seeds 1 through 4096 each schedule 128 ticks. A directed connectivity mask admits proposals with one bidirectional peer. The queue injects delay, drops, duplicates and out-of-order delivery. The mask gates submission only. Delayed accepted operations may execute later. After dropping outstanding messages a healthy owner retries from authority. These are abstract events, not elapsed time or live packet counts.

Assume atomic authority operations, immutable input and durable idempotent payment. This does not establish consensus, receiver deduplication, unbounded liveness or actual network behavior.
