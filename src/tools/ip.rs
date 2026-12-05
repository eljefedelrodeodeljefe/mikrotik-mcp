use serde_json::{Value, json};

use super::Props;
use crate::client::RouterosClient;
use crate::params::RouterOsId;
use crate::params::{AddIpAddressParams, SetIpAddressParams};

pub async fn list_addresses(client: &RouterosClient) -> anyhow::Result<Value> {
    client.get("ip/address").await
}

pub async fn add_address(client: &RouterosClient, p: &AddIpAddressParams) -> anyhow::Result<Value> {
    let mut body = json!({"address": p.address, "interface": p.interface});
    if let Some(c) = &p.comment {
        body["comment"] = json!(c);
    }
    client.put("ip/address", &body).await
}

/// Lists IP pools (`/ip/pool`) — the address ranges DHCP servers hand out.
///
/// Needed to tell whether a given address falls inside a dynamic range before
/// pinning it with a static lease.
pub async fn list_pools(client: &RouterosClient) -> anyhow::Result<Value> {
    client.get("ip/pool").await
}

pub async fn remove_address(client: &RouterosClient, id: &RouterOsId) -> anyhow::Result<()> {
    client.delete("ip/address", id).await
}

/// `/ip/address set` by `.id`. Only the fields given change.
pub async fn set_address(client: &RouterosClient, p: &SetIpAddressParams) -> anyhow::Result<Value> {
    let body = Props::new()
        .text("address", p.address.as_deref())
        .text("interface", p.interface.as_deref())
        .text("comment", p.comment.as_deref())
        .flag("disabled", p.disabled)
        .into_changes("set_ip_address")?;
    client.patch("ip/address", &p.id, &body).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn list_addresses_calls_correct_path() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/rest/ip/address"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"address": "192.168.1.1/24", "interface": "bridge"}
            ])))
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let result = list_addresses(&client).await.unwrap();
        assert_eq!(result.as_array().unwrap()[0]["address"], "192.168.1.1/24");
    }

    #[tokio::test]
    async fn add_address_puts_to_correct_path() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/rest/ip/address"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                ".id": "*6", "address": "192.168.188.2/24", "interface": "bridge"
            })))
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let p = AddIpAddressParams {
            address: "192.168.188.2/24".into(),
            interface: "bridge".into(),
            comment: None,
        };
        let result = add_address(&client, &p).await.unwrap();
        assert_eq!(result["address"], "192.168.188.2/24");
    }

    #[tokio::test]
    async fn list_pools_calls_correct_path() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/rest/ip/pool"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {".id": "*1", "name": "default-dhcp", "ranges": "192.0.2.10-192.0.2.254"}
            ])))
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let result = list_pools(&client).await.unwrap();
        assert_eq!(result.as_array().unwrap()[0]["name"], "default-dhcp");
    }
    #[tokio::test]
    async fn set_address_patches_only_given_fields() {
        use wiremock::matchers::body_json;
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/rest/ip/address/*3"))
            .and(body_json(
                json!({"address": "192.0.2.2/24", "comment": "mgmt"}),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                ".id": "*3", "address": "192.0.2.2/24", "interface": "bridge"
            })))
            .expect(1)
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let p = SetIpAddressParams {
            id: RouterOsId::try_from("*3").unwrap(),
            address: Some("192.0.2.2/24".into()),
            interface: None,
            comment: Some("mgmt".into()),
            disabled: None,
        };
        let result = set_address(&client, &p).await.unwrap();
        assert_eq!(result["address"], "192.0.2.2/24");
    }

    #[tokio::test]
    async fn set_address_refuses_an_empty_update() {
        let client = RouterosClient::for_test("http://127.0.0.1:9");
        let p = SetIpAddressParams {
            id: RouterOsId::try_from("*3").unwrap(),
            address: None,
            interface: None,
            comment: None,
            disabled: None,
        };
        let err = set_address(&client, &p).await.unwrap_err();
        assert!(err.to_string().contains("at least one"), "{err}");
    }
}
