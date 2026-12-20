# ADR-0054: One compositor module may use `unsafe` to copy a captured frame into a client shm buffer

Date: 2026-12-20 · Status: accepted (human, Q-0086 A)

## Context
T-1055 implements ext-image-copy-capture for whole outputs. The client hands the compositor an
shm buffer to fill. The pinned Smithay (57e6972) writes into an shm buffer only through
`with_buffer_contents_mut`, whose callback receives a raw `*mut u8`, a length and the buffer
metadata. ADR-0003 set `unsafe_code = "forbid"` for the workspace, and `#[expect]` cannot lift a
forbidden lint.

## Decision
- `unsafe_code` changes from `forbid` to `deny` in `[workspace.lints.rust]` and in
  `tools/code_style_check/required_lints.toml`, together.
- Exactly one module may carry `#[expect(unsafe_code, reason = "...")]`: the compositor's shm
  copy module for screen capture (for example `crates/compositor/src/capture/shm_copy.rs`). It
  turns the pointer and length from `with_buffer_contents_mut` into a `&mut [u8]` once, and
  every write after that is safe, bounds-checked slice code.
- Before building the slice the module checks that offset, stride, height and format fit inside
  the pool length Smithay reports; a buffer that does not fit fails the capture frame instead of
  being written.
- The reviewer rejects any other `unsafe` block or `#[expect(unsafe_code)]` elsewhere. Adding a
  second module needs a new record approved by the human.

## Consequences
- Screenshot and recording clients that offer only shm buffers work.
- The guarantee that the workspace has no `unsafe` is now a review rule plus a lint at `deny`
  instead of a compiler guarantee; the one exception is easy to find with
  `grep -rn "unsafe" crates/`.
- When Smithay gains a safe slice-based writer, the module switches to it and a new record
  restores `forbid`.

## Alternatives
- Contribute a safe writer to Smithay and wait for it upstream: T-1055 stays blocked for an
  unknown time (Q-0086 B).
- Capture only into dmabuf buffers rendered by the GPU: many capture clients fail (Q-0086 C).
