# Building the virtual machine test image without root

Date: 2026-12-04 · Author: researcher (Gemini 4 Neon)

## Question
How should `scripts/build_vm_image` build the QEMU test image (`.tools/vm/openlde-test.qcow2`) as an
ordinary user without `sudo`, and how should the guest handle `virtio-gpu` GLES, `uinput`/`libinput`,
host-to-guest build sharing, frame extraction, and automatic login to `openlde` on a virtual terminal?

## Answer
Use **`mmdebstrap` (`--mode=unshare --format=ext4`)** driven from a Python 3 script (matching
ADR-0011), followed by `resize2fs` and `qemu-img convert -f raw -O qcow2`, with direct kernel boot
from sibling `vmlinuz`/`initrd` files extracted via `copy-out`. Every required tool (`mmdebstrap`
1.5.7, `e2fsprogs` 1.47.2, `libarchive13t64` 3.7.4, `qemu-system-x86_64` 10.0.13, `virtiofsd`
1.13.2) is already installed on the agent machine; no new host packages or `sudo` are needed. A
rootless trial build of a full Debian 13 (`trixie`) image with `linux-image-amd64`, Mesa 25.0.7,
`libinput`, `libseat`, `systemd-logind`, and `foot` completed in **60.86 s** (`723.7 MiB` sparse
qcow2, or `342.9 MiB` compressed), booted to a console in **3.61–4.26 s** (`3.70 s` with
`-vga none`), and verified hardware-accelerated `virgl` OpenGL ES 3.2 with dmabuf, non-root
`uinput` discovery by `libinput`, rootless `virtiofs` and `9p` mounts, and `tty1` autologin on
`seat0`.

## Comparison of rootless image builders

