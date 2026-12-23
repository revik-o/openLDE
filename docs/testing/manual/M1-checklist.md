# M1 manual checklist

Build: `main` at fc89d2c5 · Requested: 2026-12-23 · Expected time: 30 to 40 minutes

How to start:
1. Close your work, then in a terminal at the repository root run
   `sudo tools/install_developer_session` (it builds a release binary, installs it as
   `/usr/local/bin/openlde` and adds an openLDE entry to `/usr/share/wayland-sessions/`;
   `sudo tools/install_developer_session --remove` takes it away again).
2. Log out, pick **openLDE** in the display manager, log in.
3. If anything hangs: Ctrl+Alt+F3 gives a text console; `pkill -TERM openlde` there returns to
   the display manager. Each session writes a new log,
   `~/.local/state/openlde/logs/session-<time>.log`; the newest is
   `ls -t ~/.local/state/openlde/logs/* | head -1`.

Shortcuts in M1: Super+Return opens a terminal, Super+Q closes the focused window,
Super+Shift+Escape ends the session, Ctrl+Alt+F1..F12 switch consoles. There is no dock, menu,
wallpaper or minimize yet (M2); start other programs from the terminal.

| # | Check | Expected | Result | Note |
| --- | --- | --- | --- | --- |
| 1 | Log in to openLDE from the display manager | Within about a second the laptop panel shows the dark desktop and the pointer; no flicker or black frames afterwards | | |
| 2 | From the terminal of check 3: `head "$(ls -t ~/.local/state/openlde/logs/* \| head -1)"` | The panel's mode and refresh are named; the refresh is the highest your panel offers; `time to first frame` appears after you end the session (check 16) | | |
| 3 | Super+Return | A terminal opens in front with a compact dark title bar, rounded corners and a soft shadow; typing goes into it | | |
| 4 | Move the touchpad, click, two-finger scroll in the terminal | The pointer follows smoothly; clicks and scrolling work; the pointer becomes a text beam over the terminal | | |
| 5 | In the terminal run `firefox &` (or your browser) and open a few pages, a video and a page with animations | The browser opens with its own title bar, renders smoothly, video plays without stutter | | |
| 6 | Drag windows by their title bars; click a window behind another | Windows follow the pointer and stop on release; a click raises and focuses the window; the focused window's shadow is larger | | |
| 7 | Resize the terminal and the browser from each edge and corner | The cursor changes over edges; the window resizes with the pointer, without stretching | | |
| 8 | Maximize the terminal with its button, then with a double click on the title; restore each way | It fills the panel with square corners; restoring brings back its old size and place | | |
| 9 | F11 in the browser, then F11 again | The page covers the whole panel with no title bar; F11 restores it | | |
| 10 | A fullscreen video (`mpv --fs <file>` or the browser's fullscreen player) | Plays smoothly, without tearing or dropped frames. (Optional, for direct scanout: start the session from a text console with `OPENLDE_LOG=debug openlde --drm`; the log then says `primary plane candidate changed`.) | | |
| 11 | Open a second terminal, copy text in one and paste it in the other | The text arrives | | |
| 12 | Super+Q on the focused window | That window closes, the other stays | | |
| 13 | Ctrl+Alt+F3, then Ctrl+Alt+F1 (or the console your session is on) | The text console appears; going back restores the desktop with all windows, and input still works | | |
| 14 | If you have an external monitor: plug it in, drag a terminal across, unplug it, plug it in again | The monitor lights at its best mode; no window is lost when it goes away | | |
| 15 | Shake the pointer quickly left and right | The pointer grows for a moment so you can find it | | |
| 16 | Super+Shift+Escape | The session ends and the display manager comes back; the log ends with `time to first frame`, `frame times` and `memory use` lines | | |
| 17 | Log in to your usual desktop again | It works as before (openLDE changed nothing outside its own files) | | |

Demo video: docs/testing/demos/M1.webm (made from the VM scenario `m1_demo`).

Performance numbers measured in the VM and nested: docs/testing/performance/M1.md. If you can,
paste the three lines from check 16 into the Note column of row 16, so the M1 report gains the
real laptop numbers.
