# Changelog

## [0.10.0](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/compare/v0.9.0...v0.10.0) (2026-12-07)


### Features

* accept IPv6 and link-local hosts with a zone in MIKROTIK_HOST ([0ff9007](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/0ff900789a2abc0f3002616d605fbed24749304f))
* accept IPv6 and link-local hosts with a zone in MIKROTIK_HOST ([85f6203](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/85f6203c01a31bf615e06c9e045ada3bf200e265))
* Ethernet port, DNS settings and IP address set tools ([22f9143](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/22f9143aadc7bd517bcfb300fa445f626e730f6f))
* Ethernet port, DNS settings and IP address set tools ([f709101](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/f7091019cc9f331d056cb20257256321dc0fe791))

## [0.9.0](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/compare/v0.8.0...v0.9.0) (2026-11-25)


### Features

* add get_routerboard ([991eb4c](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/991eb4c98e27919072d66eac7fbd9422e61a4cb2))
* add list_bridge_ports, list_bridge_hosts and set_bridge_port ([28605f4](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/28605f4da41ff15ea6fbc9b900a6e406be74490f))
* add_bridge_port and remove_bridge_port ([8fbdc9f](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/8fbdc9f62e498b324fcfe97d5af66252385b905d))
* add_bridge_port and remove_bridge_port ([372c0be](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/372c0be1fd05f2396b75199187dde5d2705b22f4))
* bridge port/host tools and get_routerboard ([81d00d4](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/81d00d4acbc4737782bf139338c73a9c839b3134))
* clock, reboot, package update, RouterBOOT and device-mode tools ([e38338e](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/e38338e1ccff18dbbb7a50eecf78a357109362c2))
* clock, reboot, package update, RouterBOOT and device-mode tools ([fcf6fef](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/fcf6fef5faf9a39c1bb2c62ef44cfba4db9c4894))
* DHCP client tools and set_dhcp_network ([4f63a81](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/4f63a81f811dc55d41e79272adb106dbab07c5a0))
* firewall set/move, DHCP client, IP services, logging and diagnostics tools ([eef1c30](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/eef1c308256b5ab9e0d4628fde691d95bae43dbe))
* IP service, cloud, MAC server, logging and diagnostics tools ([cf5dbb2](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/cf5dbb2f40c0e7a580736d2ad903bce559ffd08d))
* legacy wireless (/interface/wireless) tools ([eee0f84](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/eee0f8461d6e778f06145661ac8e899fe52b6acd))
* legacy wireless interface, security-profile and connect-list tools ([11303a7](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/11303a743996e42a95249a83115c5325e3516c9a))
* list_arp tool for the /ip/arp table ([038e1af](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/038e1af488244022af88a39e8c1e3e8fcf3fc770))
* list_arp tool for the /ip/arp table ([a662d30](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/a662d30c998142a0fa9cc935e14d49a5f1f5b806))
* NTP client and server tools ([2564fcf](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/2564fcff22e42b98c6cc1f6b8b02568c7e05d038))
* NTP client and server tools (get_ntp, set_ntp_client, set_ntp_server) ([683c792](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/683c792bcf77c97d53afc158af7d887bb6b12611))
* set and move firewall filter, nat and mangle rules ([5ee077d](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/5ee077d6e35808039d44e1dcb8523d9803b95de3))


### Bug Fixes

* redact pre-shared keys, WEP keys and secrets in tool output ([ef61bba](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/ef61bbad592f8c0ba5b4185af9052fc38dff972b))
* run check-for-updates with a duration and report its final status ([a968b7f](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/a968b7f6f70dc79e3d7a9e8d6275d0bea1438c20))
* send available-from in set_ip_service ([71ff3aa](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/71ff3aa31036176143734d6bc4a39eb08fd19586))


### Refactors

* build add and set bodies with a shared Props builder ([0ff40af](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/0ff40afd3938606020cf828d6bc282da05fd0bc8))


### Documentation

* how release builds are triggered and rebuilt ([aceb13b](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/aceb13bf2b5d88212db7e0db3cd45fd53d6bcad9))
* shorten the available_from parameter description ([098b44f](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/098b44f448989a062e25858f56d4befda8ef5934))

## [0.8.0](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/compare/v0.7.0...v0.8.0) (2026-11-18)


### Features

* list_wifi_configurations, set_wifi_configuration, set_capsman_configuration ([002a0e3](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/002a0e3f2c3d5c1e20e54726d5bc8a035ab86f23))


### Bug Fixes

