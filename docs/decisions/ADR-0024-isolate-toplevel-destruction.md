# ADR-0024: Test toplevel destruction while its surface is still alive

Date: 2026-12-05 · Status: accepted

## Context

T-1011 requires the window list to drop a mapped toplevel's record when its role is destroyed.
The original test dropped its entire test window, which destroyed both the toplevel and its
surface. Surface destruction already has its own cleanup path and acceptance test.

## Decision

In acceptance test 3, send `xdg_toplevel.destroy` and round-trip the client's event queue
while the `wl_surface` is still alive. Keep the assertions for removal of the record and its
geometry, and for preservation of the other mapped window. The lead assignment authorized
editing the test where the review finding is about its coverage.

## Consequences

The two acceptance tests exercise distinct destruction paths. The role-destruction case uses
the existing Wayland test client that can keep the surface alive.

## Alternatives

Dropping the whole test window allows the surface cleanup path to hide regressions in the
toplevel cleanup handler.
