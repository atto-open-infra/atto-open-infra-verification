# Single handoff safety

Three fixed voters can certify two possible destinations for a single actor epoch. Voter availability may change at any time. Vote reservations survive restarts. A previously emitted vote remains usable when its signer is offline. A delivery can commit before cutover and replay after installation until acknowledgement.

Run TLC with Handoff.cfg. The CI negative control lowers the threshold to one and must find conflicting certificates. Assumptions include an atomic authority comparison, trusted admission, durable non-rollbackable state and a single atomic downstream receipt per message ID. A scheduler may defer any action indefinitely. There is no liveness or refinement claim. Compare [the signed process recovery test](https://github.com/atto-open-infra/atto-open-infra-conformance/pull/9).
