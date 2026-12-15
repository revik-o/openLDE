# ADR-0050: `wm_capabilities` lists each window action once it works

Date: 2026-12-15 · Status: accepted

## Context
`xdg_toplevel.wm_capabilities` tells toolkits which window actions the compositor supports; GTK 4
and others hide or disable their own maximize, minimize and fullscreen controls for actions not
listed. Since T-1027 the list has been empty because none was implemented, and
`xdg_toplevels.rs::initial_configure_advertises_no_unimplemented_capabilities` asserts that.
T-1029 makes maximize work, so an empty list would hide the apps' own maximize (Q-0083).

## Decision
The compositor advertises a capability in the same task that makes the action work: T-1029 adds
`maximize`, T-1030 `minimize`, T-1033 `fullscreen`; `window_menu` waits for the window menu. The
test keeps its name and intent (nothing unimplemented is listed) and expects exactly the
implemented set; each of those tasks extends the expected list.

## Consequences
Apps show their own maximize button and shortcut, which the T-1029 manual check uses. The test
is rewritten in T-1029 through this record (Q-0083 A).

## Alternatives
Keep the list empty until minimize and fullscreen exist (Q-0083 B): rejected, apps would hide
a working maximize for several tasks.
