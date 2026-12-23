//! `ccboard debug on | off | send`: the debug log without the app's menu, for an app that
//! cannot open (owner's note 20). `send` gathers the debug logs and the run marks into one
//! folder on the Desktop (zipped on macOS) to send with a report: ids, times, counts and
//! errors, never a session's content, never the archive nor anything under `~/.claude`.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use ccboard_core::diag;
use ccboard_core::paths::{DEBUG_FLAG, app_dir, now_secs};

#[derive(clap::Subcommand)]
pub enum Debug {
    /// Turn the debug log on from the next start of ccboard (the app or `serve`).
    #[command(after_help = "Examples:\n\
        \x20 ccboard debug on")]
    On,
    /// Turn it off from the next start.
    #[command(after_help = "Examples:\n\
        \x20 ccboard debug off")]
    Off,
    /// Gather the debug logs into a folder on the Desktop (a .zip on macOS) to send.
    #[command(after_help = "Examples:\n\
        \x20 ccboard debug send")]
    Send,
}

pub fn run(what: &Debug) -> Result<u8> {
    let app = app_dir();
    let flag = app.join(DEBUG_FLAG);
    match what {
        Debug::On => {
            ccboard_core::paths::make_app_dir(&app)?;
            std::fs::write(&flag, b"on\n")?;
            println!("The debug log is on from the next start of ccboard.");
        }
        Debug::Off => {
            if flag.exists() {
                std::fs::remove_file(&flag)?;
            }
            println!("The debug log is off from the next start of ccboard.");
        }
        Debug::Send => {
            let out = gather(&app, &desktop())?;
            println!("Send this to whoever asked: {}", out.display());
        }
    }
    Ok(0)
}

/// The Desktop, else the current folder.
fn desktop() -> PathBuf {
    std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Desktop"))
        .filter(|d| d.is_dir())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Gather the debug logs into `<into>/ccboard-debug-<time>` (`diag::gather`), zipped on
/// macOS. Returns what to send.
pub fn gather(app: &Path, into: &Path) -> Result<PathBuf> {
    let out = into.join(diag::bundle_name(now_secs()));
    diag::gather(app, &out).with_context(|| format!("cannot gather into {}", out.display()))?;
    let zip = out.with_extension("zip");
    if diag::zip(&out, &zip) {
        let _ = std::fs::remove_dir_all(&out);
        return Ok(zip);
    }
    Ok(out)
}
