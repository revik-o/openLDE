# openLDE

Open Linux DE: a Wayland desktop environment written in Rust on Smithay. One process holds the
compositor, dock, start menu, popups, splash screens and overview. The plan is
`docs/plan.md`; progress is in `docs/roadmap/tasks.json` and `CHANGELOG.md`.

**Status: early development (milestone 1).** The pieces are being built and tested headless;
there is no usable desktop session yet. The `openlde` binary currently answers `--help` and
`--version` only. Running nested inside your current session arrives with task T-1014, and a
login-screen session entry with T-1064.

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

Until the session entry lands (T-1064), installing means putting the binary on your `PATH`
for your user only. Nothing is written outside your home directory and no root is needed:

```sh
install -Dm755 target/release/openlde ~/.local/bin/openlde
```

Make sure `~/.local/bin` is on your `PATH`, then check it with `openlde --version`.

## Remove completely

```sh
rm -f ~/.local/bin/openlde
rm -rf ~/.local/state/openlde
```

The second line removes the session logs openlde writes to `$XDG_STATE_HOME/openlde`
(`~/.local/state/openlde` by default). openlde writes nothing else yet: no configuration
files, no caches and no system files. The system packages above are ordinary libraries other
software uses too; remove them with your package manager only if nothing else needs them.

This section is kept current as the project adds files (the session entry, settings, crash
reports); each task that adds one also adds its removal line here.

## Licence

openLDE is GPL-3.0-only. The bundled Noto Sans font is under the SIL Open Font License 1.1, and the
design exports in `app-refs/` are CC-BY-SA-4.0. `reuse lint` checks every file.
