//! `ccvista serve`: the board in a browser tab, on this machine or, with `--tailscale`,
//! on your own devices through `tailscale serve`.

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Context;
use ccvista_core::paths::Dirs;
use ccvista_core::shell::NoopShell;
use ccvista_serve::tailscale::{Proxy, START_WAIT, cli, dns_name};
use ccvista_serve::{ServeConfig, start};

#[derive(clap::Args)]
pub struct Args {
    /// The port (default: a free one).
    #[arg(long, default_value_t = 0)]
    port: u16,
    /// Also serve on your tailnet with `tailscale serve` (HTTPS, your Tailscale login).
    #[arg(long)]
    tailscale: bool,
    /// Only this Tailscale login may connect (repeatable).
    #[arg(long, value_name = "LOGIN")]
    allow: Vec<String>,
    /// Also answer requests that name this host: a proxy or a tunnel of your own, a
    /// container (`NAME` at any port, or `NAME:PORT`; repeatable). This machine's own
    /// names need none, at any port.
    #[arg(long, value_name = "NAME", value_parser = host_name)]
    allow_host: Vec<String>,
    /// The project folder a board follows by default (default: the current folder).
    #[arg(long, value_name = "DIR")]
    project: Option<PathBuf>,
    /// Do not archive or index the sessions followed.
    #[arg(long)]
    no_record: bool,
}

/// A host's name as a request's `Host` writes it: no blank, no `/`, no `@`, not empty.
fn host_name(name: &str) -> Result<String, String> {
    let odd = |c: char| c.is_whitespace() || c.is_control() || matches!(c, '/' | '@' | ',');
    if name.is_empty() || name.contains(odd) {
        return Err(
            "a host name, with or without a port: board.example or board.example:8443".into(),
        );
    }
    Ok(name.to_string())
}

pub fn run(a: &Args) -> anyhow::Result<u8> {
    let project = match &a.project {
        Some(p) => p.clone(),
        None => std::env::current_dir()?,
    };
    let dirs = Dirs::from_env();
    // a newer CCVista's data folder: a server on it would have no settings, layouts,
    // notes or index to give, so it says what to do and does not start
    if let Err(e) = ccvista_core::store::db::open(&ccvista_core::store::db_path(&dirs.app))
        && ccvista_core::store::db::too_new(&e)
    {
        return Err(e.into());
    }
    warn_rules(&dirs);
    // the saved setting, unless --no-record (3.6)
    let record = !a.no_record && ccvista_core::store::settings::recording(&dirs.app);
    // asked before the server starts: the server takes requests for this machine's
    // tailnet name only when it is put behind `tailscale serve`
    let tailnet = if a.tailscale {
        let cli = cli().context("tailscale is not installed (https://tailscale.com/download)")?;
        let name = dns_name(&cli).context("tailscale has no tailnet name: is it logged in?")?;
        Some((cli, name))
    } else {
        None
    };
    let cfg = ServeConfig {
        dirs,
        project,
        record,
        forced_off: a.no_record,
        port: a.port,
        allow: a.allow.clone(),
        shell: Arc::new(NoopShell),
        hello_timeout: ccvista_serve::HELLO_TIMEOUT,
        frames_own_only: false,
        tailnet_name: tailnet.as_ref().map(|(_, name)| name.clone()),
        allow_hosts: a.allow_host.clone(),
    };
    // watched before the server starts: a signal that comes while it starts is kept for
    // the wait below, not left to end the process with server.json behind
    let stop = ccvista_serve::Stop::watch().context("could not watch for a stop signal")?;
    let running = start(cfg).context("could not start the server")?;
    println!("{}", running.url());
    if !a.no_record {
        say_guest(&running.hub);
    }
    let proxy = if let Some((cli, name)) = tailnet {
        let mut proxy = Proxy::start(&cli, running.addr.port())?;
        // before the address with the token is printed: a `tailscale serve` that ended
        // at once serves nothing there, or something else does (sweep 4, finding 5)
        if let Some(status) = proxy.ended_within(START_WAIT)? {
            anyhow::bail!(
                "tailscale serve ended at once ({status}): the board is not on your tailnet"
            );
        }
        println!("https://{name}/?token={}", running.token);
        Some(proxy)
    } else {
        None
    };
    // on Ctrl+C or SIGTERM: the proxy first (its route goes), then the server (its
    // server.json goes); before, a signal ended the process with neither (review SYS-21)
    stop.wait().context("could not wait for a stop signal")?;
    drop(proxy);
    drop(running);
    Ok(0)
}

/// Another CCVista owns the data folder (the app, or another `ccvista serve`): say on
/// stderr what this one does not do meanwhile.
pub fn say_guest(hub: &ccvista_core::protocol::hub::Hub) {
    if !hub.owner() {
        eprintln!(
            "note: another CCVista owns this data folder (the app, or another `ccvista serve`). This one shows the sessions; it records nothing, applies no retention and deletes no session until that one quits, and then takes over by itself."
        );
    }
}

/// A rules file that cannot be used: say so on stderr (the errors pane says it too); the
/// built-in rules still run (step 6.1).
pub fn warn_rules(dirs: &Dirs) {
    let path = dirs.app.join(ccvista_core::watch::rules::FILE);
    if let Some(error) = ccvista_core::watch::rules::load(&path).error {
        eprintln!(
            "warning: {error} ({}); your own rules are off",
            path.display()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::host_name;

    #[test]
    fn allow_host_takes_a_host_s_name_and_nothing_else() {
        for name in ["host.docker.internal", "board.example:8443", "[::1]:9000"] {
            assert_eq!(host_name(name).as_deref(), Ok(name));
        }
        for name in ["", "http://board.example", "a b", "me@board.example", "a,b"] {
            assert!(host_name(name).is_err(), "{name:?}");
        }
    }
}
