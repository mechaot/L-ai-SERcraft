// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Andreas Pösch

//! Keep the computer awake while a job runs: no screen saver, screen blanking, standby or hibernation, like a
//! video player during playback. Not part of the C# app.
//!
//! [`KeepAwake`] owns a watcher thread. It reads `GrblCore::in_program` (also true while the job is paused)
//! every [`POLL`], takes the OS lock when a job starts and drops it when the job ends or the app closes. The
//! thread makes the OS calls, so a slow D-Bus service never stalls a frame, and a minimized window (no frames)
//! still drops the lock. Every lock dies with the process: a crash leaves none behind.
//!
//! * Linux (`linux.rs`): xdg-desktop-portal `Inhibit` (idle + suspend), else `org.freedesktop.ScreenSaver`, plus
//!   a logind `idle:sleep` block lock.
//! * Windows (`windows.rs`): `SetThreadExecutionState(ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED)`.
//! * macOS (`macos.rs`): IOKit assertions `PreventUserIdleDisplaySleep` and `PreventUserIdleSystemSleep`.

use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender};
use lasergrbl_core::GrblCore;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as platform;

/// Other systems: nothing to take.
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod platform {
    #[derive(Default)]
    pub struct Platform;

    impl super::Inhibitor for Platform {
        fn acquire(&mut self) -> Result<String, String> {
            Err("not supported on this system".into())
        }
        fn release(&mut self) {}
    }
}

/// How often the watcher reads the job state.
const POLL: Duration = Duration::from_secs(1);
/// How long closing the app waits for the watcher to drop the lock; the process exit drops it anyway.
const EXIT_WAIT: Duration = Duration::from_secs(2);
/// Why the computer stays awake; desktops show it in their list of inhibitors.
const REASON: &str = "Laser job running";
/// Log context.
const LOG: &str = "KeepAwake";

/// The OS lock that keeps the computer awake.
trait Inhibitor {
    /// Take the lock.
    ///
    /// Returns what is held now (for the log, may name parts that failed), or why nothing could be taken.
    fn acquire(&mut self) -> Result<String, String>;
    /// Drop whatever [`Inhibitor::acquire`] took; nothing happens when nothing is held.
    fn release(&mut self);
}

/// Join the outcome of several OS locks.
///
/// `held`: names of the locks taken. `failed`: errors of the others. Returns the held names (plus the failures)
/// when at least one was taken, else the failures.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn outcome(held: &[String], failed: &[String]) -> Result<String, String> {
    match (held.is_empty(), failed.is_empty()) {
        (true, _) => Err(failed.join("; ")),
        (false, true) => Ok(held.join(", ")),
        (false, false) => Ok(format!("{} (failed: {})", held.join(", "), failed.join("; "))),
    }
}

/// Keeps the computer awake while a job runs; dropping it drops the lock.
pub struct KeepAwake {
    /// Dropped to stop the watcher.
    stop: Option<Sender<()>>,
    /// Disconnects when the watcher has ended.
    done: Receiver<()>,
    thread: Option<JoinHandle<()>>,
}

impl KeepAwake {
    /// Start watching `core` for a running job.
    pub fn start(core: Arc<GrblCore>) -> Self {
        Self::spawn(move || core.in_program(), platform::Platform::default, POLL)
    }

    /// Start the watcher thread.
    ///
    /// `busy`: true while the computer must stay awake. `make`: builds the OS lock on the watcher thread (Windows
    /// ties it to the thread that takes it). `poll`: interval between reads of `busy`. Returns the handle; when
    /// the thread cannot start, the failure is logged and nothing is kept awake.
    fn spawn<B, F, M>(busy: F, make: M, poll: Duration) -> Self
    where
        B: Inhibitor,
        F: Fn() -> bool + Send + 'static,
        M: FnOnce() -> B + Send + 'static,
    {
        let (stop_tx, stop_rx) = crossbeam_channel::bounded::<()>(0);
        let (done_tx, done_rx) = crossbeam_channel::bounded::<()>(0);
        let thread = std::thread::Builder::new()
            .name("keep-awake".into())
            .spawn(move || {
                let _done = done_tx;
                watch(busy, make(), &stop_rx, poll);
            })
            .inspect_err(|e| lg_base::logger::log_message(LOG, &format!("watcher thread failed to start: {e}")))
            .ok();
        KeepAwake { stop: Some(stop_tx), done: done_rx, thread }
    }
}

