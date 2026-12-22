use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use bon::Builder;

use crate::output_size::OutputSize;

const MEMORY_MEGABYTES: u32 = 2048;

#[derive(Builder)]
pub(crate) struct QemuLaunch {
    image: PathBuf,
    serial_log: PathBuf,
    output_size: OutputSize,
    build_socket: PathBuf,
    output_socket: PathBuf,
}

fn share_arguments(identifier: &str, socket: &Path) -> [String; 4] {
    [
        "-chardev".to_owned(),
        format!("socket,id={identifier},path={}", socket.display()),
        "-device".to_owned(),
        format!("vhost-user-fs-pci,chardev={identifier},tag=openlde-{identifier}"),
    ]
}

impl QemuLaunch {
    pub(crate) fn build_socket(&self) -> &Path {
        &self.build_socket
    }

    pub(crate) fn output_socket(&self) -> &Path {
        &self.output_socket
    }

    pub(crate) fn serial_log(&self) -> &Path {
        &self.serial_log
    }

    pub(crate) fn command(&self) -> Command {
        let mut command = Command::new("qemu-system-x86_64");
        command
            .args(["-enable-kvm", "-snapshot", "-nodefaults", "-no-reboot", "-smp", "1"])
            .args(["-m", &format!("{MEMORY_MEGABYTES}M")])
            .args([
                "-object",
                &format!("memory-backend-memfd,id=memory,size={MEMORY_MEGABYTES}M,share=on"),
            ])
            .args(["-numa", "node,memdev=memory", "-vga", "none"])
            .args([
                "-device",
                &format!(
                    "virtio-gpu-gl-pci,xres={},yres={}",
                    self.output_size.width, self.output_size.height
                ),
            ])
            .args(["-display", "egl-headless,gl=on", "-nic", "none", "-monitor", "none"])
            .args(["-serial", &format!("file:{}", self.serial_log.display())])
            .args(share_arguments("build", &self.build_socket))
            .args(share_arguments("output", &self.output_socket))
            .args([
                "-drive",
                &format!(
                    "file={},if=virtio,format=qcow2",
                    self.image.display().to_string().replace(',', ",,")
                ),
            ])
            .arg("-kernel")
            .arg(self.image.with_file_name("vmlinuz"))
            .arg("-initrd")
            .arg(self.image.with_file_name("initrd"))
            .args([
                "-append",
                "root=/dev/vda rw console=tty0 console=ttyS0 systemd.mask=serial-getty@ttyS0.service",
            ])
            .stdin(Stdio::null())
            .stderr(Stdio::inherit());
        command
    }
}
