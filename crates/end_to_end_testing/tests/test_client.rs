use std::path::Path;

use openlde_end_to_end_testing::TestClient;

#[test]
fn connecting_to_a_missing_socket_reports_an_error() {
    let socket_path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("missing_wayland_socket");

    let connection = TestClient::connect(&socket_path);

    assert!(
        connection.is_err(),
        "connecting to a socket that does not exist must report an error"
    );
}