| Tool | Licence | Version (Debian 13 / upstream) | Installed on host | Rootless mechanism | Verdict |
| --- | --- | --- | --- | --- | --- |
| [`mmdebstrap`](https://gitlab.mister-muffin.de/josch/mmdebstrap) | Expat (MIT) | `1.5.7-1+deb13u1` | **Yes** | Linux user namespace (`--mode=unshare` via `newuidmap`/`newgidmap` + `/etc/subuid`); `--format=ext4` streams tar directly into `mke2fs -d -` | **Recommended**: zero extra host installs, built-in ext4 output, exact Debian 13 ABI match with host, reproducible; measured at `60.86 s` in our trial (upstream docs claim ~2× faster than `debootstrap`; comparative speed against the other builders is unverified locally) |
| [`debootstrap`](https://salsa.debian.org/installer-team/debootstrap) in an unprivileged user namespace | Expat (MIT) | `1.0.141` | No | No built-in namespace setup: caller enters an unprivileged user/mount/PID namespace mapping `/etc/subuid` and `/etc/subgid` (`newuidmap`/`newgidmap`, as in `sbuild-createchroot --chroot-mode=unshare`); `mknod(2)` fails with `EPERM`, so `debootstrap` falls back from `setup_devices_simple` to `setup_devices_bind` (a `nodev` `tmpfs` on `/dev` with bind-mounted host device nodes unmounted on exit; `sbuild-createchroot` instead shims `mknod` and `mount` with `/bin/true`) | Rejected: not installed, and outputs only a subuid-owned directory tree; turning it into a raw ext4 rootfs requires custom namespace orchestration, second-stage `apt` installation, a hook/`copy-out` harness, in-namespace `mke2fs` packing, and subuid cleanup — infrastructure `mmdebstrap --mode=unshare --format=ext4` already provides (both still require project hooks for guest config plus `resize2fs` and `qemu-img` for resizing and `qcow2` conversion) |
| [`mkosi`](https://github.com/systemd/mkosi) | LGPL-2.1-or-later | `25.3-7` / upstream `27.1` | No | Native unprivileged user namespace (`unshare` or `systemd-nsresourced`); builds GPT disk images via `systemd-repart` | Strong alternative, but neither `mkosi` nor `systemd-repart` is installed on the host and both would need human `sudo apt install` |
| [`virt-builder`](https://libguestfs.org/virt-builder.1.html) / [`virt-customize`](https://libguestfs.org/virt-customize.1.html) on [Debian cloud image](https://cloud.debian.org/images/cloud/trixie/latest/) | GPL-2.0-or-later (`guestfs-tools`), LGPL-2.1-or-later / GPL-2.0-or-later (`libguestfs`) | `guestfs-tools 1.52.3-1`, `libguestfs 1:1.54.1-2+deb13u1` | No | Boots a `supermin` QEMU appliance as the ordinary user (requires readable host `/boot/vmlinuz-*`, which Debian provides) | Rejected: not installed (`34 MB` package), downloads a `389.9 MiB` base image before adding `103.5 MiB` `linux-image-amd64` + graphics/input packages, because Debian `nocloud`/`genericcloud` images ship `linux-image-cloud-amd64` without DRM, `virtio-gpu`, or `uinput` |

Key finding on `debootstrap` in an unprivileged user namespace: `debootstrap` checks `[ "$(id -u)" -ne 0 ]`
and cannot unshare namespaces itself, so an ordinary user must wrap it in a user + mount (+ PID)
namespace mapped via `/etc/subuid` and `/etc/subgid` (as Debian's
[`sbuild-createchroot(8)`](https://manpages.debian.org/trixie/buildd/buildd-make-chroot.8.en.html)
`--chroot-mode=unshare` does). Inside an unprivileged user namespace, `CAP_MKNOD` is unavailable
([`user_namespaces(7)`](https://manpages.debian.org/trixie/manpages/user_namespaces.7.en.html)), so
`mknod(2)` fails. In `debootstrap`'s [`functions`](https://salsa.debian.org/installer-team/debootstrap/-/raw/master/functions),
`check_sane_mount` falls back to bind-mounting host `/dev/null`, and `setup_devices` falls back from
`setup_devices_simple` to `setup_devices_bind`, mounting a `nodev` `tmpfs` at `$TARGET/dev`,
bind-mounting host `/dev/{null,zero,full,random,urandom,tty,pts,shm,ptmx}` plus `/dev/{fd,stdin,stdout,stderr}`
symlinks, and unmounting them on exit — leaving `/dev` empty in the resulting tree (which is safe
when booting a Linux kernel + initramfs with `devtmpfs`, though static `/dev/null` and `/dev/console`
are absent). By contrast, `sbuild-createchroot` injects `/bin/true` symlinks for `mknod` and `mount`
on `PATH` inside its `sbuild-usernsexec` helper. Either way, `debootstrap` produces only a directory
chroot whose files are owned by host subuids (`100000+`, unreadable for `0700` paths and unremovable
outside the namespace). Turning that tree into a bootable `.tools/vm/openlde-test.qcow2` without
root requires extra wrapper work inside the same user namespace: a second `chroot` pass running
`apt-get` to install `linux-image-amd64`, Mesa, `libinput`, `libseat`, `systemd-logind`, and `foot`
(plus cleaning `/var/cache/apt`), running guest customization steps, copying `/boot/vmlinuz-*` and
`/boot/initrd.img-*` out to a host-writable path, packing the rootfs with `mke2fs -t ext4 -d` inside
the namespace so UIDs/GIDs map back to `0:0` and `1000:1000`, removing the subuid-owned directory
from inside the namespace, and resizing/converting to `qcow2`. Comparing that against
[`mmdebstrap(1)`](https://manpages.debian.org/trixie/mmdebstrap/mmdebstrap.1.en.html) (`--mode=unshare --format=ext4`)
splits the work cleanly into built-in `mmdebstrap` steps vs steps `scripts/build_vm_image` must still
supply:
- **Handled natively by `mmdebstrap --mode=unshare --format=ext4`**: unsharing the user, mount, PID,
  UTS, and IPC namespaces via `newuidmap`/`newgidmap` and `/etc/subuid`/`/etc/subgid` (mounting host
  device nodes, `/proc`, and `/sys` inside the chroot); single-pass `apt` bootstrap and installation
  of `--include` packages followed by `cleanup` of `/var/cache/apt`; executing caller-supplied
  `--customize-hook` commands and special `copy-out` transfers across the namespace boundary; piping
  a tarball of the chroot into `mke2fs` to emit a tightly sized (~90% full) raw `ext4` image with
  correct guest UIDs/GIDs (`0:0`, `1000:1000`); and deleting the temporary subuid-owned chroot
  directory inside the namespace.
- **Supplied by `scripts/build_vm_image`**: all project-specific guest configuration passed via
  `--customize-hook` (`/etc/hostname`, `/etc/fstab`, `/etc/modules-load.d/openlde-vm.conf`,
  `/etc/udev/rules.d/99-uinput.rules`, `mnt-build.mount` and `mnt-output.mount`, `getty@tty1` and
  `serial-getty@ttyS0` autologin drop-ins, creating `tester` with `/bin/bash` and groups
  `video,render,input`, installing `~tester/.bash_profile`, and invoking `copy-out` for
  `/boot/vmlinuz-*` and `/boot/initrd.img-*`), followed by host-side post-processing of the raw
  `ext4` file (`truncate -s 2G`, `e2fsck`, `resize2fs`) and conversion to
  `.tools/vm/openlde-test.qcow2` (`qemu-img convert -f raw -O qcow2`).

Key finding on Debian cloud images: inspecting `linux-image-6.12.118+deb13-cloud-amd64` from Debian
13 `trixie` confirmed `# CONFIG_DRM is not set`, no `virtio-gpu` module, no `uinput` module, and no
`9p` module (only `CONFIG_VIRTIO_FS=y` and `evdev.ko.xz`). By contrast, standard
`linux-image-6.12.118+deb13-amd64` (`103.5 MiB` / `108,547,552 bytes`) has `CONFIG_DRM=m`,
`CONFIG_DRM_VIRTIO_GPU=m`, `CONFIG_INPUT_UINPUT=m`, `CONFIG_VIRTIO_FS=y`, `CONFIG_9P_FS=m`, and
`CONFIG_NET_9P_VIRTIO=m`. Computing the `.deb` download size for the entire `mmdebstrap` trial
package set with `apt-get -o Dir::State::status=/dev/null -o APT::Install-Recommends=false --print-uris`
gives **`220.8 MiB`** (`231,488,992 bytes` across 260 packages, including `linux-image-amd64`, Mesa,
`libinput`, `libseat`, `systemd`, and `foot`), which is already smaller than downloading the
`389.9 MiB` (`408,879,104 bytes`) `debian-13-nocloud-amd64.qcow2` base image alone before installing
the replacement `103.5 MiB` kernel and graphics/input packages. Comparative end-to-end build and
package-installation times for `virt-customize`, `mkosi`, and `debootstrap` were not measured because
only `mmdebstrap` is installed on this host (**unverified locally**).

## Trial build on the agent machine

Executed on 2026-12-04 as unprivileged user `oleg` (uid `1000`, `/etc/subuid` `oleg:100000:65536`,
Debian 13.8 `trixie`, Linux `6.12.118+deb13-amd64`, Intel Arrow Lake-U graphics, `/dev/kvm` and
`/dev/dri/renderD128` read-write accessible), without `sudo`.

### Tool versions
- `mmdebstrap 1.5.7` (`1.5.7-1+deb13u1`)
- `mke2fs 1.47.2` (`e2fsprogs 1.47.2-3+b12`) with `libarchive13t64 3.7.4-4+deb13u1`
- `qemu-system-x86_64` and `qemu-img 10.0.13` (`1:10.0.13+ds-0+deb13u1`)
- `libvirglrenderer1 1.1.0-2`
- `virtiofsd 1.13.2` (`1.13.2-1+deb13u1`)

### Image contents
Debian 13 (`trixie`), `--variant=minbase`, plus:
- Boot, init, and session: `linux-image-amd64` (`6.12.118+deb13-amd64`), `initramfs-tools`,
  `systemd`, `systemd-sysv`, `udev`, `dbus`, `dbus-user-session`, `libpam-systemd`, `login`, `kbd`,
  `kmod`, `iproute2`
- Graphics and Wayland runtime: `libegl-mesa0`, `libgles2`, `libgl1-mesa-dri`, `libgbm1`,
  `libdrm2`, `libwayland-server0`, `libwayland-client0`, `libxkbcommon0`, `libpixman-1-0`,
  `libfontconfig1`, `fonts-dejavu-core`
- Input and seat: `libinput10`, `libseat1`, `libudev1`
- Scenario apps and trial diagnostics: `foot`, `libinput-tools`, `mesa-utils-bin`
- Customizations applied via `--customize-hook`:
  - `/etc/hostname` (`openlde-vm`), `/etc/fstab` (`/dev/vda / ext4 rw,relatime 0 1`), passwordless
    `root` and ordinary user `tester` (`uid=1000`, groups `video,render,input`)
  - `/etc/modules-load.d/openlde-vm.conf` loading `virtio-gpu` and `uinput`
  - `/etc/udev/rules.d/99-uinput.rules`: `KERNEL=="uinput", MODE="0660", GROUP="input"`
  - `getty@tty1.service.d/autologin.conf` (`agetty --autologin tester --noclear %I $TERM`)
  - `serial-getty@ttyS0.service.d/autologin.conf` (`agetty --autologin root ...`)
  - `copy-out` of `/boot/vmlinuz-*` and `/boot/initrd.img-*` for direct kernel boot

### Measured build time, sizes, and boot time

| Metric | Measured value |
| --- | --- |
| `mmdebstrap --mode=unshare --format=ext4` | `53.66 s` |
| `truncate -s 2G` + `e2fsck` + `resize2fs` + `qemu-img convert -O qcow2` | `7.20 s` |
| **Total image build time (uncompressed sparse qcow2)** | **`60.86 s`** |
| Initial raw ext4 size | `871.0 MiB` (`913,342,464 bytes`) |
| Uncompressed sparse qcow2 size (`2 GiB` virtual) | `723.7 MiB` (`758,841,344 bytes`) |
| Compressed qcow2 (`qemu-img convert -c`) | `342.9 MiB` (`+15.60 s` conversion time) |
| Extracted `vmlinuz` / `initrd` | `11.6 MiB` / `35.0 MiB` |
| **Boot time to root console (`ttyS0`, `-vga none`)** | **`3.70 s`** (range across 3 runs: `3.61–4.26 s`) |
| `systemd-analyze` inside guest | `1.150 s (kernel) + 1.293 s (userspace) = 2.443 s` to `graphical.target` |

### Implementation pitfalls observed during the trial
1. **Inherited open file descriptors break `mmdebstrap` under `/bin/sh` (`dash`)**: when the agent
   shell inherited extra file descriptors (fds `4` and `7`), `mmdebstrap` allocated fd `10` for
   `apt` pre-install hooks (`cat >&10`), causing `dash` to fail with `Syntax error: Bad fd number`.
   Invoking `mmdebstrap` from Python with `subprocess.run(..., close_fds=True)` (the Python
   default) eliminates the failure cleanly.
2. **`/usr/sbin` on `PATH`**: unprivileged shells on Debian may omit `/usr/sbin`; `scripts/build_vm_image`
   must append `/usr/sbin:/sbin` to `PATH` so `mmdebstrap --format=ext4`, `e2fsck`, and `resize2fs`
   find `mke2fs` and friends.
3. **`copy-out` target semantics**: `mmdebstrap`'s `copy-out <guest_file> <host_dir>` expects a
   destination directory, not a destination filename.
4. **Always pass `-vga none` to QEMU**: omitting `-vga none` causes QEMU to attach a default
   `bochs-drm` VGA adapter on `/dev/dri/card1` that steals `fbcon` from `virtio-gpu` (`/dev/dri/card0`).

## Guest runtime architecture

### 1. `virtio-gpu` with `virgl` vs `venus` for GLES
Use **`-vga none -device virtio-gpu-gl-pci,xres=1280,yres=800 -display egl-headless,gl=on`**
(default `virgl`, `venus=off`).

- Smithay's `GlesRenderer` (`renderer_gl` in workspace `Cargo.toml`) renders via OpenGL ES 2/3 over
  GBM/EGL. `virgl` translates guest Gallium GL/GLES directly over `virtio-gpu` -> `virglrenderer`
  -> host Mesa EGL with no intermediate API translation.
- `venus` (`venus=on,blob=on,hostmem=256M`) is a Vulkan command serialization protocol; obtaining
  GLES through Venus requires stacking Zink (`GLES -> Zink -> Venus -> virglrenderer -> host
  Vulkan`) and installing `mesa-vulkan-drivers` in the guest. Mesa's Venus documentation also notes
  host kernel and QEMU version constraints on Intel CPUs.
- **Verified locally inside the trial VM** (running a GBM+EGL+GLES probe as user `tester` with
  `-vga none -device virtio-gpu-gl-pci,xres=1280,yres=800 -display egl-headless,gl=on`):
  - Only `/dev/dri/card0` and `/dev/dri/renderD128` appeared.
  - `EGL 1.5 (Mesa Project)`, `GL_VENDOR: Mesa`, `GL_RENDERER: virgl (Mesa Intel(R) Graphics (ARL))`,
    `GL_VERSION: OpenGL ES 3.2 Mesa 25.0.7-2+deb13u1`.
  - All required dmabuf and Wayland EGL extensions were present: `EGL_EXT_image_dma_buf_import`,
    `EGL_EXT_image_dma_buf_import_modifiers`, `EGL_MESA_image_dma_buf_export`, and
    `EGL_WL_bind_wayland_display`. This resolves the open GPU/dmabuf question noted in
    [protocols.md](protocols.md).
- A second trial boot with `virtio-gpu-gl-pci,venus=on,blob=on,hostmem=256M` confirmed that QEMU
  10.0.13 + `libvirglrenderer1` 1.1.0 also exposes Venus capset `id 4` (`+resource_blob
  +host_visible +context_init`) to the guest kernel, leaving Venus viable later if openLDE tests
  Vulkan clients or adds `renderer_vulkan`.

### 2. How `uinput` and `libinput` reach the DE
- Loading `uinput` at boot via `/etc/modules-load.d/openlde-vm.conf` and installing
  `/etc/udev/rules.d/99-uinput.rules` (`KERNEL=="uinput", MODE="0660", GROUP="input"`) makes
  `/dev/uinput` writable by members of `input` (including `tester`) as well as `root`.
- When the in-guest scenario driver opens `/dev/uinput` and issues `UI_DEV_SETUP` + `UI_DEV_CREATE`
  (with keyboard `EV_KEY` bits or multi-touch touchpad `EV_ABS` + `INPUT_PROP_POINTER` bits), the
  guest kernel creates `/dev/input/eventN`, guest `udev` tags it with `ID_INPUT`,
  `ID_INPUT_KEYBOARD`/`ID_INPUT_TOUCHPAD`, and `seat0`, and Smithay's `libinput` + `libseat`
  backend receives the device hotplug event and replays input identically to physical hardware, with
  zero interference to the host desktop (as warned by the libinput test-suite documentation).
- **Verified locally inside the trial VM**: running a host-compiled `uinput_probe` as `tester`
  created `openlde-virtual-keyboard`; `libinput list-devices` immediately showed
  `/dev/input/event5`, `Seat: seat0, default`, `Capabilities: keyboard`.

### 3. How the build is shared into the guest (`virtiofs` vs `9p`)
Use **`virtiofs`** as the primary mechanism, with **`virtio-9p`** as a zero-daemon fallback:
- **`virtiofs` (`vhost-user-fs-pci` + `virtiofsd 1.13.2`)**:
  - `CONFIG_VIRTIO_FS=y` is built into Debian's kernel (no module load needed) and `/usr/libexec/virtiofsd`
    is already installed.
  - Runs rootless via `virtiofsd --socket-path=<sock> --shared-dir=<dir> --sandbox=none` (adding
    `--readonly` for the host `target/debug/` build directory under tag `openlde-build` and a second
    writable share for `tests/scenarios/output/<name>/` under tag `openlde-output`, or
    `--translate-uid=map:1000:<host_uid>:1` if host UID differs from guest UID `1000`). QEMU
    configures shared guest RAM once and attaches a share with
    `-m 2048M -object memory-backend-memfd,id=mem,size=2048M,share=on -numa node,memdev=mem -chardev socket,id=char0,path=<sock> -device vhost-user-fs-pci,chardev=char0,tag=<tag>`
    (repeating `-chardev` / `-device` with a distinct `id=` for the second share).
    **The `-m` RAM size and `memory-backend-memfd` `size=` must match**: QEMU 10.0.13 defaults to
    `128 MiB` guest RAM and rejects a mismatched NUMA backend with
    `total memory for NUMA nodes (0x80000000) should equal RAM size (0x8000000)`. With matching
    `-m 2048M` and `size=2048M`, QEMU starts cleanly and connects to `virtiofsd`.
  - Near-native POSIX semantics and throughput for running large debug binaries directly off the
    host `target/debug/` tree and writing captured PNG frames back to the host.
- **`virtio-9p` (`-virtfs local,path=...,mount_tag=...,security_model=mapped-xattr`)**:
  - Needs no external daemon, simplifying QEMU launch, but has higher per-operation latency and
    weaker POSIX semantics. Keep as a documented fallback if `virtiofsd` is unavailable.
- **Verified locally inside the trial VM**: both `mount -t virtiofs` and `mount -t 9p -o trans=virtio,version=9p2000.L`
  succeeded rootless, executed host-compiled Debian 13 ELF diagnostic binaries (`uinput_probe`,
  `egl_probe`) directly from the share, and wrote output files back to the host directory.
- **Unverified for `openlde`**: executing a host-built `openlde` binary from the share and its full
  runtime shared-library compatibility are **unverified** until `openlde` is built with its
  DRM/libinput/Smithay backend and executed inside the VM (T-1041/T-1059). Because both host and
  guest currently run Debian 13 (`trixie`, glibc 2.41, Mesa 25.0.7, `libinput` 1.28.1, `libseat`
  0.9.1), host-built `openlde` binaries are expected to run without rebuilding or mutating
  `.tools/vm/openlde-test.qcow2` (launch QEMU with `-snapshot` for hermetic runs), provided any
  extra dynamic libraries linked by `openlde` are added to the guest package list.

### 4. How frames come back out
- **Primary path**: an in-guest capture helper inside the `tester` session connects to `openlde`
  over `WAYLAND_DISPLAY` and uses `ext-image-capture-source-v1` + `ext-image-copy-capture-v1`
  (already present in the pinned Smithay revision `57e6972`, [smithay.md](smithay.md)) to copy
  compositor output buffers into PNG files written directly to the writable `virtiofs` output share
  (`/mnt/output` -> host `tests/scenarios/output/<name>/`). This exercises openLDE's real capture
  protocol end-to-end and avoids display-backend encoding artefacts.
- **Fallback / early-boot diagnostics**: QEMU QMP `screendump` can inspect the guest framebuffer
  before `openlde` implements `ext-image-copy-capture` or when the compositor fails to start
  (unverified with `-display egl-headless,gl=on` until T-1058/T-1059 tests it).

### 5. How the guest logs in automatically and starts `openlde` on a virtual terminal
- **Mount both shares before `tty1` autologin**: during `--customize-hook`, create `/mnt/build` and
  `/mnt/output` and install two native systemd mount units (preferred over editing `/etc/fstab` by
  [`systemd.mount(5)`](https://www.freedesktop.org/software/systemd/man/latest/systemd.mount.html)
  for tooling):
  - `/etc/systemd/system/mnt-build.mount`:
    ```ini
    [Unit]
    Description=Mount openLDE build share

    [Mount]
    What=openlde-build
    Where=/mnt/build
    Type=virtiofs
    Options=ro
    ```
  - `/etc/systemd/system/mnt-output.mount`:
    ```ini
    [Unit]
    Description=Mount openLDE output share

    [Mount]
    What=openlde-output
    Where=/mnt/output
    Type=virtiofs
    Options=rw
    ```
  (Using `/etc/fstab` entries with `nofail` instead causes `systemd-fstab-generator(8)` to emit the
  same `mnt-build.mount` and `mnt-output.mount` units, but `nofail` drops their default
  `Before=local-fs.target` ordering per `systemd.mount(5)`, so explicit ordering on
  `getty@tty1.service` is required in either case. For the `virtio-9p` fallback, replace
  `Type=virtiofs` with `Type=9p` and `Options=trans=virtio,version=9p2000.L,ro` / `rw`.)
- **Order `getty@tty1.service` after both mounts** in
  `/etc/systemd/system/getty@tty1.service.d/autologin.conf`:
  ```ini
  [Unit]
  Wants=mnt-build.mount mnt-output.mount
  After=mnt-build.mount mnt-output.mount

  [Service]
  ExecStart=
  ExecStart=-/sbin/agetty --autologin tester --noclear %I $TERM
  ```
  Using `Wants=` with `After=` (per
  [`systemd.unit(5)`](https://www.freedesktop.org/software/systemd/man/latest/systemd.unit.html))
  ensures systemd waits for both `mnt-build.mount` and `mnt-output.mount` to finish before spawning
  `agetty --autologin tester` whenever `scenario_runner` attaches the `openlde-build` and
  `openlde-output` shares — eliminating the race where the login hook checks `/mnt/build/openlde`
  before the share is mounted — while still allowing standalone boot tests without shares to reach
  a shell instead of dropping into `emergency.target`.
- **Verified locally inside the trial VM (autologin and seat)**: with the `[Service]` drop-in alone,
  `loginctl` showed `tester` logged into `tty1` with `Seat=seat0`, `VTNr=1`, `Class=user`,
  `Active=yes`, `State=active`, and `/run/user/1000` (`drwx------ tester:tester`). This gives
  Smithay's `backend_session_libseat` (`systemd-logind`) everything needed to claim DRM master on
  `/dev/dri/card0` and open `/dev/input/event*` without root. The `mnt-build.mount`/`mnt-output.mount`
  ordering before `getty@tty1.service` is derived from `systemd.mount(5)` and `systemd.unit(5)` on
  Debian 13 (`systemd 257`) and is **unverified in a live boot** until T-1058/T-1059 builds the
  updated image.
- **Specify `/bin/bash` as `tester`'s login shell and launch `openlde`**: on Debian 13,
  `/etc/default/useradd` sets `SHELL=/bin/sh` (`dash`), and `dash(1)` reads `/etc/profile` and
  `~/.profile` rather than `~/.bash_profile`. Therefore, `--customize-hook` must create `tester`
  with an explicit `/bin/bash` login shell (`useradd -m -u 1000 -s /bin/bash -G video,render,input
  tester`; `bash` is `Essential=yes` in Debian `minbase`). `bash(1)` reads `/etc/profile` and then
  `~tester/.bash_profile` for the interactive login shell on `tty1`, where
  `[ "$(tty)" = "/dev/tty1" ] && [ -x /mnt/build/openlde ]` runs after both mounts have completed,
  exports `XDG_RUNTIME_DIR=/run/user/1000`, and starts `openlde` with logs redirected to
  `/mnt/output/openlde.log` (or a dedicated wrapper script invoked from `~tester/.bash_profile`).
  Keep `serial-getty@ttyS0` (or a `virtio-serial` port) for host-to-guest orchestration, readiness
  checks, and clean `poweroff`.

## Evidence
- `mmdebstrap` upstream, Expat (MIT) licence, and `OPERATION` / `DEBOOTSTRAP` / `MODES` / `FORMATS`
  / `HOOKS` manual sections: [gitlab.mister-muffin.de/josch/mmdebstrap](https://gitlab.mister-muffin.de/josch/mmdebstrap)
  and [Debian `mmdebstrap(1)` manual](https://manpages.debian.org/trixie/mmdebstrap/mmdebstrap.1.en.html)
  (accessed 2026-12-04), local `/usr/share/doc/mmdebstrap/copyright` (`1.5.7-1+deb13u1`), and local
  `mmdebstrap(1)` (lists "twice as fast" relative to `debootstrap` under `DEBOOTSTRAP`, and documents
  the built-in `unshare`, `cleanup`, `hook`, and `ext4` stages).
- `debootstrap` upstream, user-namespace device fallback, and Expat (MIT) licence:
  [salsa.debian.org/installer-team/debootstrap](https://salsa.debian.org/installer-team/debootstrap),
  [`debootstrap` script](https://salsa.debian.org/installer-team/debootstrap/-/raw/master/debootstrap),
  [`functions`](https://salsa.debian.org/installer-team/debootstrap/-/raw/master/functions)
  (`check_sane_mount`, `setup_devices`, `setup_devices_bind`),
  [debian/copyright](https://salsa.debian.org/installer-team/debootstrap/-/raw/master/debian/copyright),
  [sbuild-createchroot(8) / buildd-make-chroot(8)](https://manpages.debian.org/trixie/buildd/buildd-make-chroot.8.en.html),
  [`sbuild-createchroot` source](https://salsa.debian.org/debian/sbuild/-/raw/main/bin/sbuild-createchroot),
  and [user_namespaces(7)](https://manpages.debian.org/trixie/manpages/user_namespaces.7.en.html)
  (accessed 2026-12-04); `apt-cache show debootstrap` reports `1.0.141`.
- `mkosi` upstream, LGPL-2.1-or-later licence, and rootless `systemd-repart` design:
  [github.com/systemd/mkosi](https://github.com/systemd/mkosi) and
  [mkosi.1.md](https://github.com/systemd/mkosi/blob/main/mkosi/resources/man/mkosi.1.md)
  (accessed 2026-12-04; upstream `27.1`, Debian 13 candidate `25.3-7`).
- `virt-builder` / `virt-customize` / `libguestfs` docs and licences:
  [virt-builder(1)](https://libguestfs.org/virt-builder.1.html),
  [virt-customize(1)](https://libguestfs.org/virt-customize.1.html),
  [guestfs-faq(1)](https://libguestfs.org/guestfs-faq.1.html), and
  [guestfs-tools COPYING](https://github.com/libguestfs/guestfs-tools/blob/master/COPYING)
  (accessed 2026-12-04).
- Debian 13 cloud images (`debian-13-nocloud-amd64.qcow2`, `408,879,104 bytes` / `389.9 MiB`,
  `Last-Modified: 2026-11-30`):
  [cloud.debian.org/images/cloud/trixie/latest/](https://cloud.debian.org/images/cloud/trixie/latest/)
  (accessed 2026-12-04). Local inspection of `linux-image-6.12.118+deb13-cloud-amd64` printed
  `# CONFIG_DRM is not set` and `CONFIG_VIRTIO_FS=y`; `apt-cache show linux-image-6.12.118+deb13-amd64`
  printed `Size: 108547552` (`103.5 MiB`); `apt-get -o Dir::State::status=/dev/null -o APT::Install-Recommends=false --print-uris -y install <trial packages>`
  summed `260` packages totaling `231,488,992 bytes` (`220.8 MiB`).
- Mesa `virgl`, `venus`, and `zink` docs: [virgl.html](https://docs.mesa3d.org/drivers/virgl.html),
  [venus.html](https://docs.mesa3d.org/drivers/venus.html),
  [zink.html](https://docs.mesa3d.org/drivers/zink.html), and
  [virglrenderer](https://gitlab.freedesktop.org/virgl/virglrenderer) (accessed 2026-12-04).
- QEMU invocation and display/device options: [QEMU invocation docs](https://www.qemu.org/docs/master/system/invocation.html)
  (accessed 2026-12-04), local `qemu-system-x86_64 -device virtio-gpu-gl-pci,help` / `-display help`,
  and local `qemu-system-x86_64` (`1:10.0.13+ds-0+deb13u1`) NUMA/RAM check: without `-m 2048M`,
  `-object memory-backend-memfd,id=mem,size=2048M,share=on -numa node,memdev=mem` failed with
  `total memory for NUMA nodes (0x80000000) should equal RAM size (0x8000000)`; with `-m 2048M`,
  QEMU reached the paused `-S` state and answered QMP.
- `uinput` and `libinput` test-suite isolation warning:
  [libinput test suite](https://wayland.freedesktop.org/libinput/doc/latest/test-suite.html) and
  [Linux kernel uinput documentation](https://www.kernel.org/doc/html/latest/input/uinput.html)
  (accessed 2026-12-04).
- `virtiofsd` rootless documentation and Apache-2.0 / BSD-3-Clause licence:
  [gitlab.com/virtio-fs/virtiofsd](https://gitlab.com/virtio-fs/virtiofsd),
  [virtio-fs.gitlab.io](https://virtio-fs.gitlab.io/), local `/usr/share/doc/virtiofsd/copyright`,
  and [QEMU 9p setup](https://wiki.qemu.org/Documentation/9psetup) (accessed 2026-12-04).
- Frame capture protocols, `systemd` mount/unit ordering, and login shell invocation:
  [ext-image-copy-capture-v1](https://wayland.app/protocols/ext-image-copy-capture-v1),
  [ext-image-capture-source-v1](https://wayland.app/protocols/ext-image-capture-source-v1),
  [systemd-logind.service(8)](https://www.freedesktop.org/software/systemd/man/latest/systemd-logind.service.html),
  [systemd.mount(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.mount.html), and
  [systemd.unit(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.unit.html)
  (accessed 2026-12-04); local `systemd 257 (257.13-1~deb13u1)` man pages (`systemd.mount(5)`,
  `systemd.unit(5)`, `systemd-fstab-generator(8)`), local `/etc/default/useradd` (`SHELL=/bin/sh`),
  `dpkg-query` (`bash 5.2.37-2+b10 Essential=yes`), and `bash(1)` / `dash(1)` `INVOCATION` sections.
- Local verification on `openlde-test.qcow2` trial build: `egl_probe` printed
  `GL_RENDERER: virgl (Mesa Intel(R) Graphics (ARL))`, `GL_VERSION: OpenGL ES 3.2 Mesa 25.0.7-2+deb13u1`,
  and all four dmabuf/Wayland EGL extensions `yes`; `uinput_probe` + `libinput list-devices`
  printed `Device: openlde-virtual-keyboard`, `Kernel: /dev/input/event5`, `Seat: seat0, default`,
  `Capabilities: keyboard`.

## Risks and unknowns
- **Real Smithay DRM/KMS page-flip on `virtio-gpu-gl` + `egl-headless` is unverified**: our trial
  verified GBM + EGL + GLES 3.2 + dmabuf extensions on `/dev/dri/renderD128` and `seat0` active on
  `tty1`, but openLDE's DRM/KMS backend does not exist yet (T-1041). Atomic modesetting or explicit
  fencing quirks on `virtio-gpu` will only surface when T-1041 and T-1059 run `openlde` inside the
  VM.
- **QEMU QMP `screendump` with `-display egl-headless,gl=on` is unverified**: not needed once
  `ext-image-copy-capture` works, but should be checked if T-1058 wants fallback screenshots.
- **Direct kernel boot uses sibling files**: `scripts/build_vm_image` produces
  `.tools/vm/openlde-test.qcow2` alongside `.tools/vm/openlde-test.vmlinuz` and
  `.tools/vm/openlde-test.initrd`. `scenario_runner` (T-1059) should derive the kernel/initrd paths
  from `--image` (replacing `.qcow2` with `.vmlinuz` and `.initrd`). If a single-file UEFI qcow2 is
  ever required without sidecar files, building a FAT32 ESP without root needs `mtools` (`mformat` /
  `mcopy`), which is not currently installed.
- **Host-built `openlde` execution and runtime library compatibility are unverified**: the trial ran
  only small host-compiled C/ELF probes (`uinput_probe`, `egl_probe`) from the `virtiofs` and `9p`
  shares. Running `target/debug/openlde` inside the Debian `trixie` guest and confirming every
  dynamic library it links (and any future host/guest library drift if the host upgrades glibc or
  Mesa ahead of a cached image) remain unverified until T-1041 and T-1059 run `openlde` in the VM;
  rebuilding `.tools/vm/openlde-test.qcow2` with `scripts/build_vm_image` (or adding an
  image-version hash check) will keep ABIs aligned once verified.
- **Comparative build times across image builders are unverified locally**: only `mmdebstrap`
  (`60.86 s` total) is installed and was timed on this workstation; `debootstrap`, `mkosi`, and
  `virt-customize` build/installation times were not measured locally.
- **Systemd mount-unit ordering before `getty@tty1` autologin is unverified in a live boot**: the
  trial verified `virtiofs` mounts and `tty1` autologin separately; ordering `mnt-build.mount` and
  `mnt-output.mount` before `getty@tty1.service` via `Wants=`/`After=` and launching `openlde` from
  `~tester/.bash_profile` under `/bin/bash` follow `systemd.mount(5)`, `systemd.unit(5)`, and
  `bash(1)` on Debian 13 (`systemd 257`), and remain to be verified end-to-end when T-1058/T-1059
  builds and boots the image.
- **Headless CI without `/dev/dri/renderD128`**: `-display egl-headless,gl=on` uses the host GPU's
  render node (`renderD128`). On a headless runner without a GPU, virgl falls back to software
  rendering (`llvmpipe` / `LIBGL_ALWAYS_SOFTWARE=1`), which is unverified on this workstation.

## Recommendation
Implement `scripts/build_vm_image` (T-1058) as a Python 3 script (ADR-0011) that invokes
`mmdebstrap --mode=unshare --variant=minbase --format=ext4` with `close_fds=True` and `/usr/sbin`
on `PATH`, supplies the project `--customize-hook` steps (creating `tester` with `/bin/bash`,
installing `mnt-build.mount`, `mnt-output.mount`, `getty@tty1.service.d/autologin.conf` ordered
after both mounts, `~tester/.bash_profile`, and `copy-out` of `vmlinuz`/`initrd`), resizes the raw
ext4 rootfs to `2 GiB` (`truncate`, `e2fsck`, `resize2fs`), and converts it to
`.tools/vm/openlde-test.qcow2` via `qemu-img convert` (use uncompressed sparse qcow2 by default for
faster ~61 s builds, or optional `--compress` for 343 MiB archives). For `scenario_runner`
(T-1059), boot QEMU with `-enable-kvm -m 2048M -object memory-backend-memfd,id=mem,size=2048M,share=on -numa node,memdev=mem -vga none -device virtio-gpu-gl-pci,xres=1280,yres=800 -display egl-headless,gl=on -snapshot`,
direct kernel boot (`-kernel`/`-initrd`), rootless `virtiofsd --sandbox=none` shares for the build
directory (`openlde-build`, read-only) and output directory (`openlde-output`, read-write), `tty1`
autologin for `tester` on `seat0` after both mounts finish, in-guest `uinput` for virtual
keyboard/touchpad gestures, and `ext-image-copy-capture-v1` writing PNG frames to the output share.
