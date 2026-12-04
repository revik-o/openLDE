---
name: smithay-patterns
description: Lead and implementer skill for Smithay work. Adding a protocol, render elements, damage tracking and the compositor thread rules, with links to Smithay docs and niri code.
---

# Smithay patterns

Read `docs/research/smithay.md` for the pinned version and its decision record first.

## Thread rules

- The compositor runs on one calloop event loop. Nothing on it may block: no file reads, no
  D-Bus calls, no network, no `sleep`.
- Slow work goes to the services runtime (tokio) and comes back as a calloop channel message.
- Code that mutates Smithay state never runs inside `catch_unwind`.

## Adding a protocol

1. Find the handler trait and delegate macro in Smithay's `wayland` module
   (https://docs.rs/smithay/latest/smithay/wayland/index.html).
2. Create the global in the state constructor with the protocol's `*State::new::<State>()`.
3. Implement the handler trait for the state type in its own file in `crates/compositor`.
4. Call the `delegate_*!` macro for the state type next to that implementation.
5. Add a headless protocol test with a real test client in `crates/end_to_end_testing`.

Reference implementations: niri (https://github.com/YaLTeR/niri/tree/main/src/protocols and
src/handlers), cosmic-comp (https://github.com/pop-os/cosmic-comp/tree/master/src/wayland),
Smithay's anvil (https://github.com/Smithay/smithay/tree/master/anvil).

## Rendering

- Every visible thing is a render element; shell surfaces are texture elements uploaded from
  the shell UI buffers, one layer per surface.
- Use Smithay's `OutputDamageTracker` so a frame redraws only damaged regions.
- Keep element ids stable across frames, otherwise damage tracking redraws everything.
- Direct scanout: fullscreen client buffers go to a plane when the DRM compositor accepts them.

## Licences

niri is GPL-3.0-or-later and cosmic-comp GPL-3.0-only; both may be reused with credit. Record
reused code in `REUSE.toml` with the original copyright line.
