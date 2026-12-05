use rmcp::{
    RoleServer, ServerHandler,
    handler::server::{tool::ToolCallContext, wrapper::Parameters},
    model::{
        CallToolRequestParams, CallToolResult, Content, ErrorCode, ErrorData, ServerCapabilities,
        ServerInfo,
    },
    service::RequestContext,
    tool, tool_handler, tool_router,
};
use serde_json::Value;
use tracing::Instrument;

use crate::client::{RouterosClient, SftpTarget};
use crate::config::Config;
use crate::error::tool_error;
use crate::params::*;
use crate::tools;

pub struct MikrotikServer {
    client: RouterosClient,
    password: String,
    backup_encrypt: bool,
    writes_enabled: bool,
    backup_export: Option<SftpTarget>,
}

impl MikrotikServer {
    pub fn from_env() -> anyhow::Result<Self> {
        Self::from_config(Config::from_env()?)
    }

    pub fn from_config(c: Config) -> anyhow::Result<Self> {
        for w in &c.warnings {
            tracing::warn!("{w}");
        }
        Ok(Self {
            client: RouterosClient::new(
                &c.host,
                c.scheme,
                c.port,
                &c.username,
                &c.password,
                &c.tls,
            )?,
            password: c.password,
            backup_encrypt: c.backup_encrypt,
            writes_enabled: c.writes_enabled,
            backup_export: c.backup_export,
        })
    }

    fn ok(value: &Value) -> CallToolResult {
        CallToolResult::success(vec![Content::text(
            serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string()),
        )])
    }

    fn ok_msg(msg: &str) -> CallToolResult {
        CallToolResult::success(vec![Content::text(msg)])
    }

    fn guard_write(&self) -> Result<(), ErrorData> {
        if self.writes_enabled {
            Ok(())
        } else {
            Err(ErrorData::new(
                ErrorCode::INVALID_REQUEST,
                "write operations are disabled — set MIKROTIK_ALLOW_WRITES=true to enable",
                None,
            ))
        }
    }

    /// Refuses a disruptive tool unless the call carries `confirm: true`.
    fn require_confirm(confirm: bool, what: &str) -> Result<(), ErrorData> {
        if confirm {
            Ok(())
        } else {
            Err(ErrorData::new(
                ErrorCode::INVALID_PARAMS,
                format!("{what}: ask the user, then call again with confirm=true"),
                None,
            ))
        }
    }

    fn require_field<'a>(value: &'a str, field: &str) -> Result<&'a str, ErrorData> {
        if value.trim().is_empty() {
            Err(ErrorData::new(
                ErrorCode::INVALID_PARAMS,
                format!("'{field}' is required and must not be empty"),
                None,
            ))
        } else {
            Ok(value)
        }
    }
}

#[tool_router]
impl MikrotikServer {
    // ── System ────────────────────────────────────────────────────────────────

