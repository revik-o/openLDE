use std::fs::create_dir_all;
use std::path::Path;
use std::sync::mpsc::channel;
use std::thread::spawn;
use std::time::Duration;

use openlde_compositor::Compositor;
use openlde_end_to_end_testing::TestClient;

#[test]
fn client_sees_compositor_and_shm_globals() {
    let runtime_directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("globals");
    create_dir_all(&runtime_directory).expect("create runtime directory");
    let compositor = Compositor::builder()
        .runtime_directory(runtime_directory)
        .socket_name("openlde-test-globals")
        .build();
    let running = compositor.start_headless();
    assert!(
        running.is_ok(),
        "headless compositor must start successfully"
    );
    let Ok(running) = running else { return };
    let client = TestClient::connect(running.socket_path()).expect("connect to compositor");
    let globals = client.global_interfaces().expect("list Wayland globals");
    for interface in ["wl_compositor", "wl_shm", "xdg_wm_base"] {
        assert!(
            globals.iter().any(|global| global == interface),
            "missing Wayland global: {interface}"
        );
    }
    running.stop().expect("stop compositor");
}

#[test]
fn compositor_stops_cleanly_when_asked() {
    let runtime_directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("stop");
    create_dir_all(&runtime_directory).expect("create runtime directory");
    let compositor = Compositor::builder()
        .runtime_directory(runtime_directory)
        .socket_name("openlde-test-stop")
        .build();
    let running = compositor.start_headless();
    assert!(
        running.is_ok(),
        "headless compositor must start successfully"
    );
    let Ok(running) = running else { return };
    let socket_path = running.socket_path().to_path_buf();
    assert!(
        socket_path.exists(),
        "compositor socket must exist before stopping"
    );
    let (sender, receiver) = channel();
    spawn(move || {
        let _ = sender.send(running.stop());
    });
    let result = receiver.recv_timeout(Duration::from_secs(1));
    assert!(result.is_ok(), "compositor must stop within one second");
    assert!(
        result.expect("stop result").is_ok(),
        "compositor stop must succeed"
    );
    assert!(
        !socket_path.exists(),
        "compositor socket must be removed after stopping"
    );
}
