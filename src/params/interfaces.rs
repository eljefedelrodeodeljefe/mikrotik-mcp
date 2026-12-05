use schemars::JsonSchema;
use serde::Deserialize;

use super::RouterOsId;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetInterfaceParams {
    #[schemars(description = "Interface name (e.g. 'ether1', 'bridge')")]
    pub name: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct InterfaceNameParams {
    #[schemars(description = "Interface name or .id (e.g. 'pppoe-out1', 'ether1', '*10')")]
    pub interface: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AddInterfaceListMemberParams {
    #[schemars(description = "Interface list name (e.g. 'WAN', 'LAN')")]
    pub list: String,
    #[schemars(description = "Interface to add to the list")]
    pub interface: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetBridgePortParams {
    #[schemars(description = "Bridge port .id as returned by list_bridge_ports (e.g. '*4')")]
    pub id: RouterOsId,
    #[schemars(
        description = "Bridge to move the port into (e.g. 'bridge', 'bridge-ci'). The port \
            leaves its current bridge"
    )]
    pub bridge: Option<String>,
    #[schemars(description = "Comment for the bridge port entry")]
    pub comment: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AddBridgePortParams {
    #[schemars(description = "Bridge to add the port to (e.g. 'bridge')")]
    pub bridge: String,
    #[schemars(description = "Interface to add as a bridge port (e.g. 'ether2', 'wlan1')")]
    pub interface: String,
    #[schemars(description = "Port VLAN ID for untagged traffic (default 1)")]
    pub pvid: Option<u32>,
    #[schemars(description = "Comment for the bridge port entry")]
    pub comment: Option<String>,
    #[schemars(description = "Create the port disabled (default: false)")]
    pub disabled: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct EthernetMonitorParams {
    #[schemars(description = "Ethernet interface name or .id (e.g. 'ether1', 'sfp-sfpplus1')")]
    pub interface: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetEthernetParams {
    #[schemars(
        description = "Ethernet interface .id as returned by list_ethernet (e.g. '*2'). Pass \
            either id or name"
    )]
    pub id: Option<RouterOsId>,
    #[schemars(
        description = "Ethernet interface name (e.g. 'ether1', 'sfp-sfpplus1'). Pass either id \
            or name"
    )]
    pub name: Option<String>,
    #[schemars(
        description = "auto-negotiation: when off, the port uses the fixed speed given in speed"
    )]
    pub auto_negotiation: Option<bool>,
    #[schemars(
        description = "Fixed speed and duplex used while auto-negotiation is off, e.g. \
            '1G-baseT-full', '10G-baseSR-LR', '1G-baseX'"
    )]
    pub speed: Option<String>,
    #[schemars(
        description = "Comma-separated speeds advertised while auto-negotiation is on, e.g. \
            '1G-baseT-full,10G-baseT'"
    )]
    pub advertise: Option<String>,
    #[schemars(description = "Disable (true) or enable (false) the interface")]
    pub disabled: Option<bool>,
    #[schemars(description = "Comment for the interface")]
    pub comment: Option<String>,
}
