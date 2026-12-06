changes required:

1. `crates/compositor/src/xdg_shell_handler.rs:147` breaks the brief’s per-window mode contract. When a mapped window requests `ClientSide`, the snapshot reports the new mode while the buffer committed under `ServerSide` is still in use. A headless client confirmed the early change both before acknowledging the configure and after acknowledging it without a surface commit. Report the effective mode for the committed buffer.
2. `crates/compositor/src/xdg_shell_handler.rs:122` breaks ADR-0020’s server-side default. When a window with no preference hides and shows again while retaining its decoration object, Smithay clears the pending decoration mode on unmap and the next initial configure falls back to `ClientSide`. A headless client received `ServerSide` on its first map and `ClientSide` on remap using the same decoration object. Preserve the decoration policy across remapping.
3. `crates/compositor/src/xdg_shell_handler.rs:142` breaks the brief’s “Files that may change” clause at `docs/roadmap/briefs/T-1021.md:8`. Reading any toplevel snapshot uses the new code in this unlisted production file. Have the lead list it in the brief or keep the change within the listed files.

follow-up:

1. `crates/end_to_end_testing/tests/fake_compositor/mod.rs:174`, `crates/end_to_end_testing/tests/fake_compositor/decoration.rs:1`, and `crates/end_to_end_testing/tests/window_decoration.rs:1` fall outside the same file list. These changes run in the standalone test client suite. List them in the brief when recording the supporting test scope.
