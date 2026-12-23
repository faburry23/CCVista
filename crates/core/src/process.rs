//! The one place a program is started from: every `Command` of the core is made here, so
//! each has what a windowed app needs on Windows.

use std::ffi::OsStr;
use std::process::Command;

/// `CREATE_NO_WINDOW`: a console program started by a program without a console gets no
/// console window of its own.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// A command for `program`. On Windows it opens no console window: the desktop app has no
/// console, and each `git` it ran would flash a black window (read-through of 2026-12-23,
/// W2). Its output is read through pipes all the same.
pub fn command(program: impl AsRef<OsStr>) -> Command {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}
