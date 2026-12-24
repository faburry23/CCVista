//! Who may talk to the server: the token, the browser's Origin, and the Tailscale login
//! when a request came through `tailscale serve`.

use axum::http::HeaderMap;

/// The header `tailscale serve` adds with the visitor's login.
pub const LOGIN_HEADER: &str = "tailscale-user-login";

/// The two strings are equal, compared in constant time.
pub fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// A browser's Origin must name the host the page was served from: the request's
/// `Host`, or the host a proxy says the visitor asked for (`X-Forwarded-Host`) when that
/// is one of `names`, the names this server was started to answer under (the tailnet
/// name behind `tailscale serve`, a host of `--allow-host`). Any client can send that
/// header: taken from anyone, it made a foreign Origin the board's own (the second
/// security review of 2026-12-23). No Origin (not a browser) passes.
pub fn origin_ok(headers: &HeaderMap, names: &Names) -> bool {
    let Some(origin) = headers.get("origin").and_then(|v| v.to_str().ok()) else {
        return true;
    };
    let header = |name: &str| headers.get(name).and_then(|v| v.to_str().ok());
    let netloc = origin
        .split_once("://")
        .map_or(origin, |(_, rest)| rest)
        .trim_end_matches('/');
    let forwarded = header("x-forwarded-host").filter(|host| names.has(host));
    [header("host"), forwarded]
        .into_iter()
        .flatten()
        .any(|host| netloc.eq_ignore_ascii_case(host))
}

/// The names a request may give the server beyond this machine's own.
#[derive(Debug, Clone, Default)]
pub struct Names {
    /// This machine's tailnet name, behind `tailscale serve` (`ccvista serve --tailscale`).
    pub tailnet: Option<String>,
    /// The hosts of `ccvista serve --allow-host`: a name (at any port) or a name with
    /// its port (that address only).
    pub allowed: Vec<String>,
}

/// `host` is `name`, in any letter case, alone or followed by a port (`:` and one to
/// five digits that make a port's number).
fn at_any_port(host: &str, name: &str) -> bool {
    let Some(start) = host.get(..name.len()) else {
        return false;
    };
    let port = |rest: &str| {
        rest.strip_prefix(':').is_some_and(|digits| {
            digits.bytes().all(|b| b.is_ascii_digit()) && digits.parse::<u16>().is_ok()
        })
    };
    let rest = &host[name.len()..];
    start.eq_ignore_ascii_case(name) && (rest.is_empty() || port(rest))
}

impl Names {
    /// `host` is one of these names: the tailnet name alone or with the HTTPS port, or
    /// an allowed host as it was given.
    fn has(&self, host: &str) -> bool {
        let tailnet = self.tailnet.as_deref().is_some_and(|name| {
            host.eq_ignore_ascii_case(name) || host.eq_ignore_ascii_case(&format!("{name}:443"))
        });
        // a name given with its port holds a `:` after the last `]` (`[::1]` has none)
        let with_port = |name: &str| name.rsplit(']').next().is_some_and(|n| n.contains(':'));
        tailnet
            || self.allowed.iter().any(|name| {
                if with_port(name) {
                    host.eq_ignore_ascii_case(name)
                } else {
                    at_any_port(host, name)
                }
            })
    }
}

/// The request names this server: its one `Host` is `127.0.0.1`, `localhost` or `[::1]`
/// at any port (the port in `Host` is the one the client asked for, which is not the
/// server's behind a forwarded port: `ssh -L 9000:127.0.0.1:<port>`; the second review
/// of 2026-12-23), or one of `names`. A page on any other name that resolves to this
/// machine (DNS rebinding) is of that name's origin and is not served (security review,
/// 2026-12-23). The headers a proxy adds prove nothing here: such a page can send them.
pub fn host_ok(headers: &HeaderMap, names: &Names) -> bool {
    let mut hosts = headers.get_all("host").iter();
    let (Some(host), None) = (hosts.next(), hosts.next()) else {
        return false;
    };
    let Ok(host) = host.to_str() else {
        return false;
    };
    let local = ["127.0.0.1", "localhost", "[::1]"]
        .iter()
        .any(|name| at_any_port(host, name));
    local || names.has(host)
}

