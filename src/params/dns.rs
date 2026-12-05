use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AddDnsStaticParams {
    #[schemars(description = "Hostname to resolve (e.g. 'nas.home.arpa')")]
    pub name: String,
    #[schemars(description = "IPv4 address to resolve to")]
    pub address: String,
    #[schemars(description = "TTL in seconds (default: 86400)")]
    pub ttl: Option<u32>,
    #[schemars(description = "Optional comment")]
    pub comment: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetDnsSettingsParams {
    #[schemars(description = "Comma-separated upstream DNS servers (servers), e.g. \
            '192.0.2.53,2001:db8::53'. Empty clears the list")]
    pub servers: Option<String>,
    #[schemars(
        description = "allow-remote-requests: answer DNS queries from other hosts. Firewall \
            port 53 from the WAN before enabling it"
    )]
    pub allow_remote_requests: Option<bool>,
}