* list only indoor and outdoor for set_wifi_configuration installation ([deee0c1](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/deee0c19c47d59b484a6d0b20507043c4cf2cf26))
* match secret fields by suffix in redact_secrets ([ad4abff](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/ad4abff2315415d3b18a7936a5c7a6cd48c734fe))
* redact inline passphrase in list_capsman_configurations ([3bf190e](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/3bf190e9122cb52fb274379e7bcf12fe9db92031))
* redact inline secrets in list_capsman_interfaces and list_wifi_interfaces ([13c9ea0](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/13c9ea0406bc9889e6f64048a66cd791f911cb6f))
* treat an empty name as absent in the set_*_configuration id/name check ([4e70129](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/4e70129e1de300a6d3793c1f9db41609a5419a84))


### Refactors

* move redact_secrets and resolve_profile_id into tools/mod.rs ([6a406d0](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/6a406d0ecc0cbb011eb8a35f657e5df0314e7f0c))


### Documentation

* say set_*_configuration cannot unset or clear a property ([4355e0c](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/4355e0cef37457acf1acd675b461bc8dd56e6855))

## [0.7.0](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/compare/v0.6.0...v0.7.0) (2026-11-06)


### ⚠ BREAKING CHANGES

* `restore_backup` calls without `confirm: true` are refused.
* with neither variable set the server now verifies the router's certificate, so a router with a self-signed certificate fails the handshake. Set `MIKROTIK_CA_FILE` to the router's CA (preferred) or `MIKROTIK_TLS_INSECURE=true` for the old behaviour. `MIKROTIK_PORT=80` now also needs `MIKROTIK_SCHEME=http`.
* a boolean or port variable with an unrecognised value now stops the server at startup instead of being read as a default. Mixed-case values (`TRUE`, `False`) are now honoured, so `MIKROTIK_TLS_VERIFY=False` disables verification and `MIKROTIK_ALLOW_WRITES=TRUE` enables writes.

### Features

* log at info by default and record each write in one line ([0c26f95](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/0c26f95fe9dbf53d2e859906d5824038845d9f1e))
* require confirm: true on restore_backup ([917d89c](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/917d89c493fe652ed4147937fc8e3bceaabd9ada))
* verify the router's TLS certificate by default ([1267eca](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/1267eca34932a4b79973f613bafc91f38e41cb8a))


### Bug Fixes

* get_logs returns the most recent entries, not the oldest ([02c202f](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/02c202fcb97190ed3160ff160c4a93edd54745ac))
* parse boolean and port env variables strictly ([4b77c2d](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/4b77c2d20ba5284d5e558f1770d44ca59df2ffaa))
* parse RouterOS .id values before they reach the URL path ([a14e420](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/a14e420b1e95d21cac60f5551e9e6776270b1976))
* pass FTP credentials to curl on stdin, not argv ([c1e0dd9](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/c1e0dd90e0a1891f89631ded50073ee89fdae0a7))
* report RouterOS refusals with status, message and detail ([294bbfa](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/294bbfa1d9aa4a82941ab8505a5a6238e56d1517))


### Documentation

* drop the unread API token, require Rust 1.88, allow #[expect] ([7365fe3](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/7365fe3b72d16c4efb10f149708831ca20442d20))
* list every breaking change in the README upgrade notes ([1f0fd87](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/1f0fd879c4bc7d4eb704d2b1da067a4e3b3363f9))
* prose sweep of AGENTS.md and README.md ([b0cf7a3](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/b0cf7a3df7907e236f7cf1c46710e2add998601f))
* prose sweep of AGENTS.md and README.md ([96b85d4](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/96b85d4dc860b249f2a450f503a5b95bcb2df29e))

## [0.6.0](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/compare/v0.5.0...v0.6.0) (2026-10-19)


### Features

* **backup:** add router-initiated SFTP export for save_backup ([2223e49](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/2223e4960a10460708c66f8b381c376834d29b6a))
* **backup:** router-initiated SFTP export for save_backup ([303a38c](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/303a38c0d222a307d20a78437cd44a21bc2b2eba))
* WiFi (/interface/wifi) and WiFi CAPsMAN tools, set_capsman_channel ([721090e](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/721090e4c5f9bf1d6ee5fbeaf34ae26edc9d2e0c))
* WiFi (/interface/wifi) and WiFi CAPsMAN tools, set_capsman_channel ([0705e3b](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/0705e3b08fd4651d57692d1a0e900139cb862ac0))

## [0.5.0](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/compare/v0.4.0...v0.5.0) (2026-08-26)


### Features

* add list_ip_pools, make_dhcp_lease_static and set_dhcp_lease ([14fc355](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/14fc355a6971499e68e5cfe0f98029e1c10ce73b))
* add list_ip_pools, make_dhcp_lease_static and set_dhcp_lease ([dc441db](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/dc441dbad81d6b1ceda25ef4c3936b31727c25f5))
* add SBOM generation and vulnerability scanning ([fd80fb0](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/fd80fb03be028833fee7fce1a62eb89f0971a80c))
* add SBOM generation and vulnerability scanning ([2e90994](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/2e909947ce7894f97726de855396d792e79ba591))


