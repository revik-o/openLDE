# ADR-0044: The decoration remap test forgets the mode recorded before the remap

Date: 2026-12-13 · Status: accepted

## Context
`decorations.rs::server_side_mode_survives_a_remap` reads the last decoration mode the client was
configured with. The client still holds the mode from before the remap, so the test passes even
when the compositor sends no new configure. The T-1126 review asked T-1078 to close this.

## Decision
The test calls `DecorationClient::forget_configured_mode` between the unmap and the remap, and
asserts the same values as before. Until T-1078 is implemented it fails, because the compositor
sends the next initial configure during the unmap and none for the commit that follows, so it is
ignored as T-1078's other new tests are (ADR-0019).

## Consequences
The test proves that the remap is configured server-side again. It does not run until the lead
enables it.

## Alternatives
A second test beside the old one: rejected, because the old assertion would add nothing.
