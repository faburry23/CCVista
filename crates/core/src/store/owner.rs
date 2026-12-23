//! One owner per data folder (architecture review 2026-12-23, change 4).
//!
//! Several processes use one data folder: the desktop app, `ccboard serve`,
//! `ccboard panes dev`, the hook, the commands. The long-running ones each have a hub,
//! and each recorded, swept the retention and deleted as if alone. The one that holds
//! `<app dir>/owner.lock` is the **owner** and does those; any other is a **guest**.
//!
//! The lock is the advisory lock the recorder takes on `archive/<id>.lock`
//! (`File::try_lock`): the system lets it go when the process ends, however it ends, so
//! there is no stale owner. The file itself stays and is never removed: one unlinked
//! while another process has it open would let two hold "the" lock.

use std::fs::File;
use std::path::{Path, PathBuf};

/// The lock file in an app folder.
pub fn lock_path(app_dir: &Path) -> PathBuf {
    app_dir.join("owner.lock")
}

/// The data folder's lock, held: let go when dropped (or when the process ends).
#[derive(Debug)]
pub struct OwnerLock(File);

impl Drop for OwnerLock {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

/// What trying for the data folder's lock gave.
#[derive(Debug)]
pub enum Take {
    /// This process holds it now.
    Held(OwnerLock),
    /// Another holder has it: another process, or another hub of this one (the lock is
    /// per open file).
    Taken,
    /// The lock file cannot be opened (a folder that cannot be written): nothing says
    /// whether there is an owner.
    Unknown(std::io::Error),
}

/// Try for the data folder's lock, without waiting. The app folder and the lock file are
/// made when they are not there.
pub fn take(app_dir: &Path) -> Take {
    if let Err(e) = crate::paths::make_app_dir(app_dir) {
        return Take::Unknown(e);
    }
    let opened = super::archive::private()
        .truncate(false)
        .write(true)
        .open(lock_path(app_dir));
    match opened {
        Err(e) => Take::Unknown(e),
        Ok(file) => match file.try_lock() {
            Ok(()) => Take::Held(OwnerLock(file)),
            Err(std::fs::TryLockError::WouldBlock) => Take::Taken,
            Err(std::fs::TryLockError::Error(e)) => Take::Unknown(e),
        },
    }
}

/// An owner holds the data folder's lock now. Asked by what does not own (a command, a
/// hub that never records): the lock is tried and let go at once. False when there is no
/// lock file, and when it cannot be opened.
pub fn alive(app_dir: &Path) -> bool {
    let Ok(file) = File::options().write(true).open(lock_path(app_dir)) else {
        return false;
    };
    match file.try_lock() {
        Ok(()) => {
            let _ = file.unlock();
            false
        }
        Err(std::fs::TryLockError::WouldBlock) => true,
        Err(std::fs::TryLockError::Error(_)) => false,
    }
}
