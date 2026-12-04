---
name: shell-ui-patterns
description: Implementer skill for the dock, start menu and popups. Adding a widget or popup with theme tokens, panic boundaries and snapshot tests.
---

# Shell UI patterns

The shell UI lives in `crates/shell_interface` and is painted into pixel buffers that the
compositor uploads as textures. Read `docs/decisions/` for the UI toolkit decision first.

## Adding a popup

1. Find the canvas in `app-refs/` for both themes, for example
   `DE with opened sound menu.png` and `DE with opened sound menu — Dark.png`.
2. Take every colour, radius, spacing and text style from `openlde_theme`; never write a
   literal colour or size in shell code. A missing token is a task for the theme crate.
3. The popup's state is a plain struct built from service events; the view is a pure function
   from state and theme to widgets.
4. Layout and painting run inside the panic boundary: on a panic the popup resets to its empty
   state and logs the error.
5. Add a snapshot test rendering the popup offscreen in light and dark and compare it with the
   approved images.

## Interaction

- Each control sends a command to the service that owns the state, then shows the state the
  service reports back. A control that only changes its own look is a bug.
- Popups close on outside click and on Escape; keyboard focus moves into the popup.
