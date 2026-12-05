use anyhow::Context;
use serde_json::{Value, json};

use super::Props;
use crate::client::RouterosClient;
use crate::params::RouterOsId;
use crate::params::{
    AddBridgePortParams, AddInterfaceListMemberParams, EthernetMonitorParams, GetInterfaceParams,
    InterfaceNameParams, SetBridgePortParams, SetEthernetParams,
};

pub async fn list_interfaces(client: &RouterosClient) -> anyhow::Result<Value> {
    client.get("interface").await
}

pub async fn list_wireless_registrations(client: &RouterosClient) -> anyhow::Result<Value> {
    client.get("interface/wireless/registration-table").await
}

pub async fn get_interface(
    client: &RouterosClient,
    p: &GetInterfaceParams,
) -> anyhow::Result<Value> {
    client.get(&format!("interface?name={}", p.name)).await
}

pub async fn enable_interface(
    client: &RouterosClient,
    p: &InterfaceNameParams,
) -> anyhow::Result<()> {
    client
        .post_void("interface/enable", &json!({"numbers": p.interface}))
        .await
}

pub async fn disable_interface(
    client: &RouterosClient,
    p: &InterfaceNameParams,
) -> anyhow::Result<()> {
    client
        .post_void("interface/disable", &json!({"numbers": p.interface}))
        .await
}

pub async fn list_interface_list_members(client: &RouterosClient) -> anyhow::Result<Value> {
    client.get("interface/list/member").await
}

pub async fn add_interface_list_member(
    client: &RouterosClient,
    p: &AddInterfaceListMemberParams,
) -> anyhow::Result<Value> {
    client
        .put(
            "interface/list/member",
            &json!({"list": p.list, "interface": p.interface}),
        )
        .await
}

pub async fn remove_interface_list_member(
    client: &RouterosClient,
    id: &RouterOsId,
) -> anyhow::Result<()> {
    client.delete("interface/list/member", id).await
}

pub async fn list_bridge_ports(client: &RouterosClient) -> anyhow::Result<Value> {
    client.get("interface/bridge/port").await
}

pub async fn list_bridge_hosts(client: &RouterosClient) -> anyhow::Result<Value> {
    client.get("interface/bridge/host").await
}

pub async fn set_bridge_port(
    client: &RouterosClient,
    p: &SetBridgePortParams,
) -> anyhow::Result<Value> {
    let mut body = serde_json::Map::new();
    if let Some(b) = &p.bridge {
        body.insert("bridge".into(), json!(b));
    }
    if let Some(c) = &p.comment {
        body.insert("comment".into(), json!(c));
    }
    anyhow::ensure!(
        !body.is_empty(),
        "nothing to set — pass bridge and/or comment"
    );
    client.patch("interface/bridge/port", &p.id, &body).await
}

pub async fn add_bridge_port(
    client: &RouterosClient,
    p: &AddBridgePortParams,
) -> anyhow::Result<Value> {
    let mut body = json!({"bridge": p.bridge, "interface": p.interface});
    if let Some(v) = p.pvid {
        body["pvid"] = json!(v.to_string());
    }
    if let Some(v) = &p.comment {
        body["comment"] = json!(v);
    }
    if let Some(v) = p.disabled {
        body["disabled"] = json!(v.to_string());
    }
    client.put("interface/bridge/port", &body).await
}

pub async fn remove_bridge_port(client: &RouterosClient, id: &RouterOsId) -> anyhow::Result<()> {
    client.delete("interface/bridge/port", id).await
}

const ETHERNET: &str = "interface/ethernet";

pub async fn list_ethernet(client: &RouterosClient) -> anyhow::Result<Value> {
    client.get(ETHERNET).await
}

/// `/interface/ethernet monitor once`: link status, rate, auto-negotiation
/// result and, for SFP cages, the module's vendor and part number. A read,
/// although RouterOS runs it as a `POST`.
pub async fn monitor_ethernet(
    client: &RouterosClient,
    p: &EthernetMonitorParams,
) -> anyhow::Result<Value> {
    client
        .post_read(
            &format!("{ETHERNET}/monitor"),
            &json!({"numbers": p.interface, "once": ""}),
        )
        .await
}

/// Resolves an Ethernet interface given by `.id` or by name. Names never
/// reach the request path: they are looked up in `/interface/ethernet`.
async fn resolve_ethernet(
    client: &RouterosClient,
    id: Option<&RouterOsId>,
    name: Option<&str>,
) -> anyhow::Result<RouterOsId> {
    let name = name.filter(|n| !n.trim().is_empty());
    match (id, name) {
        (Some(id), None) => Ok(id.clone()),
        (None, Some(name)) => {
            let items: Vec<Value> = client.get(ETHERNET).await?;
            let item = items
                .iter()
                .find(|i| i["name"] == name)
                .with_context(|| format!("no Ethernet interface named {name:?}"))?;
            let raw = item[".id"]
                .as_str()
                .with_context(|| format!("Ethernet interface {name:?} has no .id"))?;
            RouterOsId::try_from(raw).map_err(anyhow::Error::msg)
        }
        _ => anyhow::bail!("pass exactly one of id or name"),
    }
}

