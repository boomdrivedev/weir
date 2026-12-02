//! The cloud's origin, as `host.toml` names it: the scheme, the host in
//! lowercase and a port that is not the scheme's own, by the WHATWG parse
//! that the Worker's own `URL` makes, so both sides write one origin alike
//! (host-attachment).

use std::fmt;

use url::{Host, Url};

/// An origin weir takes for the cloud: `https`, or `http` for this machine
/// alone, `localhost`, `127.0.0.1` or `[::1]`, the cloud's local stage.
/// Anywhere else a sync token would cross the network in the clear.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin(String);

/// An address or an origin weir does not take, named with why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginError {
    /// The address or the origin, as given.
    pub given: String,
    /// Why weir does not take it.
    pub reason: String,
}

impl fmt::Display for OriginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is no origin of the cloud: {}",
            self.given, self.reason
        )
    }
}

impl std::error::Error for OriginError {}

impl Origin {
    /// The origin of the cloud's address that an attach is given, such as
    /// `https://Cloud.Example/console/`, whose origin is
    /// `https://cloud.example`.
    pub fn of_address(address: &str) -> Result<Origin, OriginError> {
        let refuse = |reason: &str| OriginError {
            given: address.to_string(),
            reason: reason.to_string(),
        };
        let url = Url::parse(address)
            .map_err(|error| refuse(&format!("it does not read as an address: {error}")))?;
        let local = matches!(
            url.host(),
            Some(Host::Domain("localhost")) | Some(Host::Ipv4(std::net::Ipv4Addr::LOCALHOST))
        ) || matches!(url.host(), Some(Host::Ipv6(address)) if address.is_loopback());
        match url.scheme() {
            "https" => {}
            "http" if local => {}
            "http" => {
                return Err(refuse(
                    "plain HTTP is taken for localhost, 127.0.0.1 and [::1] alone; anywhere else a sync token would cross the network in the clear",
                ))
            }
            _ => return Err(refuse("its scheme is neither https nor http")),
        }
        if url.host().is_none() {
            return Err(refuse("it names no host"));
        }
        Ok(Origin(url.origin().ascii_serialization()))
    }

    /// Reads `cloud_origin` as `host.toml` holds it, which must be an origin
    /// as weir writes one: no path, query or fragment, the host in lowercase
    /// and no port that is the scheme's own.
    pub fn read(text: &str) -> Result<Origin, OriginError> {
        let origin = Origin::of_address(text)?;
        if origin.0 != text {
            return Err(OriginError {
                given: text.to_string(),
                reason: format!(
                    "it is not an origin as weir writes one, which would be `{}`",
                    origin.0
                ),
            });
        }
        Ok(origin)
    }

    /// The origin, as `host.toml` holds it and each call's context names it.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The address of a socket at `route`, a path from `/`, of the origin:
    /// `wss` for an `https` origin and `ws` for an `http` one, then the
    /// origin's host and port, then the route. An origin holds only `https`
    /// or `http`, so the address always forms. Each socket that weir's
    /// crates open at the cloud takes its address from here
    /// (weir-attach-forms-the-address-of-each-socket-at-the-clouds-origin).
    pub fn socket_address(&self, route: &str) -> String {
        let (socket, rest) = match self.0.strip_prefix("https") {
            Some(rest) => ("wss", rest),
            None => ("ws", self.0.strip_prefix("http").unwrap_or(&self.0)),
        };
        format!("{socket}{rest}{route}")
    }
}

impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