### Documentation

* document trunk-based branching; drop dead develop references ([0cfed5b](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/0cfed5b8e11139f1684ac5138dab9cd544680813))
* document trunk-based branching; drop dead develop references ([1475ef6](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/1475ef687a9830cae2728c7d9223ec586e81742f))

## [0.4.0](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/compare/v0.3.0...v0.4.0) (2026-08-09)


### Features

* add read-only CAPsMAN tools ([6d098fc](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/6d098fc7bd58bb42b67f62fcfce39fcd6124305a))
* add read-only CAPsMAN tools ([56143a3](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/56143a301a723a9942066882c7632d65ef54a6fe))

## [0.3.0](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/compare/v0.2.0...v0.3.0) (2026-06-04)


### Features

* add disk listing and SMB file-server tools ([ea29f5c](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/ea29f5cc80ebbb3127eb1a399ee4f27140e1d4fe))
* disk listing + SMB file-server tools ([5be0f3a](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/5be0f3a812f31f5433fac179eeb75bb1d6961de2))

## [0.2.0](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/compare/v0.1.1...v0.2.0) (2026-05-29)


### Features

* add firewall address-list tools ([37875b5](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/37875b51b5ff3c2ebb8c2cd5c469860babbefb66))
* add list_neighbors tool (ip/neighbor — CDP/LLDP/MNDP) ([b69e692](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/b69e69204e4328396fa29f1033586258b473b39e))
* add list_neighbors tool (ip/neighbor) ([43115ec](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/43115eceef70025f5212fe31ba670c6f119d32b2))
* add route CRUD, LTE info, and set-identity tools ([25a3b90](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/25a3b90392773d5b6b85daab46f92a632cd80063))
* add route CRUD, LTE info, and set-identity tools ([d2e160d](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/d2e160d9926ae6df91d3fc914f6387ca95993d0a))
* interface enable/disable, interface-list members, and mangle tools ([a24b689](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/a24b689e36467e830f7a9dece9814c7903cf91f6))


### Bug Fixes

* add LLDP/MNDP/CDP to wordlist; fix double blank in CHANGELOG ([3d94e1d](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/3d94e1d8142c24455bafcb30f61a548c56415ae5))
* create RouterOS items via PUT and read LTE via monitor ([b86c141](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/b86c14127b82e42f554a2b439e45c4dd199ea5fe))
* remove Cisco mention from list_neighbors description ([128b7e4](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/128b7e4b12c8f5b38206459676b71f4c91fd495d))
* RouterOS writes via PUT + LTE monitor; feat: address-list tools ([9aea059](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/9aea0591d76a59fdc42e26da3421c212c94d50f0))


### Refactors

* split server into tools/ + params/ modules; add write gate ([3b4a0f6](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/3b4a0f65171fd5ca67a95a39a336257f7a8d9bfa))


### Documentation

* add AGENTS.md for AI coding agents ([2f663f8](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/2f663f886da0421a5b887637b0332422a68a57f2))
* add experimental status banner to README ([187a0e4](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/187a0e42d167a31a4e9da81f6ab51d9c69f3b482))
* add tool description guidelines with MikroTik wiki links to AGENTS.md ([2257073](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/225707345481a3f84a7baa786f767b33f92879d9))
* document develop prereleases ([47321f8](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/47321f83e738e3bf9a14e0efab817f6f96e00341))
* document MIKROTIK_ALLOW_WRITES; fix stale layout in AGENTS.md ([e331b27](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/e331b271323f350cb3eea7496cd8c2e1acfd8937))
* fix two 404 wiki links and add link-freshness note to AGENTS.md ([221be2c](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/221be2ccab0a3e2be4992470eac149753d9a2961))
* hide release-please marker behind html comment block ([20f46f5](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/20f46f58cb7b107b633eac0851aa718dbdc324af))
* no AI attribution in commits ([906025e](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/906025ef1f382c1052aa54487d4c071bf34bda85))
* pin cargo install to release tag, auto-bumped by release-please ([b889870](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/b889870e0e66a973d3bdd2562a86a8c6ff28a151))

## [0.1.1](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/compare/v0.1.0...v0.1.1) (2026-05-26)

### Documentation

* add AGENTS.md for AI coding agents ([05e46fb](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/05e46fba5f565f3ed62d74bffa0a7b4891560dc4))
* add experimental status banner to README ([9f65f19](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/9f65f1992787c729947ade905e947d6620f4c54f))
* hide release-please marker behind html comment block ([c0f84e1](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/c0f84e1c7190a920038aa896d4ac92d7b7856466))
* pin cargo install to release tag, auto-bumped by release-please ([2600012](https://github.com/eljefedelrodeodeljefe/mikrotik-mcp/commit/260001243437b08fde3190041b04020ea5c1da19))
