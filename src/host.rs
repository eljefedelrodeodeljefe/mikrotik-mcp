//! `MIKROTIK_HOST` parsing.
//!
//! A host is a DNS name, an IPv4 address, or an IPv6 address. An IPv6
//! link-local address also needs a zone (`fe80::1%eth0`) to say which link it
//! is on. A factory-default RouterOS device is reachable only that way: it
//! boots with `192.168.88.1`, the same address as the router already on the
//! LAN, and answers on IPv6 link-local.
//!
//! The `url` crate that reqwest uses cannot hold a zone id, so a zoned host
//! never goes into the URL. The URL names [`LINK_LOCAL_PLACEHOLDER`] instead,
//! and the HTTP client resolves that name to the socket address with the
//! zone's scope id (see [`RouterHost::resolve_override`]).

use std::net::{Ipv6Addr, SocketAddr, SocketAddrV6};

use anyhow::{Context, Result, bail};

/// The name a zoned host goes by in request URLs. `.invalid` is reserved
/// (RFC 6761), so it never resolves through DNS by accident. RouterOS ignores
/// the `Host` header it ends up in.
pub const LINK_LOCAL_PLACEHOLDER: &str = "routeros-link-local.invalid";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouterHost {
    /// A DNS name or an IPv4 address, used as given.
    Name(String),
    /// An IPv6 address, with the zone as written after `%` (an interface
    /// name such as `eth0`, or its index).
    V6 {
        addr: Ipv6Addr,
        zone: Option<String>,
    },
}

impl RouterHost {
    /// Parses `MIKROTIK_HOST`. Accepts `fe80::1`, `[fe80::1]`, `fe80::1%eth0`
    /// and `[fe80::1%eth0]`; anything that is not IPv6 is a name.
    pub fn parse(raw: &str) -> Result<Self> {
        let s = raw.trim();
        if s.is_empty() {
            bail!("MIKROTIK_HOST is empty");
        }
        let inner = match (s.strip_prefix('['), s.strip_suffix(']')) {
            (Some(_), Some(_)) => &s[1..s.len() - 1],
            (None, None) => s,
            _ => bail!("MIKROTIK_HOST={raw:?}: unbalanced brackets"),
        };
        let (addr_part, zone) = match inner.split_once('%') {
            Some((a, z)) => (a, Some(z)),
            None => (inner, None),
        };
        match addr_part.parse::<Ipv6Addr>() {
            Ok(addr) => {
                let zone = match zone {
                    Some("") => bail!("MIKROTIK_HOST={raw:?}: empty zone after %"),
                    Some(z) => Some(z.to_string()),
                    None => None,
                };
                Ok(Self::V6 { addr, zone })
            }
            Err(_) if inner.contains(':') || zone.is_some() || inner.len() != s.len() => {
                bail!(
                    "MIKROTIK_HOST={raw:?} is not an IPv6 address; \
                    give a name or an IP without a port"
                )
            }
            Err(_) => Ok(Self::Name(s.to_string())),
        }
    }

    /// True when the host carries a zone, so the URL holds the placeholder
    /// name and a certificate cannot be checked against it.
    pub fn has_zone(&self) -> bool {
        matches!(self, Self::V6 { zone: Some(_), .. })
    }

    /// The host part of a request URL.
    pub fn url_host(&self) -> String {
        match self {
            Self::Name(n) => n.clone(),
            Self::V6 { zone: Some(_), .. } => LINK_LOCAL_PLACEHOLDER.to_string(),
            Self::V6 { addr, zone: None } => format!("[{addr}]"),
        }
    }

    /// The host part of a URL handed to curl, which takes a zone as `%25`.
    pub fn curl_host(&self) -> String {
        match self {
            Self::Name(n) => n.clone(),
            Self::V6 {
                addr,
                zone: Some(z),
            } => format!("[{addr}%25{z}]"),
            Self::V6 { addr, zone: None } => format!("[{addr}]"),
        }
    }

    /// For a zoned host: the placeholder name and the socket address it
    /// resolves to, with the zone turned into a scope id. reqwest takes the
    /// port from the URL and ignores the one here.
    pub fn resolve_override(&self, port: u16) -> Result<Option<(&'static str, SocketAddr)>> {
        let Self::V6 {
            addr,
            zone: Some(zone),
        } = self
        else {
            return Ok(None);
        };
        let scope_id = scope_id(zone)?;
        let sa = SocketAddr::V6(SocketAddrV6::new(*addr, port, 0, scope_id));
        Ok(Some((LINK_LOCAL_PLACEHOLDER, sa)))
    }
}

