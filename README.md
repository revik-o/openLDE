# openLDE

Open Linux DE: a Wayland desktop environment written in Rust on Smithay. One process holds the
compositor, dock, start menu, popups, splash screens and overview. The plan is
`docs/plan.md`; progress is in `docs/roadmap/tasks.json` and `CHANGELOG.md`.

**Status: early development (milestone 1).** The compositor runs nested in a window
(`scripts/run_nested`) and directly on hardware from a login screen or text console
(`openlde --drm`), with a developer session entry installed by
`tools/install_developer_session`. There is no full desktop shell UI (dock, start menu,
popups) yet.

## Dependencies

Rust comes from [rustup](https://rustup.rs); the repository pins the toolchain in
`rust-toolchain.toml` (1.98.0), and rustup installs it on the first build.

The system packages below cover everything milestone 1 links against: Wayland, xkbcommon,
EGL and pixman today, and libinput, GBM, libdrm, libseat and udev for the DRM backend that comes
later in the milestone. PAM is for the lock screen (milestone 6).

Debian 13 and Ubuntu 24.04 or newer:

```sh
sudo apt install build-essential pkg-config libwayland-dev libxkbcommon-dev libegl-dev \
    libpixman-1-dev libinput-dev libgbm-dev libdrm-dev libseat-dev libudev-dev libpam0g-dev
```

Fedora:

```sh
sudo dnf install gcc pkgconf-pkg-config wayland-devel libxkbcommon-devel mesa-libEGL-devel \
    pixman-devel libinput-devel mesa-libgbm-devel libdrm-devel libseat-devel systemd-devel \
    pam-devel
```

Arch Linux:

```sh
sudo pacman -S --needed base-devel pkgconf wayland libxkbcommon mesa pixman libinput libdrm \
    seatd systemd-libs pam
```

For development only: `scripts/check` also uses Node.js (for `npx jscpd`), Python 3 with
`reuse`, `cargo-deny` and `cargo-dupes`, and the virtual machine tests need QEMU with KVM and
`mmdebstrap`. `scripts/check` reports what is missing.

## Build

```sh
git clone https://github.com/revik-o/openLDE.git
cd openLDE
cargo build --release --locked -p openlde_session
```

The binary is `target/release/openlde`. To run the tests: `scripts/test`; to run every check
the project's agents run: `scripts/check`.

## Install

```sh
./tools/install_developer_session
```

This builds `openlde` in Cargo's configured release target directory as your normal user and
installs `/usr/local/bin/openlde` and `/usr/local/share/wayland-sessions/openlde.desktop`
(**openLDE (development)**). It refuses
to run as root and invokes `sudo` only for the copy when `/usr/local` is not writable by you.
Use `--dry-run` to list the installation paths and, when building, the release binary path without
building or writing. Use `--prefix <directory>` to install elsewhere, or `--binary <file>` to
install an existing binary.

Before selecting **openLDE (development)** in your login screen:

- Log out of your other desktop session first, because both sessions share one systemd user
  manager and openLDE publishes `WAYLAND_DISPLAY` to it.
- Press `Ctrl+Alt+F3` to open a text console if the screen hangs.
- Session logs and crash reports are in `~/.local/state/openlde` (`$XDG_STATE_HOME/openlde`).

## Remove completely

```sh
./tools/install_developer_session --remove
rm -rf ~/.local/state/openlde
```

Pass `--prefix <directory>` if you installed to a custom prefix. The first line removes only
the installed binary and session entry; the second removes the session logs and crash reports
openlde writes to `$XDG_STATE_HOME/openlde` (`~/.local/state/openlde` by default). openlde
writes nothing else yet: no configuration files, no caches and no other system files. The
system packages above are ordinary libraries other software uses too; remove them with your
package manager only if nothing else needs them.

This section is kept current as the project adds files (settings, caches, user services); each
task that adds one also adds its removal line here.

## Licence

openLDE is GPL-3.0-only. The bundled Noto Sans font is under the SIL Open Font License 1.1, and the
design exports in `app-refs/` are CC-BY-SA-4.0. `reuse lint` checks every file.
