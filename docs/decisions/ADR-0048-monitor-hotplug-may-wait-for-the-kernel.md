# ADR-0048: Monitor hotplug may wait for the kernel's connector probe and modeset

Date: 2026-12-14 · Status: accepted

## Context
The compositor thread never waits (plan, firewall 1). T-1136 lights and darkens DRM screens when
monitors are plugged in or out. Review rounds 1 and 2 found that every correct way to read a
changed connector can wait in the kernel: a forced probe reads the EDID over DDC, an unforced
read returns a stale mode list on some drivers (i915 HDMI) and `drm-ffi` forces a probe anyway
when a port's mode cache is empty. Smithay's first atomic modeset of a new screen and the commit
that disables a removed one are blocking. niri, cosmic-comp and KWin also probe and modeset on
their main thread when a monitor changes.

## Decision
On a udev change event and on VT resume, the DRM backend reads connectors with a forced probe,
as at startup, and lights or darkens screens with Smithay's blocking commits on the compositor
thread. This is the one accepted exception to the no-wait rule: it happens only when the user
plugs, unplugs or switches back to the session, and lasts tens of milliseconds per changed port.
Frame submission, input and client dispatch keep the no-wait rule.

## Consequences
Mode lists are fresh after a monitor swap, so ADR-0043's largest mode and fastest refresh hold.
Input may pause for a moment while a monitor is plugged in. A DRM thread of its own, if
measurements ever show a noticeable stall, is a separate task.

## Alternatives
Unforced reads on hotplug (T-1136 round 1): rejected, stale modes on i915 HDMI and not truly
unforced in `drm-ffi`. Probing on a worker thread: rejected for M1, the DRM master file
descriptor and Smithay's `DrmDevice` belong to the compositor thread; revisit with measurements.