/// Turns a zone into a scope id: a number is taken as the interface index,
/// anything else as an interface name.
fn scope_id(zone: &str) -> Result<u32> {
    if let Ok(index) = zone.parse::<u32>() {
        return Ok(index);
    }
    interface_index(zone)
        .with_context(|| format!("MIKROTIK_HOST: no network interface named {zone:?}"))
}

#[cfg(unix)]
fn interface_index(name: &str) -> Result<u32> {
    let c = std::ffi::CString::new(name).context("interface name contains a NUL byte")?;
    // SAFETY: `c` is a valid NUL-terminated string that outlives the call;
    // if_nametoindex only reads it and returns 0 when there is no such
    // interface.
    let index = unsafe { libc::if_nametoindex(c.as_ptr()) };
    if index == 0 {
        bail!("if_nametoindex({name:?}) found no interface");
    }
    Ok(index)
}

#[cfg(not(unix))]
fn interface_index(name: &str) -> Result<u32> {
    bail!("cannot look up interface {name:?} by name here; give its numeric index as the zone")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v6(addr: &str, zone: Option<&str>) -> RouterHost {
        RouterHost::V6 {
            addr: addr.parse().unwrap(),
            zone: zone.map(str::to_string),
        }
    }

    #[test]
    fn names_and_ipv4_are_kept_as_given() {
        for h in ["192.168.88.1", "router.lan", "r"] {
            assert_eq!(RouterHost::parse(h).unwrap(), RouterHost::Name(h.into()));
        }
    }

    #[test]
    fn ipv6_with_and_without_brackets() {
        assert_eq!(RouterHost::parse("fd00::1").unwrap(), v6("fd00::1", None));
        assert_eq!(RouterHost::parse("[fd00::1]").unwrap(), v6("fd00::1", None));
    }

    #[test]
    fn link_local_with_zone() {
        let want = v6("fe80::200:5eff:fe00:5301", Some("eth0"));
        assert_eq!(
            RouterHost::parse("fe80::200:5eff:fe00:5301%eth0").unwrap(),
            want
        );
        assert_eq!(
            RouterHost::parse("[fe80::200:5eff:fe00:5301%eth0]").unwrap(),
            want
        );
    }

    #[test]
    fn malformed_hosts_are_refused() {
        for h in [
            "",
            "[fe80::1",
            "fe80::1]",
            "fe80::1%",
            "192.168.88.1:80",
            "[router.lan]",
            "a%b",
        ] {
            assert!(RouterHost::parse(h).is_err(), "{h:?} should be refused");
        }
    }

    #[test]
    fn url_host_brackets_ipv6_and_hides_the_zone() {
        assert_eq!(v6("fd00::1", None).url_host(), "[fd00::1]");
        assert_eq!(
            v6("fe80::1", Some("eth0")).url_host(),
            LINK_LOCAL_PLACEHOLDER
        );
        assert_eq!(RouterHost::Name("r.lan".into()).url_host(), "r.lan");
    }

    #[test]
    fn curl_host_percent_encodes_the_zone() {
        assert_eq!(v6("fe80::1", Some("eth0")).curl_host(), "[fe80::1%25eth0]");
        assert_eq!(v6("fd00::1", None).curl_host(), "[fd00::1]");
    }

    #[test]
    fn numeric_zone_becomes_the_scope_id() {
        let (name, sa) = v6("fe80::1", Some("7"))
            .resolve_override(80)
            .unwrap()
            .unwrap();
        assert_eq!(name, LINK_LOCAL_PLACEHOLDER);
        let SocketAddr::V6(sa) = sa else {
            panic!("not v6")
        };
        assert_eq!(sa.scope_id(), 7);
        assert_eq!(sa.port(), 80);
    }

    #[test]
    fn no_override_without_a_zone() {
        assert!(v6("fd00::1", None).resolve_override(80).unwrap().is_none());
        assert!(
            RouterHost::Name("r".into())
                .resolve_override(80)
                .unwrap()
                .is_none()
        );
    }

    #[cfg(unix)]
    #[test]
    fn unknown_interface_name_is_an_error() {
        let err = v6("fe80::1", Some("no-such-nic0"))
            .resolve_override(80)
            .unwrap_err();
        assert!(format!("{err:#}").contains("no-such-nic0"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn loopback_name_resolves() {
        let (_, sa) = v6("fe80::1", Some("lo"))
            .resolve_override(80)
            .unwrap()
            .unwrap();
        let SocketAddr::V6(sa) = sa else {
            panic!("not v6")
        };
        assert!(sa.scope_id() > 0);
    }
}
