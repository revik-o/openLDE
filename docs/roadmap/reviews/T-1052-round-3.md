changes required:
1. crates/session/src/supervisor.rs:74 breaks the brief's one-minute backoff reset when a service crosses 60 seconds while doing synchronous file or network work in the poll that panics. The supervisor only records time up to the start of that poll. A probe that simulated 60.25 seconds of synchronous work observed a 1,001 ms retry delay with a configured reset delay of 500 ms. Measure elapsed service work at the panic boundary, before unwind cleanup.

follow-up:
1. crates/session/src/supervisor.rs:108 retains the nested payload if a service panics with a custom payload whose destructor itself panics with a non-string payload. A probe with an Arc in the nested payload confirmed that its reference survived shutdown while retries continued. This requires a service to construct both custom panics.