    #[tool(
        description = "Get RouterBOARD info from /system/routerboard — model, serial-number, \
            current-firmware and upgrade-firmware. A current-firmware older than \
            upgrade-firmware means /system routerboard upgrade and a reboot are pending"
    )]
    async fn get_routerboard(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::system::get_routerboard(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Get RouterOS system resources: CPU load, free memory, uptime, version, board name"
    )]
    async fn get_system_resources(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::system::get_resources(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Get device identity (hostname)")]
    async fn get_system_identity(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::system::get_identity(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Set the device identity (hostname) — /system identity set name=...")]
    async fn set_system_identity(
        &self,
        Parameters(p): Parameters<SetSystemIdentityParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.name, "name")?;
        let data = tools::system::set_identity(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Get NTP settings (/system/ntp/client and /system/ntp/server): client \
            enabled, servers, mode, sync status; server enabled, broadcast"
    )]
    async fn get_ntp(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::system::get_ntp(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Configure the NTP client (/system/ntp/client set): enabled (yes/no), \
            servers (comma-separated), mode. Only the fields given change"
    )]
    async fn set_ntp_client(
        &self,
        Parameters(p): Parameters<SetNtpClientParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::system::set_ntp_client(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Configure the NTP server (/system/ntp/server set): enabled (yes/no), \
            broadcast (yes/no). It answers on UDP 123 to whatever the input firewall admits; \
            the defconf firewall admits the LAN only. Enable the client first so it serves \
            synchronized time"
    )]
    async fn set_ntp_server(
        &self,
        Parameters(p): Parameters<SetNtpServerParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::system::set_ntp_server(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Get recent system log entries, optionally filtered by topic and count")]
    async fn get_logs(
        &self,
        Parameters(p): Parameters<GetLogsParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let data = tools::system::get_logs(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Save an encrypted binary .backup on the device, then export it: when MIKROTIK_BACKUP_SFTP_HOST is set the router pushes it out over SFTP (works with inbound FTP disabled); otherwise it is downloaded over FTP to output_path. Encrypted with MIKROTIK_PASSWORD by default."
    )]
    async fn save_backup(
        &self,
        Parameters(p): Parameters<SaveBackupParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let msg = tools::system::save_backup(
            &self.client,
            &p,
            &self.password,
            self.backup_encrypt,
            self.backup_export.as_ref(),
        )
        .await
        .map_err(tool_error)?;
        Ok(Self::ok_msg(&msg))
    }

    #[tool(
        description = "Upload a local .backup file to the device and load it. Decrypted with MIKROTIK_PASSWORD by default. WARNING: device will reboot after restore. Requires confirm=true, set only after the user has approved this restore."
    )]
    async fn restore_backup(
        &self,
        Parameters(p): Parameters<RestoreBackupParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        if !p.confirm {
            return Err(ErrorData::new(
                ErrorCode::INVALID_PARAMS,
                "restore_backup reboots the device and replaces its configuration: ask the user, \
                    then call again with confirm=true",
                None,
            ));
        }
        let msg =
            tools::system::restore_backup(&self.client, &p, &self.password, self.backup_encrypt)
                .await
                .map_err(tool_error)?;
        Ok(Self::ok_msg(&msg))
    }

    #[tool(
        description = "Get the system clock (/system/clock): date, time, time-zone-name, \
            time-zone-autodetect, gmt-offset, dst-active"
    )]
    async fn get_clock(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::system::get_clock(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set the system clock (/system/clock set): date, time, time-zone-name, \
            time-zone-autodetect. Only the fields given change. With the NTP client \
            synchronized, NTP overrides a manual date and time"
    )]
    async fn set_clock(
        &self,
        Parameters(p): Parameters<SetClockParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::system::set_clock(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Reboot the device (/system reboot). RouterOS answers, then goes down; \
            it is unreachable until it is back up, usually one to three minutes. Requires confirm=true, set only after the user \
            has approved this reboot"
    )]
    async fn reboot(
        &self,
        Parameters(p): Parameters<ConfirmParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_confirm(p.confirm, "reboot restarts the device")?;
        let msg = tools::system::reboot(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg(&msg))
    }

    #[tool(
        description = "List installed packages (/system/package): name, version, build-time, \
            disabled, and scheduled (an install or uninstall waiting for the next reboot)"
    )]
    async fn list_packages(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::system::list_packages(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Get /system/package/update: channel, installed-version, latest-version, \
            status. check_for_updates=true first runs check-for-updates for 15 s (the router \
            must reach the MikroTik download server) and adds its final status as \
            check-status, e.g. 'System is already up to date' or 'ERROR: could not resolve \
            dns name'"
    )]
    async fn get_package_update(
        &self,
        Parameters(p): Parameters<GetPackageUpdateParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let data = tools::system::get_package_update(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Install the latest RouterOS version on the update channel \
            (/system package update install): the router downloads the packages, then reboots \
            to install them. Run get_package_update with check_for_updates=true first. Without \
            internet access, put the .npk files in Files and call reboot instead. Requires \
            confirm=true, set only after the user has approved this upgrade"
    )]
    async fn install_package_update(
        &self,
        Parameters(p): Parameters<ConfirmParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_confirm(
            p.confirm,
            "install_package_update upgrades and reboots the device",
        )?;
        let msg = tools::system::install_package_update(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg(&msg))
    }

    #[tool(
        description = "Upgrade the RouterBOOT firmware (/system routerboard upgrade) to the \
            upgrade-firmware version in /system/routerboard. It is written to the boot loader \
            and takes effect at the next reboot, which this does not start. Do not cut power \
            while it is written. Requires confirm=true, set only after the user has approved \
            this upgrade"
    )]
    async fn upgrade_routerboard(
        &self,
        Parameters(p): Parameters<ConfirmParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_confirm(p.confirm, "upgrade_routerboard rewrites the boot loader")?;
        let data = tools::system::upgrade_routerboard(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Get the device mode (/system/device-mode): mode (advanced, home, basic, \
            rose) and which features it allows (container, fetch, scheduler, \
            install-any-version, ...). Read-only here: /system device-mode update waits for a \
            press of the mode button or a cold reboot and is cancelled when its session ends, \
            and the REST API closes the session, so change it from a console session (SSH or \
            the WinBox terminal) held open until it is confirmed"
    )]
    async fn get_device_mode(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::system::get_device_mode(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    // ── Interfaces ────────────────────────────────────────────────────────────

    #[tool(
        description = "List bridge ports from /interface/bridge/port — interface, bridge, pvid, \
            hw offload, and STP role/status. Use the .id with set_bridge_port"
    )]
    async fn list_bridge_ports(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::interfaces::list_bridge_ports(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List the bridge host table from /interface/bridge/host — MAC address, \
            on-interface, bridge, vid, and whether each entry is local, dynamic, or external. \
            Shows which port a host is behind"
    )]
    async fn list_bridge_hosts(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::interfaces::list_bridge_hosts(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set a bridge port in /interface/bridge/port — move it to another bridge \
            and/or set its comment. Moving a port drops its link-layer traffic onto the new \
            bridge immediately; hosts behind it keep their old DHCP lease until they renew"
    )]
    async fn set_bridge_port(
        &self,
        Parameters(p): Parameters<SetBridgePortParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::interfaces::set_bridge_port(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Add an interface to a bridge (/interface/bridge/port add): bridge, \
            interface, pvid, comment. Its traffic joins the bridge at once; IP addresses and \
            DHCP belong on the bridge, not on the port"
    )]
    async fn add_bridge_port(
        &self,
        Parameters(p): Parameters<AddBridgePortParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.bridge, "bridge")?;
        Self::require_field(&p.interface, "interface")?;
        let data = tools::interfaces::add_bridge_port(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Remove a bridge port by .id (from list_bridge_ports). The interface \
            leaves the bridge; hosts behind it lose their link to it at once"
    )]
    async fn remove_bridge_port(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::interfaces::remove_bridge_port(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    #[tool(
        description = "List all network interfaces with type, MAC address, MTU, and running status"
    )]
    async fn list_interfaces(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::interfaces::list_interfaces(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List wireless registration table — connected clients with MAC, SSID, signal strength, TX/RX rate, and uptime"
    )]
    async fn list_wireless_registrations(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::interfaces::list_wireless_registrations(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List Ethernet interfaces from /interface/ethernet — name, \
            auto-negotiation, speed, advertise, sfp-rate-select, mtu, disabled. Use the .id or \
            name with set_ethernet"
    )]
    async fn list_ethernet(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::interfaces::list_ethernet(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Monitor an Ethernet interface once (/interface/ethernet monitor once) — \
            status, rate, full-duplex, auto-negotiation, advertising, \
            link-partner-advertising and, for SFP cages, sfp-module-present, sfp-vendor-name, \
            sfp-vendor-part-number, sfp-temperature, sfp-rx-power, sfp-tx-power"
    )]
    async fn monitor_ethernet(
        &self,
        Parameters(p): Parameters<EthernetMonitorParams>,
    ) -> Result<CallToolResult, ErrorData> {
        Self::require_field(&p.interface, "interface")?;
        let data = tools::interfaces::monitor_ethernet(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set an Ethernet interface (/interface/ethernet set) by id or name: \
            auto-negotiation, speed, advertise, disabled, comment. Only the fields given \
            change. The link renegotiates at once; disabling the port this server talks \
            through cuts it off"
    )]
    async fn set_ethernet(
        &self,
        Parameters(p): Parameters<SetEthernetParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::interfaces::set_ethernet(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Get details for a specific interface by name")]
    async fn get_interface(
        &self,
        Parameters(p): Parameters<GetInterfaceParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let data = tools::interfaces::get_interface(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Enable an interface — /interface enable. Accepts the interface name or .id."
    )]
    async fn enable_interface(
        &self,
        Parameters(p): Parameters<InterfaceNameParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.interface, "interface")?;
        tools::interfaces::enable_interface(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("enabled"))
    }

    #[tool(
        description = "Disable an interface — /interface disable. Accepts the interface name or .id. \
            Disabling a WAN interface (e.g. pppoe-out1) withdraws its routes."
    )]
    async fn disable_interface(
        &self,
        Parameters(p): Parameters<InterfaceNameParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.interface, "interface")?;
        tools::interfaces::disable_interface(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("disabled"))
    }

    #[tool(
        description = "List interface-list members — which interfaces belong to which list (e.g. WAN, LAN)"
    )]
    async fn list_interface_list_members(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::interfaces::list_interface_list_members(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Add an interface to an interface list (e.g. add lte1 to WAN)")]
    async fn add_interface_list_member(
        &self,
        Parameters(p): Parameters<AddInterfaceListMemberParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.list, "list")?;
        Self::require_field(&p.interface, "interface")?;
        let data = tools::interfaces::add_interface_list_member(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Remove an interface-list member by .id")]
    async fn remove_interface_list_member(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::interfaces::remove_interface_list_member(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    // ── IP Addresses ──────────────────────────────────────────────────────────

    #[tool(description = "List all IP addresses assigned to interfaces")]
    async fn list_ip_addresses(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::ip::list_addresses(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Assign an IP address (with prefix) to an interface")]
    async fn add_ip_address(
        &self,
        Parameters(p): Parameters<AddIpAddressParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::ip::add_address(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List IP pools (/ip/pool) — the address ranges DHCP servers hand out. Use this to check whether an address falls inside a dynamic range before pinning it with a static lease"
    )]
    async fn list_ip_pools(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::ip::list_pools(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Remove an IP address by its .id (from list_ip_addresses)")]
    async fn remove_ip_address(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::ip::remove_address(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    #[tool(
        description = "Set an IP address (/ip/address set) by .id from list_ip_addresses: \
            address, interface, comment, disabled. Only the fields given change. Changing or \
            disabling the address this server connects through cuts the session"
    )]
    async fn set_ip_address(
        &self,
        Parameters(p): Parameters<SetIpAddressParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::ip::set_address(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    // ── Firewall — filter ─────────────────────────────────────────────────────

    #[tool(description = "List firewall filter rules (input / forward / output chains)")]
    async fn list_firewall_filter(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::firewall::list_filter(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Add a firewall filter rule (/ip/firewall/filter add). place-before \
            inserts it before an existing rule; without it the rule is appended, after any \
            final drop rule"
    )]
    async fn add_firewall_filter(
        &self,
        Parameters(p): Parameters<AddFirewallFilterParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::firewall::add_filter(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set properties of an existing firewall filter rule (/ip/firewall/filter \
            set) by .id from list_firewall_filter, e.g. add in-interface-list to it. Only the fields \
            given change; a property cannot be unset"
    )]
    async fn set_firewall_filter(
        &self,
        Parameters(p): Parameters<SetFirewallFilterParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::firewall::set_filter(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Move a firewall filter rule (/ip/firewall/filter move) before the rule \
            given as destination, or to the end without one. Rules are matched top to bottom"
    )]
    async fn move_firewall_filter(
        &self,
        Parameters(p): Parameters<MoveFirewallRuleParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::firewall::move_rule(&self.client, tools::firewall::RuleTable::Filter, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Remove a firewall filter rule by .id")]
    async fn remove_firewall_filter(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::firewall::remove_filter(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    // ── Firewall — NAT ────────────────────────────────────────────────────────

    #[tool(description = "List NAT rules (srcnat / dstnat chains)")]
    async fn list_firewall_nat(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::firewall::list_nat(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Add a NAT rule (masquerade, port-forward, etc.). place-before inserts \
            it before an existing rule; without it the rule is appended"
    )]
    async fn add_firewall_nat(
        &self,
        Parameters(p): Parameters<AddFirewallNatParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::firewall::add_nat(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set properties of an existing firewall nat rule (/ip/firewall/nat \
            set) by .id from list_firewall_nat, e.g. add in-interface-list to it. Only the fields \
            given change; a property cannot be unset"
    )]
    async fn set_firewall_nat(
        &self,
        Parameters(p): Parameters<SetFirewallNatParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::firewall::set_nat(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Move a firewall nat rule (/ip/firewall/nat move) before the rule \
            given as destination, or to the end without one. Rules are matched top to bottom"
    )]
    async fn move_firewall_nat(
        &self,
        Parameters(p): Parameters<MoveFirewallRuleParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::firewall::move_rule(&self.client, tools::firewall::RuleTable::Nat, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Remove a NAT rule by .id")]
    async fn remove_firewall_nat(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::firewall::remove_nat(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    // ── Firewall — mangle ─────────────────────────────────────────────────────

    #[tool(
        description = "List firewall mangle rules (prerouting / forward / postrouting marking, MSS)"
    )]
    async fn list_firewall_mangle(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::firewall::list_mangle(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Add a firewall mangle rule — e.g. action=change-mss new-mss=clamp-to-pmtu \
            protocol=tcp tcp-flags=syn out-interface-list=WAN to clamp MSS on a WAN/LTE uplink, \
            or mark-connection / mark-routing for policy routing"
    )]
    async fn add_firewall_mangle(
        &self,
        Parameters(p): Parameters<AddFirewallMangleParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.chain, "chain")?;
        Self::require_field(&p.action, "action")?;
        let data = tools::firewall::add_mangle(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set properties of an existing firewall mangle rule (/ip/firewall/mangle \
            set) by .id from list_firewall_mangle, e.g. add in-interface-list to it. Only the fields \
            given change; a property cannot be unset"
    )]
    async fn set_firewall_mangle(
        &self,
        Parameters(p): Parameters<SetFirewallMangleParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::firewall::set_mangle(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Move a firewall mangle rule (/ip/firewall/mangle move) before the rule \
            given as destination, or to the end without one. Rules are matched top to bottom"
    )]
    async fn move_firewall_mangle(
        &self,
        Parameters(p): Parameters<MoveFirewallRuleParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::firewall::move_rule(&self.client, tools::firewall::RuleTable::Mangle, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Remove a firewall mangle rule by .id")]
    async fn remove_firewall_mangle(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::firewall::remove_mangle(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    // ── Firewall — address list ───────────────────────────────────────────────

    #[tool(description = "List firewall address-list entries (name, address, timeout, dynamic)")]
    async fn list_firewall_address_list(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::firewall::list_address_list(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Add an entry to a firewall address-list — an IP, CIDR subnet, or range \
            grouped under a list name for use with src-address-list / dst-address-list matchers"
    )]
    async fn add_firewall_address_list(
        &self,
        Parameters(p): Parameters<AddFirewallAddressListParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.list, "list")?;
        Self::require_field(&p.address, "address")?;
        let data = tools::firewall::add_address_list(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Remove a firewall address-list entry by .id")]
    async fn remove_firewall_address_list(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::firewall::remove_address_list(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    // ── DHCP ──────────────────────────────────────────────────────────────────

    #[tool(description = "List configured DHCP servers and their interfaces / address pools")]
    async fn list_dhcp_servers(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::dhcp::list_servers(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "List DHCP leases — both dynamic and static bindings")]
    async fn list_dhcp_leases(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::dhcp::list_leases(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Create a static DHCP lease: bind a MAC address to a fixed IP")]
    async fn add_dhcp_static_lease(
        &self,
        Parameters(p): Parameters<AddDhcpStaticLeaseParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::dhcp::add_static_lease(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Convert an existing dynamic DHCP lease into a static one (/ip/dhcp-server/lease/make-static). Preferred over add_dhcp_static_lease when the client already holds a dynamic lease — it pins the binding in place instead of creating a second lease for the same MAC"
    )]
    async fn make_dhcp_lease_static(
        &self,
        Parameters(p): Parameters<DhcpLeaseIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::dhcp::make_lease_static(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Update properties of an existing DHCP lease by .id (/ip/dhcp-server/lease/set) — address, mac_address, comment, server. Only the properties you supply are changed"
    )]
    async fn set_dhcp_lease(
        &self,
        Parameters(p): Parameters<SetDhcpLeaseParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::dhcp::set_lease(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Remove a DHCP lease by .id")]
    async fn remove_dhcp_lease(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::dhcp::remove_lease(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    #[tool(
        description = "List DHCP server networks (/ip/dhcp-server/network): address, gateway, \
            dns-server, ntp-server, domain handed to clients"
    )]
    async fn list_dhcp_networks(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::dhcp::list_networks(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set a DHCP server network (/ip/dhcp-server/network set) by .id: \
            gateway, dns-server, ntp-server, domain, comment. Only the fields given change; \
            clients get them at their next lease renewal"
    )]
    async fn set_dhcp_network(
        &self,
        Parameters(p): Parameters<SetDhcpNetworkParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::dhcp::set_network(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    // ── DHCP client ───────────────────────────────────────────────────────────

    #[tool(
        description = "List DHCP clients (/ip/dhcp-client): interface, status, address, \
            gateway, add-default-route, default-route-distance, use-peer-dns, use-peer-ntp"
    )]
    async fn list_dhcp_clients(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::dhcp::list_clients(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Add a DHCP client on an interface (/ip/dhcp-client add): \
            add-default-route, default-route-distance, use-peer-dns, use-peer-ntp, comment. A \
            client with a higher default-route-distance gives a backup default route"
    )]
    async fn add_dhcp_client(
        &self,
        Parameters(p): Parameters<AddDhcpClientParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.interface, "interface")?;
        let data = tools::dhcp::add_client(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set a DHCP client (/ip/dhcp-client set) by .id from list_dhcp_clients. \
            Only the fields given change"
    )]
    async fn set_dhcp_client(
        &self,
        Parameters(p): Parameters<SetDhcpClientParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::dhcp::set_client(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Remove a DHCP client by .id. Its address and default route go with it")]
    async fn remove_dhcp_client(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::dhcp::remove_client(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    // ── DNS ───────────────────────────────────────────────────────────────────

    #[tool(
        description = "Get DNS settings: upstream servers, cache max TTL / size, DoH configuration"
    )]
    async fn get_dns_settings(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::dns::get_settings(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set DNS settings (/ip/dns set): servers (comma-separated), \
            allow-remote-requests. Only the fields given change"
    )]
    async fn set_dns_settings(
        &self,
        Parameters(p): Parameters<SetDnsSettingsParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::dns::set_settings(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "List static DNS A records configured on the router")]
    async fn list_dns_static(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::dns::list_static(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Add a static DNS A record (useful for local .home.arpa hostnames)")]
    async fn add_dns_static(
        &self,
        Parameters(p): Parameters<AddDnsStaticParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::dns::add_static(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Remove a static DNS entry by .id")]
    async fn remove_dns_static(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::dns::remove_static(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    // ── Routes & Neighbors ────────────────────────────────────────────────────

    #[tool(
        description = "List IP routing table entries including active routes, gateway, and distance"
    )]
    async fn list_routes(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::network::list_routes(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Add a static route to /ip/route — set distance=2 with check-gateway=ping \
            for a failover route that becomes active only when the primary gateway is unreachable"
    )]
    async fn add_route(
        &self,
        Parameters(p): Parameters<AddRouteParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.dst_address, "dst_address")?;
        Self::require_field(&p.gateway, "gateway")?;
        let data = tools::network::add_route(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Remove a static route by .id (from list_routes)")]
    async fn remove_route(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::network::remove_route(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    #[tool(
        description = "List IP neighbors discovered via neighbor discovery protocols (CDP/LLDP/MNDP) \
            — shows board model, identity, IP address, MAC, interface, and uptime for each neighbor"
    )]
    async fn list_neighbors(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::network::list_neighbors(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List the ARP table from /ip/arp — IP address, MAC address, interface, and \
            whether each entry is dynamic, complete, or static. Finds hosts with static IPs that \
            have no DHCP lease"
    )]
    async fn list_arp(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::network::list_arp(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    // ── CAPsMAN ───────────────────────────────────────────────────────────────

    #[tool(
        description = "Get the CAPsMAN manager settings from /caps-man/manager — whether the \
            manager is enabled, its certificate and ca-certificate, require-peer-certificate, \
            and upgrade-policy. This is legacy CAPsMAN (wireless package), not \
            /interface/wifi/capsman"
    )]
    async fn get_capsman_manager(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::capsman::get_capsman_manager(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List CAPs connected to the manager from /caps-man/remote-cap — base-mac, \
            board, identity, serial, number of radios, version, and state (should be Run for a \
            CAP that has finished joining)"
    )]
    async fn list_capsman_remote_caps(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::capsman::list_capsman_remote_caps(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List radios provided by connected CAPs from /caps-man/radio — radio-mac, \
            the capN interface it backs, remote-cap-identity, and whether the radio is \
            provisioned"
    )]
    async fn list_capsman_radios(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::capsman::list_capsman_radios(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List CAPsMAN interfaces from /caps-man/interface — the capN master and \
            slave interfaces, their configuration, radio-mac, current-channel, current-state, \
            and registered client counts. Inline security.passphrase is replaced by a \
            security.passphrase-set flag"
    )]
    async fn list_capsman_interfaces(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::capsman::list_capsman_interfaces(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List clients associated to CAPsMAN-managed interfaces from \
            /caps-man/registration-table — mac-address, interface, ssid, rx-signal, tx/rx rates, \
            bytes, and uptime"
    )]
    async fn list_capsman_registrations(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::capsman::list_capsman_registrations(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List CAPsMAN configuration profiles from /caps-man/configuration — name, \
            ssid, country, installation, and the channel, datapath and security profiles each \
            one references. Inline security.passphrase is replaced by a \
            security.passphrase-set flag"
    )]
    async fn list_capsman_configurations(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::capsman::list_capsman_configurations(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List CAPsMAN provisioning rules from /caps-man/provisioning — action, \
            hw-supported-modes, radio-mac, identity-regexp, and the master-configuration and \
            slave-configurations applied to a matching radio. Rules are matched in list order"
    )]
    async fn list_capsman_provisioning(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::capsman::list_capsman_provisioning(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List CAPsMAN channel profiles from /caps-man/channel — name, band, \
            frequency, extension-channel, and secondary-frequency"
    )]
    async fn list_capsman_channels(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::capsman::list_capsman_channels(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List CAPsMAN datapath profiles from /caps-man/datapath — name, bridge, \
            local-forwarding, and vlan settings that decide where client traffic is placed"
    )]
    async fn list_capsman_datapaths(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::capsman::list_capsman_datapaths(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set a CAPsMAN channel profile in /caps-man/channel — frequency and/or \
            extension-channel. CAPs using the profile are re-provisioned and their clients \
            reconnect"
    )]
    async fn set_capsman_channel(
        &self,
        Parameters(p): Parameters<SetCapsmanChannelParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::wifi::set_capsman_channel(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set a CAPsMAN configuration profile in /caps-man/configuration, given by \
            .id or name — ssid, channel, security, datapath, country, installation, hide-ssid, \
            comment. Only the given properties are set; a property cannot be unset or cleared \
            (e.g. detaching a security profile). CAPs using the profile are \
            re-provisioned and their clients reconnect. Passphrases in the reply are replaced \
            by a <key>-set flag"
    )]
    async fn set_capsman_configuration(
        &self,
        Parameters(p): Parameters<SetCapsmanConfigurationParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::wifi::set_capsman_configuration(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    // ── WiFi (/interface/wifi) ────────────────────────────────────────────────

    #[tool(
        description = "List WiFi interfaces from /interface/wifi — name, configuration, channel, \
            radio-mac, master-interface, and running/inactive state. Includes the dynamic \
            CAPsMAN-managed wcapN interfaces on a WiFi CAPsMAN manager. Inline \
            security.passphrase is replaced by a security.passphrase-set flag"
    )]
    async fn list_wifi_interfaces(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::wifi::list_wifi_interfaces(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Monitor a WiFi interface once (/interface/wifi monitor once) — state \
            (e.g. running, cac for a DFS channel availability check, managed-by-capsman), \
            channel, registered-peers, authorized-peers, and tx-power"
    )]
    async fn monitor_wifi_interface(
        &self,
        Parameters(p): Parameters<WifiMonitorParams>,
    ) -> Result<CallToolResult, ErrorData> {
        Self::require_field(&p.interface, "interface")?;
        let data = tools::wifi::monitor_wifi_interface(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List WiFi clients from /interface/wifi/registration-table — interface, \
            mac-address, ssid, signal, tx-rate, rx-rate, bytes, and uptime. On a WiFi CAPsMAN \
            manager this covers clients of every managed CAP"
    )]
    async fn list_wifi_registrations(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::wifi::list_wifi_registrations(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List WiFi radios from /interface/wifi/radio — radio-mac, interface, cap, \
            supported bands, and current-channels"
    )]
    async fn list_wifi_radios(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::wifi::list_wifi_radios(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List WiFi channel profiles from /interface/wifi/channel — name, band, \
            frequency, and width"
    )]
    async fn list_wifi_channels(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::wifi::list_wifi_channels(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List WiFi configuration profiles from /interface/wifi/configuration — \
            name, mode, ssid, country, installation, and the channel, security and datapath \
            each one references. Passphrases are not returned: inline security.passphrase is \
            replaced by a security.passphrase-set flag"
    )]
    async fn list_wifi_configurations(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::wifi::list_wifi_configurations(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set a WiFi configuration profile in /interface/wifi/configuration, given \
            by .id or name — ssid, channel, security, datapath, country, installation, mode, \
            hide-ssid, disabled, comment. Only the given properties are set; a property cannot \
            be unset or cleared (e.g. detaching a security profile). Interfaces using \
            the profile, including CAPsMAN-provisioned ones, restart and their clients \
            reconnect. Passphrases in the reply are replaced by a <key>-set flag"
    )]
    async fn set_wifi_configuration(
        &self,
        Parameters(p): Parameters<SetWifiConfigurationParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::wifi::set_wifi_configuration(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "List CAPs connected to the WiFi CAPsMAN from \
            /interface/wifi/capsman/remote-cap — identity, address, base-mac, board-name, \
            serial, version, connected-time, and state. This is the WiFi manager, not legacy \
            /caps-man")]
    async fn list_wifi_capsman_remote_caps(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::wifi::list_wifi_capsman_remote_caps(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Provision a WiFi radio again (/interface/wifi/radio provision) — \
            re-applies the CAPsMAN provisioning rules to that radio, restarting it. Use this \
            to restart a dynamic wcapN interface, which /interface/wifi disable refuses. A \
            DFS channel runs its channel availability check again before going on air"
    )]
    async fn provision_wifi_radio(
        &self,
        Parameters(p): Parameters<ProvisionWifiRadioParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::wifi::provision_wifi_radio(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    // ── Wireless (legacy) ─────────────────────────────────────────────────────

    #[tool(
        description = "List legacy wireless interfaces (/interface/wireless, the wireless \
            package on 802.11ac and older radios): name, mode, ssid, band, frequency, \
            security-profile, disabled. /interface/wifi radios are under list_wifi_interfaces"
    )]
    async fn list_wireless_interfaces(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::wireless::list_interfaces(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Get one legacy wireless interface (/interface/wireless) by name")]
    async fn get_wireless_interface(
        &self,
        Parameters(p): Parameters<GetWirelessInterfaceParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let data = tools::wireless::get_interface(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set a legacy wireless interface (/interface/wireless set), by id or \
            name: mode (station, ap-bridge, ...), ssid, security-profile, \
            default-authentication, wps-mode, band, frequency, channel-width, country, \
            disabled, comment. Only the fields given change; a property cannot be unset. \
            Changing mode, band or frequency restarts the radio and drops its clients"
    )]
    async fn set_wireless_interface(
        &self,
        Parameters(p): Parameters<SetWirelessInterfaceParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::wireless::set_interface(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "List legacy wireless security profiles \
            (/interface/wireless/security-profiles): mode, authentication-types, ciphers. Keys \
            and passwords are never returned; a <key>-set flag says whether one is configured")]
    async fn list_wireless_security_profiles(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::wireless::list_security_profiles(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Add a legacy wireless security profile \
            (/interface/wireless/security-profiles add): name, mode, authentication-types, \
            unicast-ciphers, group-ciphers, wpa-pre-shared-key, wpa2-pre-shared-key. Keys are \
            write-only and redacted in the result")]
    async fn add_wireless_security_profile(
        &self,
        Parameters(p): Parameters<AddWirelessSecurityProfileParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.name, "name")?;
        let data = tools::wireless::add_security_profile(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set a legacy wireless security profile, by id or name: mode, \
            authentication-types, ciphers, wpa-pre-shared-key, wpa2-pre-shared-key, comment. \
            Only the fields given change. Keys are write-only and redacted in the result. \
            Interfaces using the profile reconnect their clients"
    )]
    async fn set_wireless_security_profile(
        &self,
        Parameters(p): Parameters<SetWirelessSecurityProfileParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::wireless::set_security_profile(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Remove a legacy wireless security profile by .id (from \
            list_wireless_security_profiles). RouterOS refuses one still in use"
    )]
    async fn remove_wireless_security_profile(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::wireless::remove_security_profile(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    #[tool(description = "List the legacy wireless connect list \
            (/interface/wireless/connect-list): rules a station interface uses to pick an AP \
            (interface, ssid, mac-address, security-profile, connect), matched top to bottom")]
    async fn list_wireless_connect_list(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::wireless::list_connect_list(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Add a legacy wireless connect-list rule: interface, ssid, mac-address, \
            security-profile, connect (yes/no), signal-range, place-before. With \
            default-authentication=no on the interface, a station connects only to APs a rule \
            allows"
    )]
    async fn add_wireless_connect_list(
        &self,
        Parameters(p): Parameters<AddWirelessConnectListParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.interface, "interface")?;
        let data = tools::wireless::add_connect_list(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Remove a legacy wireless connect-list rule by .id")]
    async fn remove_wireless_connect_list(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::wireless::remove_connect_list(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    // ── LTE ───────────────────────────────────────────────────────────────────

    #[tool(
        description = "Get LTE/5G modem info for the named interface — signal strength \
            (RSRP, RSRQ, RSSI), operator, band, PIN status, and network registration state"
    )]
    async fn get_lte_info(
        &self,
        Parameters(p): Parameters<GetLteInfoParams>,
    ) -> Result<CallToolResult, ErrorData> {
        let data = tools::lte::get_lte_info(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    // ── Services ──────────────────────────────────────────────────────────────

    #[tool(
        description = "List IP services (/ip/service): name, port, available-from (address \
            on older RouterOS), certificate, tls-version, vrf, disabled. RouterOS 7.2x also \
            lists dynamic entries (resolver, ntp, discover, open connections), which cannot be \
            set"
    )]
    async fn list_ip_services(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::services::list_ip_services(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set a static IP service (/ip/service set) by id or name: disabled, \
            port, available-from, certificate, tls-version, max-sessions, vrf. Only the fields \
            given change. Disabling or moving the service this server talks to (www-ssl or \
            www) cuts it off"
    )]
    async fn set_ip_service(
        &self,
        Parameters(p): Parameters<SetIpServiceParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::services::set_ip_service(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Get MikroTik cloud settings (/ip/cloud): ddns-enabled, \
            ddns-update-interval, update-time, dns-name, public-address, status, \
            back-to-home-vpn"
    )]
    async fn get_ip_cloud(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::services::get_ip_cloud(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set MikroTik cloud settings (/ip/cloud set): ddns-enabled (current \
            RouterOS takes 'yes' or 'auto'), ddns-update-interval, update-time (boolean). \
            Only the fields given change"
    )]
    async fn set_ip_cloud(
        &self,
        Parameters(p): Parameters<SetIpCloudParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::services::set_ip_cloud(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Get MAC server settings: /tool/mac-server (MAC Telnet), \
            /tool/mac-server/mac-winbox and /tool/mac-server/ping, each with its \
            allowed-interface-list or enabled"
    )]
    async fn get_mac_server(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::services::get_mac_server(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Set MAC server settings: allowed-interface-list for MAC Telnet and for \
            MAC WinBox, and MAC ping enabled. Only the fields given change. Returns the \
            settings after the change"
    )]
    async fn set_mac_server(
        &self,
        Parameters(p): Parameters<SetMacServerParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::services::set_mac_server(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    // ── Logging ───────────────────────────────────────────────────────────────

    #[tool(description = "List logging rules (/system/logging): topics, action, prefix, disabled")]
    async fn list_logging_rules(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::logging::list_rules(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List logging actions (/system/logging/action): name, target (memory, \
            disk, echo, remote) and the target's settings"
    )]
    async fn list_logging_actions(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::logging::list_actions(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Add a logging rule (/system/logging add): topics (e.g. \
            'wireless,!debug') and the action that receives them (e.g. 'memory'), optional \
            prefix"
    )]
    async fn add_logging_rule(
        &self,
        Parameters(p): Parameters<AddLoggingRuleParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.topics, "topics")?;
        Self::require_field(&p.action, "action")?;
        let data = tools::logging::add_rule(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Remove a logging rule by .id (from list_logging_rules)")]
    async fn remove_logging_rule(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::logging::remove_rule(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    // ── Diagnostics ───────────────────────────────────────────────────────────

    #[tool(
        description = "Ping from the router (/ping): address, count (1..20, default 4), \
            interface, src-address, size, routing-table. Returns one entry per request; the \
            last carries sent, received, packet-loss, avg-rtt, and status on failure (e.g. \
            'no route to host'). Read-only"
    )]
    async fn ping(
        &self,
        Parameters(p): Parameters<PingParams>,
    ) -> Result<CallToolResult, ErrorData> {
        Self::require_field(&p.address, "address")?;
        let data = tools::diagnostics::ping(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Resolve a name from the router (:resolve domain-name), through its own \
            DNS resolver or the given server. Read-only"
    )]
    async fn resolve_dns(
        &self,
        Parameters(p): Parameters<ResolveDnsParams>,
    ) -> Result<CallToolResult, ErrorData> {
        Self::require_field(&p.domain_name, "domain_name")?;
        let data = tools::diagnostics::resolve(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Download a URL to a file on the router (/tool fetch url=... \
            dst-path=...), e.g. .npk packages from a LAN HTTP server for a router without \
            internet access; a reboot then installs them. Overwrites a file of the same name. \
            Returns the fetch status once the download has finished"
    )]
    async fn fetch_file(
        &self,
        Parameters(p): Parameters<FetchFileParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.url, "url")?;
        Self::require_field(&p.dst_path, "dst_path")?;
        let data = tools::diagnostics::fetch_file(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    // ── Disk ──────────────────────────────────────────────────────────────────

    #[tool(
        description = "List storage disks and partitions (/disk) — slot, type (hardware/partition), \
            filesystem, model, size, and free space. Use this to find USB storage (e.g. usb1-part1)."
    )]
    async fn list_disks(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::disk::list_disks(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    // ── SMB (file sharing) ────────────────────────────────────────────────────

    #[tool(
        description = "Get SMB service state (/ip/smb): enabled, domain, bound interfaces, status"
    )]
    async fn get_smb(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::smb::get_smb(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Configure the SMB service (/ip/smb set): enabled (yes/no/auto), domain, \
            interfaces. SECURITY: 'interfaces' takes an interface NAME (e.g. 'bridge'), not an \
            interface-list name. Bind to a LAN interface — 'all' exposes TCP 445 on the WAN/5G side."
    )]
    async fn set_smb(
        &self,
        Parameters(p): Parameters<SetSmbParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::smb::set_smb(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "List SMB shares (/ip/smb/shares). RouterOS auto-creates one share per USB \
            partition (directory == disk slot), so existing shares appear here without setup."
    )]
    async fn list_smb_shares(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::smb::list_shares(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Add an SMB share (/ip/smb/shares) — name + directory (e.g. 'usb1-part1')"
    )]
    async fn add_smb_share(
        &self,
        Parameters(p): Parameters<AddSmbShareParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.name, "name")?;
        Self::require_field(&p.directory, "directory")?;
        let data = tools::smb::add_share(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Remove an SMB share by .id (from list_smb_shares)")]
    async fn remove_smb_share(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::smb::remove_share(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }

    #[tool(description = "List SMB users (/ip/smb/users) — name, read-only, disabled state")]
    async fn list_smb_users(&self) -> Result<CallToolResult, ErrorData> {
        let data = tools::smb::list_users(&self.client)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Add an SMB user (/ip/smb/users) — name + password. Access is read-only by \
            default; set read_only=false to grant read-write."
    )]
    async fn add_smb_user(
        &self,
        Parameters(p): Parameters<AddSmbUserParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        Self::require_field(&p.name, "name")?;
        Self::require_field(&p.password, "password")?;
        let data = tools::smb::add_user(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(
        description = "Update an SMB user (/ip/smb/users/set) by .id — password, read_only, disabled"
    )]
    async fn set_smb_user(
        &self,
        Parameters(p): Parameters<SetSmbUserParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        let data = tools::smb::set_user(&self.client, &p)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok(&data))
    }

    #[tool(description = "Remove an SMB user by .id (from list_smb_users)")]
    async fn remove_smb_user(
        &self,
        Parameters(p): Parameters<RemoveByIdParams>,
    ) -> Result<CallToolResult, ErrorData> {
        self.guard_write()?;
        tools::smb::remove_user(&self.client, &p.id)
            .await
            .map_err(tool_error)?;
        Ok(Self::ok_msg("removed"))
    }
}

#[tool_handler]
impl ServerHandler for MikrotikServer {
    /// Runs each tool inside a `tool` span, so the client's write log line
    /// names the tool that made the request.
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        let span = tracing::info_span!("tool", name = %request.name);
        let tcc = ToolCallContext::new(self, request, context);
        Self::tool_router().call(tcc).instrument(span).await
    }

    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build()).with_instructions(
            "MikroTik RouterOS management via REST API (RouterOS 7.1+). \
                Configure with MIKROTIK_HOST, MIKROTIK_USER, MIKROTIK_PASSWORD env vars. \
                Optional: MIKROTIK_PORT (default 443), MIKROTIK_CA_FILE (PEM CA or router \
                certificate to verify against), MIKROTIK_TLS_INSECURE (default false), \
                MIKROTIK_ALLOW_WRITES (default false — must be 'true' to enable mutating tools).",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmcp::model::{CallToolRequestParams, JsonObject, Tool};
    use rmcp::service::{RoleClient, RunningService, ServiceError};
    use rmcp::{ServiceExt, model::ErrorCode};
    use serde_json::json;
    use wiremock::MockServer;

    /// A tool is read-only only if its name says so or it is listed in
    /// `READ_ONLY_TOOLS`. Everything else counts as mutating, so a new tool
    /// that forgets `guard_write()` fails
    /// `every_mutating_tool_is_refused_while_writes_are_off` unless it is
    /// named, and reviewed, as a read.
    const READ_ONLY_PREFIXES: &[&str] = &["get_", "list_", "monitor_"];

    /// Read-only tools whose name is a RouterOS command, not a prefix above.
    /// Each was reviewed: it changes no configuration and writes no file.
    const READ_ONLY_TOOLS: &[&str] = &["ping", "resolve_dns"];

    fn is_read_only(name: &str) -> bool {
        READ_ONLY_PREFIXES.iter().any(|p| name.starts_with(p)) || READ_ONLY_TOOLS.contains(&name)
    }

    fn server(writes_enabled: bool, router: &MockServer) -> MikrotikServer {
        MikrotikServer {
            client: RouterosClient::for_test(&router.uri()),
            password: "pw".into(),
            backup_encrypt: true,
            writes_enabled,
            backup_export: None,
        }
    }

    /// Connects an MCP client to `server` over an in-process pipe.
    async fn connect(server: MikrotikServer) -> RunningService<RoleClient, ()> {
        let (server_io, client_io) = tokio::io::duplex(1 << 16);
        tokio::spawn(async move {
            if let Ok(running) = server.serve(server_io).await {
                let _ = running.waiting().await;
            }
        });
        ().serve(client_io).await.expect("MCP handshake")
    }

    /// Arguments that satisfy `tool`'s input schema: every required property
    /// gets a value of its type. `*1` is both a valid string and a valid id.
    fn sample_args(tool: &Tool) -> JsonObject {
        let schema = tool.input_schema.as_ref();
        let required: Vec<&str> = schema
            .get("required")
            .and_then(Value::as_array)
            .map(|r| r.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let props = schema.get("properties").and_then(Value::as_object);
        required
            .into_iter()
            .map(|name| {
                let ty = props
                    .and_then(|p| p.get(name))
                    .and_then(|p| p.get("type"))
                    .and_then(Value::as_str);
                let value = match ty {
                    Some("boolean") => json!(true),
                    Some("integer" | "number") => json!(1),
                    _ => json!("*1"),
                };
                (name.to_string(), value)
            })
            .collect()
    }

    async fn call(
        client: &RunningService<RoleClient, ()>,
        name: &str,
        args: JsonObject,
    ) -> Result<CallToolResult, ErrorData> {
        let req = CallToolRequestParams::new(name.to_string()).with_arguments(args);
        match client.call_tool(req).await {
            Ok(r) => Ok(r),
            Err(ServiceError::McpError(e)) => Err(e),
            Err(e) => panic!("{name}: transport error {e}"),
        }
    }

    #[tokio::test]
    async fn every_mutating_tool_is_refused_while_writes_are_off() {
        let router = MockServer::start().await;
        let client = connect(server(false, &router)).await;
        let tools = client.list_all_tools().await.unwrap();

        let mutating: Vec<&Tool> = tools.iter().filter(|t| !is_read_only(&t.name)).collect();
        assert!(
            mutating.len() > 30,
            "only {} mutating tools found",
            mutating.len()
        );
        for tool in mutating {
            let err = call(&client, &tool.name, sample_args(tool))
                .await
                .err()
                .unwrap_or_else(|| panic!("{} ran with writes disabled", tool.name));
            assert_eq!(
                err.code,
                ErrorCode::INVALID_REQUEST,
                "{}: {err:?}",
                tool.name
            );
            assert!(
                err.message.contains("MIKROTIK_ALLOW_WRITES"),
                "{}: {}",
                tool.name,
                err.message
            );
        }
        let reached = router.received_requests().await.unwrap();
        assert!(
            reached.is_empty(),
            "requests reached the router: {reached:?}"
        );
        client.cancel().await.unwrap();
    }

    /// Collects formatted log output in memory.
    #[derive(Clone, Default)]
    struct Capture(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

    impl std::io::Write for Capture {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl Capture {
        fn text(&self) -> String {
            String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
        }
    }

    /// The test binary's log output. A global subscriber, set once: a scoped
    /// one (`set_default`) races with tests on other threads that register
    /// the same callsites and can miss events. Lines from every test land
    /// here, so assertions look for values only their own test uses.
    fn captured_logs() -> &'static Capture {
        static LOGS: std::sync::OnceLock<Capture> = std::sync::OnceLock::new();
        LOGS.get_or_init(|| {
            let logs = Capture::default();
            let sink = logs.clone();
            tracing_subscriber::fmt()
                .with_ansi(false)
                .with_max_level(tracing::Level::INFO)
                .with_writer(move || sink.clone())
                .init();
            logs
        })
    }

    #[tokio::test]
    async fn each_write_logs_tool_menu_path_and_id_but_no_secret() {
        use wiremock::matchers::method;
        use wiremock::{Mock, ResponseTemplate};

        let logs = captured_logs();
        let router = MockServer::start().await;
        Mock::given(method("DELETE"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&router)
            .await;
        Mock::given(method("PUT"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({".id": "*9"})))
            .mount(&router)
            .await;
        let client = connect(server(true, &router)).await;
        let args = |v: Value| v.as_object().unwrap().clone();
        call(&client, "remove_dns_static", args(json!({"id": "*C0FFEE"})))
            .await
            .unwrap();
        call(
            &client,
            "add_smb_user",
            args(json!({"name": "log-test-user", "password": "s3cret-pw"})),
        )
        .await
        .unwrap();
        client.cancel().await.unwrap();

        let text = logs.text();
        let line = text
            .lines()
            .find(|l| l.contains("RouterOS write") && l.contains("*C0FFEE"))
            .unwrap_or_else(|| panic!("no write line for the delete:\n{text}"));
        for want in ["INFO", "remove_dns_static", "DELETE", "ip/dns/static"] {
            assert!(line.contains(want), "{want:?} missing: {line}");
        }
        assert!(
            text.lines().any(|l| l.contains("RouterOS write")
                && l.contains("add_smb_user")
                && l.contains("ip/smb/users")),
            "no write line for add_smb_user:\n{text}"
        );
        assert!(!text.contains("s3cret-pw"), "password logged:\n{text}");
    }

    #[tokio::test]
    async fn restore_backup_needs_confirm_true() {
        let router = MockServer::start().await;
        let client = connect(server(true, &router)).await;
        for args in [
            json!({"input_path": "/tmp/r.backup"}),
            json!({"input_path": "/tmp/r.backup", "confirm": false}),
        ] {
            let err = call(&client, "restore_backup", args.as_object().unwrap().clone())
                .await
                .unwrap_err();
            assert_eq!(err.code, ErrorCode::INVALID_PARAMS, "{args}: {err:?}");
        }
        assert!(router.received_requests().await.unwrap().is_empty());
        client.cancel().await.unwrap();
    }

    #[tokio::test]
    async fn disruptive_tools_need_confirm_true() {
        let router = MockServer::start().await;
        let client = connect(server(true, &router)).await;
        for tool in ["reboot", "install_package_update", "upgrade_routerboard"] {
            for args in [json!({}), json!({"confirm": false})] {
                let err = call(&client, tool, args.as_object().unwrap().clone())
                    .await
                    .unwrap_err();
                assert_eq!(
                    err.code,
                    ErrorCode::INVALID_PARAMS,
                    "{tool} {args}: {err:?}"
                );
            }
        }
        assert!(router.received_requests().await.unwrap().is_empty());
        client.cancel().await.unwrap();
    }

    #[tokio::test]
    async fn path_traversal_id_is_refused_before_any_request() {
        let router = MockServer::start().await;
        let client = connect(server(true, &router)).await;
        let args = json!({"id": "1/../../../firewall/filter/*5"});
        let err = call(
            &client,
            "remove_dns_static",
            args.as_object().unwrap().clone(),
        )
        .await
        .unwrap_err();
        assert_eq!(err.code, ErrorCode::INVALID_PARAMS, "{err:?}");
        assert!(router.received_requests().await.unwrap().is_empty());
        client.cancel().await.unwrap();
    }
}
