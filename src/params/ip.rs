use schemars::JsonSchema;
use serde::Deserialize;

use super::RouterOsId;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AddIpAddressParams {
    #[schemars(description = "IP address with prefix length (e.g. '192.168.1.1/24')")]
    pub address: String,
    #[schemars(description = "Interface to assign the address to (e.g. 'ether1', 'bridge')")]
    pub interface: String,
    #[schemars(description = "Optional comment")]
    pub comment: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetIpAddressParams {
    #[schemars(description = "Address .id as returned by list_ip_addresses (e.g. '*3')")]
    pub id: RouterOsId,
    #[schemars(description = "IP address with prefix length (e.g. '192.0.2.2/24')")]
    pub address: Option<String>,
    #[schemars(description = "Interface the address belongs to (e.g. 'ether1', 'bridge')")]
    pub interface: Option<String>,
    #[schemars(description = "Comment for the address")]
    pub comment: Option<String>,
    #[schemars(description = "Disable (true) or enable (false) the address")]
    pub disabled: Option<bool>,
}
