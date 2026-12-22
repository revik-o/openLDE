# ADR-0020: Title bars follow the UI kit and give way to client-drawn title bars

Date: 2026-12-04 · Status: accepted; sizes superseded by ADR-0028

## Context
No canvas in `app-refs/` shows a title bar drawn by the compositor; the Telegram canvas shows
Telegram's own. The human chose option A of Q-0010 and added that the title bar is hidden when
an application such as Telegram draws its own.

## Decision
Server-side title bars use the design variables: `surface/titlebar` for the bar, `text/*` for
the title and the UI kit's window controls, 40 px high, 24 px buttons whose centres are 28 px
apart, right-aligned as minimize, maximize and close. The compositor offers xdg-decoration and
honours the client's mode:
- a client that asks for server-side mode, or binds xdg-decoration without a preference, gets
  a title bar;
- a client that asks for client-side mode gets none;
- a client that never binds xdg-decoration draws its own decorations and gets none.
Fullscreen windows never have one (T-1033).

## Consequences
T-1021 tests that a client-side request is honoured, and T-1026 tests that windows in
client-side mode, and windows that never negotiate, have no title bar. When the design gains a
title bar canvas (option C), only the tokens in T-1022 change.

## Alternatives
Always draw a title bar: Telegram would show two. Force client-side mode everywhere: GTK 3
and Qt applications that rely on the compositor would have none.
