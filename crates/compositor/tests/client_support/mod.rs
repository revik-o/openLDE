use openlde_end_to_end_testing::{TestClient, TestClientError};

pub fn exchange_with_compositor(client: &mut TestClient) -> Result<(), TestClientError> {
    client.global_interfaces()?;
    client.dispatch_pending()
}
