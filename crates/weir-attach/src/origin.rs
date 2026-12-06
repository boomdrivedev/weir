//! The cloud's origin, as `host.toml` records it: the scheme, the host in
//! lowercase, and the port only when it is not the scheme's default. It is
//! parsed by the WHATWG URL standard, as the Worker's own `URL` parses it,
//! so weir and the Worker write the same origin the same way.

use std::fmt;

use url::{Host, Url};

/// An origin that weir accepts for the cloud: `https`, or `http` only on
/// this machine (`localhost`, `127.0.0.1` or `[::1]`), where the cloud's
/// local stage runs. Plain `http` anywhere else would send sync tokens
/// across the network unencrypted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin(String);

/// An address or origin that weir does not accept, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginError {
    /// The address or origin, as given.
    pub given: String,
    /// Why weir does not accept it.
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
    /// The origin of the cloud address that an attach is given. For
    /// example, the origin of `https://Cloud.Example/console/` is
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

    /// Reads `cloud_origin` from `host.toml`. It must be exactly the form
    /// that weir writes: no path, query or fragment, the host in lowercase,
    /// and no port that is the scheme's default.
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

    /// The origin as text: the form stored in `host.toml` and signed in
    /// each call's context.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The address of a socket at `route`, a path starting with `/`, on
    /// this origin: `wss` for an `https` origin or `ws` for an `http` one,
    /// then the origin's host and port, then the route. An origin is always
    /// `https` or `http`, so this never fails. Every socket that a weir
    /// crate opens to the cloud gets its address here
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
