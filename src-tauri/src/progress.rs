//! Reporting how far long work is, from a thread of its own, while the work runs.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

/// How often the progress of a build or a sync is sent to the UI.
pub const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

/// Runs `work`, calling `report` every [`PROGRESS_INTERVAL`] meanwhile - from another thread - until
/// it ends.
pub fn while_reporting<T>(report: impl Fn() + Send, work: impl FnOnce() -> T) -> T {
    let (done, ticks) = mpsc::channel::<()>();
    thread::scope(|scope| {
        // The receiver moves into the reporting thread: it cannot be shared
        scope.spawn(move || {
            // Disconnected - the work has ended, `done` is dropped
            while let Err(RecvTimeoutError::Timeout) = ticks.recv_timeout(PROGRESS_INTERVAL) {
                report();
            }
        });
        let result = work();
        drop(done);
        result
    })
}