impl Drop for KeepAwake {
    fn drop(&mut self) {
        // disconnect: the watcher wakes at once, drops the lock and ends
        self.stop = None;
        // a hanging OS call must not block closing the app
        if let Err(RecvTimeoutError::Disconnected) = self.done.recv_timeout(EXIT_WAIT)
            && let Some(t) = self.thread.take()
        {
            let _ = t.join();
        }
    }
}

/// Watcher loop: follow `busy` with the lock until `stop` disconnects, then drop the lock.
///
/// A failed acquire counts as held: no retry every poll, the next job tries again, and the release drops what a
/// partial acquire took.
fn watch<B: Inhibitor>(busy: impl Fn() -> bool, mut lock: B, stop: &Receiver<()>, poll: Duration) {
    let mut held = false;
    loop {
        let want = busy();
        if want != held {
            held = want;
            if want {
                match lock.acquire() {
                    Ok(what) => lg_base::logger::log_message(LOG, &format!("job running, staying awake: {what}")),
                    Err(e) => lg_base::logger::log_message(LOG, &format!("job running, cannot keep the computer awake: {e}")),
                }
            } else {
                lock.release();
            }
        }
        if !matches!(stop.recv_timeout(poll), Err(RecvTimeoutError::Timeout)) {
            break;
        }
    }
    if held {
        lock.release();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// What the fake lock was asked to do.
    #[derive(Debug, PartialEq)]
    enum Call {
        Acquire,
        Release,
    }

    /// Fake OS lock: reports every call, acquire succeeds unless `fail`.
    struct Fake {
        calls: Sender<Call>,
        fail: bool,
    }

    impl Inhibitor for Fake {
        fn acquire(&mut self) -> Result<String, String> {
            let _ = self.calls.send(Call::Acquire);
            if self.fail { Err("no bus".into()) } else { Ok("fake".into()) }
        }
        fn release(&mut self) {
            let _ = self.calls.send(Call::Release);
        }
    }

    const WAIT: Duration = Duration::from_secs(5);
    const FAST: Duration = Duration::from_millis(5);

    /// Watcher on a fake lock; returns it, the busy flag and the call log.
    fn setup(busy: bool, fail: bool) -> (KeepAwake, Arc<AtomicBool>, Receiver<Call>) {
        crate::forms::form_util::isolate_env();
        let flag = Arc::new(AtomicBool::new(busy));
        let (tx, rx) = crossbeam_channel::unbounded();
        let f = flag.clone();
        let ka = KeepAwake::spawn(move || f.load(Ordering::SeqCst), move || Fake { calls: tx, fail }, FAST);
        (ka, flag, rx)
    }

    #[test]
    fn lock_follows_the_job_and_drops_on_close() {
        let (ka, busy, calls) = setup(false, false);
        busy.store(true, Ordering::SeqCst);
        assert_eq!(calls.recv_timeout(WAIT), Ok(Call::Acquire));
        busy.store(false, Ordering::SeqCst);
        assert_eq!(calls.recv_timeout(WAIT), Ok(Call::Release));
        busy.store(true, Ordering::SeqCst);
        assert_eq!(calls.recv_timeout(WAIT), Ok(Call::Acquire), "next job takes it again");
        drop(ka);
        assert_eq!(calls.try_recv(), Ok(Call::Release), "closing waits for the release");
        assert!(calls.try_recv().is_err());
    }

    #[test]
    fn idle_app_never_touches_the_os() {
        let (ka, _busy, calls) = setup(false, false);
        std::thread::sleep(FAST * 10);
        drop(ka);
        assert!(calls.try_recv().is_err(), "no job: no acquire and no release");
    }

    #[test]
    fn failed_acquire_is_not_retried_while_the_job_runs() {
        let (ka, busy, calls) = setup(true, true);
        assert_eq!(calls.recv_timeout(WAIT), Ok(Call::Acquire));
        assert!(calls.recv_timeout(FAST * 10).is_err(), "one try per job");
        busy.store(false, Ordering::SeqCst);
        assert_eq!(calls.recv_timeout(WAIT), Ok(Call::Release), "drops what a partial acquire took");
        drop(ka);
        assert!(calls.try_recv().is_err());
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn outcome_names_held_and_failed_locks() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(outcome(&s(&["a", "b"]), &[]), Ok("a, b".into()));
        assert_eq!(outcome(&s(&["a"]), &s(&["x: no"])), Ok("a (failed: x: no)".into()));
        assert_eq!(outcome(&[], &s(&["x: no", "y: no"])), Err("x: no; y: no".into()));
    }
}
