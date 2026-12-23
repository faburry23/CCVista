//! One owner per data folder (architecture review 2026-12-23, change 4): of the
//! long-running ccboards on one folder, the one that holds `owner.lock` records, sweeps
//! the retention, deletes and posts; the others are guests. Two hubs in one test process
//! stand for two processes: the lock is per open file, so they contend.

mod common;

use std::path::PathBuf;
use std::sync::Arc;

use ccboard_core::paths::Dirs;
use ccboard_core::protocol::hub::{Hub, HubConfig};
use ccboard_core::shell::NoopShell;
use ccboard_core::store::owner::{self, Take};
use common::TempDir;

struct Setup {
    _tmp: TempDir,
    dirs: Dirs,
    project: PathBuf,
}

fn setup() -> Setup {
    let tmp = TempDir::new();
    let dirs = Dirs {
        claude: tmp.join("claude"),
        app: tmp.join("app"),
    };
    let project = tmp.join("proj");
    for d in [dirs.claude.join("sessions"), project.clone()] {
        std::fs::create_dir_all(d).unwrap();
    }
    Setup {
        _tmp: tmp,
        dirs,
        project,
    }
}

impl Setup {
    fn config(&self, record: bool, forced_off: bool) -> HubConfig {
        HubConfig {
            dirs: self.dirs.clone(),
            project: self.project.clone(),
            record,
            forced_off,
            shell: Arc::new(NoopShell),
        }
    }

    fn hub(&self, record: bool) -> Arc<Hub> {
        Hub::new(self.config(record, false))
    }
}

#[test]
fn the_lock_is_held_by_one_holder_and_free_again_when_it_is_dropped() {
    let s = setup();
    assert!(!owner::alive(&s.dirs.app), "no lock file yet: no owner");
    let Take::Held(first) = owner::take(&s.dirs.app) else {
        panic!("a free lock was not taken");
    };
    assert!(owner::lock_path(&s.dirs.app).is_file());
    assert!(matches!(owner::take(&s.dirs.app), Take::Taken));
    assert!(owner::alive(&s.dirs.app));
    drop(first);
    assert!(!owner::alive(&s.dirs.app), "asking does not hold it");
    assert!(matches!(owner::take(&s.dirs.app), Take::Held(_)));
    // the file stays: it is never unlinked
    assert!(owner::lock_path(&s.dirs.app).is_file());
}

#[cfg(unix)]
#[test]
fn the_lock_file_is_for_its_user_only() {
    use std::os::unix::fs::PermissionsExt;
    let s = setup();
    let _held = owner::take(&s.dirs.app);
    let mode = std::fs::metadata(owner::lock_path(&s.dirs.app))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn the_first_hub_on_a_data_folder_owns_it_and_the_second_is_a_guest() {
    let s = setup();
    let first = s.hub(true);
    let second = s.hub(true);
    assert!(first.owner(), "the first hub on a fresh folder");
    assert!(!second.owner(), "a second hub beside it");
    // Recording off is still an owner: it is the one that may delete
    drop((first, second));
    let off = s.hub(false);
    assert!(off.owner());
}

#[test]
fn a_hub_that_never_records_does_not_own_and_the_next_one_does() {
    // `ccboard serve --no-record` started before the app: were it the owner, the app
    // would be a guest and nobody would record
    let s = setup();
    let never = Hub::new(s.config(false, true));
    assert!(!never.owner());
    let app = s.hub(true);
    assert!(app.owner());
}
