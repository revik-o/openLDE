# Agent machine setup

Date: 2026-12-04 · Author: lead (claude-opus-5-5)

## Question
Does this machine have what the plan's kickoff step 1 asks for?

## Answer
Mostly. Rust 1.98.0, QEMU with `/dev/kvm`, git, Node.js, Python 3.13, Claude Code, Codex and
Antigravity are present. Missing: development packages for libinput, GBM and libdrm (needed by
Smithay's DRM backend in M1), Gemini CLI (replaced by Antigravity), and `gh`. The plan
recommends a dedicated machine without personal files; this is the human's own workstation.

## Evidence
- `pkg-config --modversion`: wayland-server 1.23.1, libudev 257, libseat 0.9.1, xkbcommon
  1.7.0, egl 1.5, libpipewire-0.3 1.4.2, dbus-1 1.16.2, pixman-1 0.44.0, fontconfig 2.15.0;
  missing: libinput, gbm, libdrm.
- `qemu-system-x86_64` present, `/dev/kvm` exists, 14 cores, 15 GiB RAM, 201 GB free.
- Tools installed for the checks: cargo-dupes 0.2.1, similarity-rs 0.5.0 (evaluated),
  cargo-deny 0.20.2 (present), reuse 6.3.0 in `.tools/venv`, jscpd 4.3.0 through npx.
- The session runs inside a Wayland session (`WAYLAND_DISPLAY=wayland-0`), so the nested
  winit backend can run here.

## Risks and unknowns
- Agents run with the human's own user account and files; the hooks block edits and deletes
  outside the repository, but reads are only partly restricted.

## Recommendation
Install `libinput-dev libgbm-dev libdrm-dev` before M1 (question in QUESTIONS.md), and move the
agent loop to a dedicated virtual machine or user account as the plan advises.