/// Why a request is refused, or `None` to let it through. Requests from this machine
/// (no proxy headers) pass. A proxied request without a login is refused (fail closed);
/// with `allow` set, only those logins pass.
pub fn refuse(headers: &HeaderMap, allow: &[String]) -> Option<String> {
    let login = headers.get(LOGIN_HEADER).and_then(|v| v.to_str().ok());
    match login {
        None if headers.contains_key("x-forwarded-for") => {
            Some("ccvista: proxied request without a Tailscale identity\n".into())
        }
        Some(login) if !allow.is_empty() && !allow.iter().any(|a| a == login) => {
            Some(format!("ccvista: {login} is not allowed here\n"))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(pairs: &[(&'static str, &str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (k, v) in pairs {
            h.insert(*k, v.parse().unwrap());
        }
        h
    }

    #[test]
    fn origin_rules() {
        let none = Names::default();
        assert!(
            origin_ok(&headers(&[("host", "127.0.0.1:5000")]), &none),
            "no Origin: not a browser"
        );
        let own = [
            ("host", "127.0.0.1:5000"),
            ("origin", "http://127.0.0.1:5000"),
        ];
        assert!(origin_ok(&headers(&own), &none));
        let foreign = [
            ("host", "127.0.0.1:5000"),
            ("origin", "https://evil.example"),
        ];
        assert!(!origin_ok(&headers(&foreign), &none));
        // the forwarded host counts only when it is a name the server was started under
        let proxied = [
            ("host", "127.0.0.1:5000"),
            ("x-forwarded-host", "mac.tail.ts.net"),
            ("origin", "https://mac.tail.ts.net"),
        ];
        let behind = Names {
            tailnet: Some("mac.tail.ts.net".into()),
            allowed: Vec::new(),
        };
        let allowed = Names {
            tailnet: None,
            allowed: vec!["mac.tail.ts.net".into()],
        };
        assert!(origin_ok(&headers(&proxied), &behind));
        assert!(origin_ok(&headers(&proxied), &allowed));
        assert!(!origin_ok(&headers(&proxied), &none));
        let other = Names {
            tailnet: Some("other.tail.ts.net".into()),
            allowed: Vec::new(),
        };
        assert!(!origin_ok(&headers(&proxied), &other));
        // the page's own address still passes behind the proxy
        assert!(origin_ok(&headers(&own), &behind));
    }

    #[test]
    fn host_rules() {
        let names = |name: Option<&str>| Names {
            tailnet: name.map(str::to_string),
            allowed: Vec::new(),
        };
        let ok =
            |host: &str, name: Option<&str>| host_ok(&headers(&[("host", host)]), &names(name));
        // this machine's own names, at any port and at none (the client's port, which a
        // forwarded port makes another than the server's)
        for host in [
            "127.0.0.1:5000",
            "localhost:5000",
            "LocalHost:5000",
            "[::1]:5000",
            "127.0.0.1",
            "127.0.0.1:5001",
            "127.0.0.1:50000",
            "localhost",
            "[::1]",
            "localhost:0",
        ] {
            assert!(ok(host, None), "{host}");
        }
        for host in [
            "127.0.0.1:",
            "127.0.0.1:99999",
            "127.0.0.1:+5000",
            "127.0.0.1:5000x",
            "127.0.0.1:123456",
            "127.0.0.1.",
            "127.0.0.10",
            "localhost.:5000",
            "localhost.evil.example",
            "localhost.evil.example:5000",
            "evil.example:5000",
            "::1:5000",
            "mac.made-up.ts.net",
            "é:5000",
            "",
        ] {
            assert!(!ok(host, None), "{host}");
        }
        assert!(!host_ok(&headers(&[]), &names(None)), "no Host");
        let mut two = headers(&[("host", "127.0.0.1:5000")]);
        two.append("host", "evil.example".parse().unwrap());
        assert!(!host_ok(&two, &names(None)), "two Hosts");
        // behind `tailscale serve`
        let name = Some("mac.made-up.ts.net");
        assert!(ok("Mac.made-up.ts.net", name) && ok("mac.made-up.ts.net:443", name));
        assert!(ok("127.0.0.1:5000", name));
        assert!(!ok("mac.made-up.ts.net:5000", name) && !ok("x.mac.made-up.ts.net", name));
        assert!(!ok("mac.made-up.ts.net.evil.example", name));
        // `--allow-host`: a name at any port, a name with its port at that one only
        let allowed = Names {
            tailnet: None,
            allowed: vec!["Host.docker.internal".into(), "board.example:8443".into()],
        };
        let ok = |host: &str| host_ok(&headers(&[("host", host)]), &allowed);
        for host in [
            "host.docker.internal",
            "host.docker.internal:5000",
            "HOST.DOCKER.INTERNAL:1",
            "board.example:8443",
            "127.0.0.1:5000",
        ] {
            assert!(ok(host), "{host}");
        }
        for host in [
            "board.example",
            "board.example:8444",
            "board.example:8443:1",
            "x.host.docker.internal",
            "host.docker.internal.evil.example",
            "host.docker.internal:",
            "host.docker.internalx",
            "mac.made-up.ts.net",
        ] {
            assert!(!ok(host), "{host}");
        }
    }

    #[test]
    fn login_rules() {
        assert_eq!(refuse(&headers(&[]), &[]), None, "this machine");
        assert!(
            refuse(&headers(&[("x-forwarded-for", "100.1.2.3")]), &[]).is_some(),
            "proxied without a login"
        );
        let me = [
            ("x-forwarded-for", "100.1.2.3"),
            ("tailscale-user-login", "me@example.com"),
        ];
        assert_eq!(refuse(&headers(&me), &[]), None);
        assert_eq!(refuse(&headers(&me), &["me@example.com".into()]), None);
        assert!(refuse(&headers(&me), &["you@example.com".into()]).is_some());
    }

    #[test]
    fn tokens_compare() {
        assert!(same("abc", "abc") && !same("abc", "abd") && !same("abc", "ab"));
    }
}
