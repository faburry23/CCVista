//! The desktop app's stop signals (issue 14): a kill from outside is caught and named, so
//! the app can say so in its log and quit as Quit does. Its own test binary: the signal
//! goes to this whole process.
#![cfg(unix)]

use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn a_stop_signal_is_caught_and_named() {
    let me = std::process::id().to_string();
    for (flag, name) in [("-HUP", "HUP"), ("-TERM", "TERM"), ("-INT", "INT")] {
        // watched before the signal is sent: it does not end this process
        let signals = ccboard_serve::StopSignals::watch().expect("the signals are watched");
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || tx.send(signals.wait()));
        let sent = Command::new("kill").args([flag, &me]).status().unwrap();
        assert!(sent.success(), "kill {flag}");
        assert_eq!(rx.recv_timeout(Duration::from_secs(10)), Ok(name), "{flag}");
    }
}
