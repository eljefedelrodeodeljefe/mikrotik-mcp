use serde_json::{Value, json};

use super::Props;
use crate::client::RouterosClient;
use crate::params::RouterOsId;
use crate::params::{AddDnsStaticParams, SetDnsSettingsParams};

pub async fn get_settings(client: &RouterosClient) -> anyhow::Result<Value> {
    client.get("ip/dns").await
}

pub async fn list_static(client: &RouterosClient) -> anyhow::Result<Value> {
    client.get("ip/dns/static").await
}

pub async fn add_static(client: &RouterosClient, p: &AddDnsStaticParams) -> anyhow::Result<Value> {
    let mut body = json!({"name": p.name, "address": p.address});
    if let Some(ttl) = p.ttl {
        body["ttl"] = json!(format!("{}s", ttl));
    }
    if let Some(c) = &p.comment {
        body["comment"] = json!(c);
    }
    client.put("ip/dns/static", &body).await
}

pub async fn remove_static(client: &RouterosClient, id: &RouterOsId) -> anyhow::Result<()> {
    client.delete("ip/dns/static", id).await
}

/// `/ip/dns set`. Only the fields given change.
pub async fn set_settings(
    client: &RouterosClient,
    p: &SetDnsSettingsParams,
) -> anyhow::Result<Value> {
    let body = Props::new()
        .text("servers", p.servers.as_deref())
        .flag("allow-remote-requests", p.allow_remote_requests)
        .into_changes("set_dns_settings")?;
    client.post("ip/dns/set", &body).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn get_settings_calls_correct_path() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/rest/ip/dns"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!(
                {"servers": "1.1.1.1", "cache-max-ttl": "1w"}
            )))
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let result = get_settings(&client).await.unwrap();
        assert_eq!(result["servers"], "1.1.1.1");
    }

    #[tokio::test]
    async fn list_static_calls_correct_path() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/rest/ip/dns/static"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"name": "nas.home.arpa", "address": "192.168.1.10"}
            ])))
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let result = list_static(&client).await.unwrap();
        assert_eq!(result.as_array().unwrap()[0]["name"], "nas.home.arpa");
    }

    #[tokio::test]
    async fn add_static_puts_to_correct_path() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/rest/ip/dns/static"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                ".id": "*3", "name": "nas.home.arpa", "address": "192.168.1.10"
            })))
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let p = AddDnsStaticParams {
            name: "nas.home.arpa".into(),
            address: "192.168.1.10".into(),
            ttl: None,
            comment: None,
        };
        let result = add_static(&client, &p).await.unwrap();
        assert_eq!(result["name"], "nas.home.arpa");
    }
    #[tokio::test]
    async fn set_settings_posts_only_given_fields() {
        use wiremock::matchers::body_json;
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/rest/ip/dns/set"))
            .and(body_json(json!({
                "servers": "192.0.2.53,198.51.100.53",
                "allow-remote-requests": "true"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .expect(1)
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let p = SetDnsSettingsParams {
            servers: Some("192.0.2.53,198.51.100.53".into()),
            allow_remote_requests: Some(true),
        };
        set_settings(&client, &p).await.unwrap();
    }

    #[tokio::test]
    async fn set_settings_refuses_an_empty_update() {
        let client = RouterosClient::for_test("http://127.0.0.1:9");
        let p = SetDnsSettingsParams {
            servers: None,
            allow_remote_requests: None,
        };
        let err = set_settings(&client, &p).await.unwrap_err();
        assert!(err.to_string().contains("at least one"), "{err}");
    }
}