pub async fn set_ethernet(client: &RouterosClient, p: &SetEthernetParams) -> anyhow::Result<Value> {
    let body = Props::new()
        .flag("auto-negotiation", p.auto_negotiation)
        .text("speed", p.speed.as_deref())
        .text("advertise", p.advertise.as_deref())
        .flag("disabled", p.disabled)
        .text("comment", p.comment.as_deref())
        .into_changes("set_ethernet")?;
    let id = resolve_ethernet(client, p.id.as_ref(), p.name.as_deref()).await?;
    client.patch(ETHERNET, &id, &body).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn list_interfaces_calls_correct_path() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/rest/interface"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"name": "ether1", "type": "ether"}
            ])))
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let result = list_interfaces(&client).await.unwrap();
        assert!(result.as_array().unwrap()[0]["name"] == "ether1");
    }

    #[tokio::test]
    async fn list_wireless_registrations_calls_correct_path() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/rest/interface/wireless/registration-table"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let result = list_wireless_registrations(&client).await.unwrap();
        assert!(result.as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn get_interface_includes_name_in_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/rest/interface"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"name": "ether1"})))
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let p = GetInterfaceParams {
            name: "ether1".into(),
        };
        let result = get_interface(&client, &p).await.unwrap();
        assert_eq!(result["name"], "ether1");
    }

    #[tokio::test]
    async fn enable_interface_posts_to_enable_command() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/rest/interface/enable"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let p = InterfaceNameParams {
            interface: "pppoe-out1".into(),
        };
        enable_interface(&client, &p).await.unwrap();
    }

    #[tokio::test]
    async fn disable_interface_posts_to_disable_command() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/rest/interface/disable"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let p = InterfaceNameParams {
            interface: "pppoe-out1".into(),
        };
        disable_interface(&client, &p).await.unwrap();
    }

    #[tokio::test]
    async fn list_interface_list_members_calls_correct_path() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/rest/interface/list/member"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"list": "WAN", "interface": "lte1"}
            ])))
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let result = list_interface_list_members(&client).await.unwrap();
        assert_eq!(result.as_array().unwrap()[0]["interface"], "lte1");
    }

    #[tokio::test]
    async fn add_interface_list_member_puts_to_correct_path() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/rest/interface/list/member"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                ".id": "*8", "list": "WAN", "interface": "lte1"
            })))
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let p = AddInterfaceListMemberParams {
            list: "WAN".into(),
            interface: "lte1".into(),
        };
        let result = add_interface_list_member(&client, &p).await.unwrap();
        assert_eq!(result["list"], "WAN");
    }

    #[tokio::test]
    async fn list_bridge_hosts_calls_correct_path() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/rest/interface/bridge/host"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"mac-address": "00:2B:67:0B:72:50", "on-interface": "ether6", "bridge": "bridge"}
            ])))
            .expect(1)
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let result = list_bridge_hosts(&client).await.unwrap();
        assert_eq!(result[0]["on-interface"], "ether6");
    }

    #[tokio::test]
    async fn list_bridge_ports_calls_correct_path() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/rest/interface/bridge/port"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {".id": "*4", "interface": "ether6", "bridge": "bridge"}
            ])))
            .expect(1)
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let result = list_bridge_ports(&client).await.unwrap();
        assert_eq!(result[0]["interface"], "ether6");
    }

    #[tokio::test]
    async fn set_bridge_port_patches_only_given_fields() {
        use wiremock::matchers::body_json;
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/rest/interface/bridge/port/*4"))
            .and(body_json(json!({"bridge": "bridge-ci"})))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(
                    json!({".id": "*4", "interface": "ether6", "bridge": "bridge-ci"}),
                ),
            )
            .expect(1)
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let p = SetBridgePortParams {
            id: crate::params::RouterOsId::try_from("*4").unwrap(),
            bridge: Some("bridge-ci".into()),
            comment: None,
        };
        let result = set_bridge_port(&client, &p).await.unwrap();
        assert_eq!(result["bridge"], "bridge-ci");
    }

    #[tokio::test]
    async fn set_bridge_port_rejects_empty_update() {
        let client = RouterosClient::for_test("http://127.0.0.1:9");
        let p = SetBridgePortParams {
            id: crate::params::RouterOsId::try_from("*4").unwrap(),
            bridge: None,
            comment: None,
        };
        assert!(set_bridge_port(&client, &p).await.is_err());
    }

    #[tokio::test]
    async fn add_and_remove_bridge_port() {
        use wiremock::matchers::body_json;
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/rest/interface/bridge/port"))
            .and(body_json(
                json!({"bridge": "bridge", "interface": "wlan1", "pvid": "10"}),
            ))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({".id": "*7", "bridge": "bridge", "interface": "wlan1"})),
            )
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path("/rest/interface/bridge/port/*7"))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let p = AddBridgePortParams {
            bridge: "bridge".into(),
            interface: "wlan1".into(),
            pvid: Some(10),
            comment: None,
            disabled: None,
        };
        let added = add_bridge_port(&client, &p).await.unwrap();
        assert_eq!(added[".id"], "*7");
        let id = crate::params::RouterOsId::try_from("*7").unwrap();
        remove_bridge_port(&client, &id).await.unwrap();
    }
    fn ethernet_params() -> SetEthernetParams {
        SetEthernetParams {
            id: None,
            name: None,
            auto_negotiation: None,
            speed: None,
            advertise: None,
            disabled: None,
            comment: None,
        }
    }

    #[tokio::test]
    async fn list_ethernet_calls_correct_path() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/rest/interface/ethernet"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {
                    ".id": "*2",
                    "name": "sfp-sfpplus1",
                    "auto-negotiation": "true",
                    "mac-address": "AA:BB:CC:DD:EE:FF"
                }
            ])))
            .expect(1)
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let result = list_ethernet(&client).await.unwrap();
        assert_eq!(result[0]["name"], "sfp-sfpplus1");
    }

    #[tokio::test]
    async fn monitor_ethernet_runs_once() {
        use wiremock::matchers::body_json;
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/rest/interface/ethernet/monitor"))
            .and(body_json(json!({"numbers": "sfp-sfpplus1", "once": ""})))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
                "name": "sfp-sfpplus1",
                "status": "link-ok",
                "rate": "1Gbps",
                "sfp-module-present": "true",
                "sfp-vendor-name": "ExampleVendor"
            }])))
            .expect(1)
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let p = EthernetMonitorParams {
            interface: "sfp-sfpplus1".into(),
        };
        let result = monitor_ethernet(&client, &p).await.unwrap();
        assert_eq!(result[0]["status"], "link-ok");
    }

    #[tokio::test]
    async fn set_ethernet_by_name_resolves_id_and_patches_only_given_fields() {
        use wiremock::matchers::body_json;
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/rest/interface/ethernet"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {".id": "*1", "name": "ether1"},
                {".id": "*2", "name": "sfp-sfpplus1"}
            ])))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("PATCH"))
            .and(path("/rest/interface/ethernet/*2"))
            .and(body_json(json!({
                "auto-negotiation": "false",
                "speed": "1G-baseT-full"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                ".id": "*2", "name": "sfp-sfpplus1", "speed": "1G-baseT-full"
            })))
            .expect(1)
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let p = SetEthernetParams {
            name: Some("sfp-sfpplus1".into()),
            auto_negotiation: Some(false),
            speed: Some("1G-baseT-full".into()),
            ..ethernet_params()
        };
        let result = set_ethernet(&client, &p).await.unwrap();
        assert_eq!(result["speed"], "1G-baseT-full");
    }

    #[tokio::test]
    async fn set_ethernet_by_id_skips_the_listing() {
        use wiremock::matchers::body_json;
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/rest/interface/ethernet/*3"))
            .and(body_json(
                json!({"advertise": "1G-baseT-full,10G-baseT", "disabled": "false"}),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({".id": "*3"})))
            .expect(1)
            .mount(&server)
            .await;

        let client = RouterosClient::for_test(&server.uri());
        let p = SetEthernetParams {
            id: Some(RouterOsId::try_from("*3").unwrap()),
            advertise: Some("1G-baseT-full,10G-baseT".into()),
            disabled: Some(false),
            ..ethernet_params()
        };
        set_ethernet(&client, &p).await.unwrap();
    }

    #[tokio::test]
    async fn set_ethernet_refuses_unknown_name_empty_update_and_both_selectors() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/rest/interface/ethernet"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!([{".id": "*1", "name": "ether1"}])),
            )
            .mount(&server)
            .await;
        let client = RouterosClient::for_test(&server.uri());

        let unknown = SetEthernetParams {
            name: Some("ether9".into()),
            disabled: Some(true),
            ..ethernet_params()
        };
        let err = set_ethernet(&client, &unknown).await.unwrap_err();
        assert!(err.to_string().contains("no Ethernet interface"), "{err}");

        let empty = SetEthernetParams {
            name: Some("ether1".into()),
            ..ethernet_params()
        };
        let err = set_ethernet(&client, &empty).await.unwrap_err();
        assert!(err.to_string().contains("at least one"), "{err}");

        let both = SetEthernetParams {
            id: Some(RouterOsId::try_from("*1").unwrap()),
            name: Some("ether1".into()),
            disabled: Some(true),
            ..ethernet_params()
        };
        let err = set_ethernet(&client, &both).await.unwrap_err();
        assert!(err.to_string().contains("exactly one"), "{err}");
    }
}
