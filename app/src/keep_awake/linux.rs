// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Andreas Pösch

//! Linux: D-Bus locks, taken and dropped on the watcher thread.
//!
//! * Session bus: xdg-desktop-portal `org.freedesktop.portal.Inhibit` with idle + suspend (GNOME, KDE, Cinnamon,
//!   sandboxed apps), else `org.freedesktop.ScreenSaver.Inhibit` (desktops without a portal backend for it, e.g.
//!   XFCE). Dropped by call, and by the bus when the connection closes.
//! * System bus: logind `Inhibit("idle:sleep", …, "block")` returns a file descriptor; standby, hibernation and
//!   logind's idle action stay blocked until it is closed. Covers window managers without a desktop session and
//!   systemd's own auto-suspend. A manual suspend meanwhile asks for the admin password (polkit
//!   `org.freedesktop.login1.suspend-ignore-inhibit`).
//!
//! Debug: `systemd-inhibit --list`; GNOME, Cinnamon, MATE: `gnome-session-inhibit --list`.

use std::collections::HashMap;
use std::time::Duration;

use zbus::connection::Builder;
use zbus::wire::{OwnedObjectPath, Variant};
use zbus::{Connection, OwnedFd};

/// Upper bound of one D-Bus call: a hung service must not hang the watcher.
const CALL_TIMEOUT: Duration = Duration::from_secs(5);

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
const PORTAL_INHIBIT: &str = "org.freedesktop.portal.Inhibit";
const PORTAL_REQUEST: &str = "org.freedesktop.portal.Request";
/// Portal `Inhibit` flags: 4 = suspend, 8 = idle (screen saver, blanking, idle suspend).
const PORTAL_SUSPEND_IDLE: u32 = 4 | 8;

const SCREENSAVER: &str = "org.freedesktop.ScreenSaver";
const SCREENSAVER_PATH: &str = "/org/freedesktop/ScreenSaver";

const LOGIN1: &str = "org.freedesktop.login1";
const LOGIN1_PATH: &str = "/org/freedesktop/login1";
const LOGIN1_MANAGER: &str = "org.freedesktop.login1.Manager";

/// Session-bus lock. The connection stays open: closing it ends the lock.
enum SessionLock {
    Portal { conn: Connection, handle: OwnedObjectPath },
    ScreenSaver { conn: Connection, cookie: u32 },
}

impl SessionLock {
    /// Name for the log.
    fn name(&self) -> &'static str {
        match self {
            Self::Portal { .. } => "portal idle+suspend",
            Self::ScreenSaver { .. } => "org.freedesktop.ScreenSaver",
        }
    }

    /// Drop the lock. Errors are ignored: closing the connection afterwards ends it on the bus side as well.
    async fn release(self) {
        let _ = match &self {
            Self::Portal { conn, handle } => conn.call_method(Some(PORTAL), handle.as_str(), Some(PORTAL_REQUEST), "Close", &()).await,
            Self::ScreenSaver { conn, cookie } => conn.call_method(Some(SCREENSAVER), SCREENSAVER_PATH, Some(SCREENSAVER), "UnInhibit", cookie).await,
        };
    }
}

/// The locks held now.
#[derive(Default)]
pub struct Platform {
    session: Option<SessionLock>,
    /// logind lock: held while the descriptor is open.
    sleep: Option<OwnedFd>,
}

impl super::Inhibitor for Platform {
    fn acquire(&mut self) -> Result<String, String> {
        self.release();
        pollster::block_on(async {
            let (mut held, mut failed) = (Vec::new(), Vec::new());
            match session_lock().await {
                Ok(lock) => {
                    held.push(lock.name().to_owned());
                    self.session = Some(lock);
                }
                Err(e) => failed.push(e),
            }
            match sleep_lock().await {
                Ok(fd) => {
                    held.push("logind idle:sleep".to_owned());
                    self.sleep = Some(fd);
                }
                Err(e) => failed.push(format!("logind: {e}")),
            }
            super::outcome(&held, &failed)
        })
    }

    fn release(&mut self) {
        self.sleep = None;
        if let Some(lock) = self.session.take() {
            pollster::block_on(lock.release());
        }
    }
}

/// Open a bus connection whose calls time out.
///
/// `b`: session or system bus builder.
async fn connect(b: Builder<'_>) -> zbus::Result<Connection> {
    b.method_timeout(CALL_TIMEOUT).build().await
}

/// Take the session-bus lock: the portal, else `org.freedesktop.ScreenSaver`.
///
/// Returns the lock, or the errors of both.
async fn session_lock() -> Result<SessionLock, String> {
    let conn = connect(Builder::session()).await.map_err(|e| format!("session bus: {e}"))?;
    let portal_err = match portal_inhibit(&conn).await {
        Ok(handle) => return Ok(SessionLock::Portal { conn, handle }),
        Err(e) => e,
    };
    match screensaver_inhibit(&conn).await {
        Ok(cookie) => Ok(SessionLock::ScreenSaver { conn, cookie }),
        Err(e) => Err(format!("portal: {portal_err}; ScreenSaver: {e}")),
    }
}

/// Portal `Inhibit(window, flags, options)`.
///
/// `conn`: session bus. Returns the request handle; its `Close` ends the lock.
async fn portal_inhibit(conn: &Connection) -> zbus::Result<OwnedObjectPath> {
    let options = HashMap::from([("reason", Variant::from(super::REASON))]);
    let reply = conn.call_method(Some(PORTAL), PORTAL_PATH, Some(PORTAL_INHIBIT), "Inhibit", &("", PORTAL_SUSPEND_IDLE, options)).await?;
    reply.body().deserialize()
}

/// `org.freedesktop.ScreenSaver.Inhibit(application, reason)`.
///
/// `conn`: session bus. Returns the cookie for `UnInhibit`.
async fn screensaver_inhibit(conn: &Connection) -> zbus::Result<u32> {
    let reply = conn.call_method(Some(SCREENSAVER), SCREENSAVER_PATH, Some(SCREENSAVER), "Inhibit", &(lg_base::APP_NAME, super::REASON)).await?;
    reply.body().deserialize()
}

/// logind block lock on idle and sleep (standby, hibernation, hybrid sleep).
///
/// Returns the descriptor that holds it; the system bus connection is not needed afterwards.
async fn sleep_lock() -> zbus::Result<OwnedFd> {
    let conn = connect(Builder::system()).await?;
    let reply = conn.call_method(Some(LOGIN1), LOGIN1_PATH, Some(LOGIN1_MANAGER), "Inhibit", &("idle:sleep", lg_base::APP_NAME, super::REASON, "block")).await?;
    reply.body().deserialize()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keep_awake::Inhibitor;

    /// Pids of the logind locks taken under the app name.
    async fn logind_pids() -> Vec<u32> {
        let conn = connect(Builder::system()).await.unwrap();
        let reply = conn.call_method(Some(LOGIN1), LOGIN1_PATH, Some(LOGIN1_MANAGER), "ListInhibitors", &()).await.unwrap();
        let list: Vec<(String, String, String, String, u32, u32)> = reply.body().deserialize().unwrap();
        list.into_iter().filter(|(_, who, ..)| who == lg_base::APP_NAME).map(|(.., pid)| pid).collect()
    }

    /// Reasons and flags (4 suspend, 8 idle) of the GNOME-style session inhibitors (GNOME, Cinnamon, MATE);
    /// empty elsewhere.
    async fn session_reasons() -> Vec<String> {
        const SM: &str = "org.gnome.SessionManager";
        const INH: &str = "org.gnome.SessionManager.Inhibitor";
        let Ok(conn) = connect(Builder::session()).await else { return Vec::new() };
        let Ok(reply) = conn.call_method(Some(SM), "/org/gnome/SessionManager", Some(SM), "GetInhibitors", &()).await else { return Vec::new() };
        let paths: Vec<OwnedObjectPath> = reply.body().deserialize().unwrap_or_default();
        let mut out = Vec::new();
        for p in paths {
            let reason = match conn.call_method(Some(SM), p.as_str(), Some(INH), "GetReason", &()).await {
                Ok(r) => r.body().deserialize::<String>().unwrap_or_default(),
                Err(_) => continue,
            };
            let flags = match conn.call_method(Some(SM), p.as_str(), Some(INH), "GetFlags", &()).await {
                Ok(r) => r.body().deserialize::<u32>().unwrap_or_default(),
                Err(_) => 0,
            };
            out.push(format!("{reason} (flags {flags})"));
        }
        out
    }

    /// Takes and drops the real locks. Run in a desktop session:
    /// `cargo test -p laisercraft keep_awake -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs a desktop session and logind"]
    fn real_desktop_locks() {
        crate::forms::form_util::isolate_env();
        let me = std::process::id();
        let mut p = Platform::default();
        let what = p.acquire().expect("no lock at all");
        println!("held: {what}");
        pollster::block_on(async {
            assert!(logind_pids().await.contains(&me), "logind lock listed");
            println!("session inhibitors while held: {:?}", session_reasons().await);
        });
        p.release();
        pollster::block_on(async {
            assert!(!logind_pids().await.contains(&me), "logind lock gone");
            println!("session inhibitors after release: {:?}", session_reasons().await);
            // the fallback alone
            let conn = connect(Builder::session()).await.unwrap();
            match screensaver_inhibit(&conn).await {
                Ok(cookie) => {
                    println!("ScreenSaver cookie {cookie}, session inhibitors: {:?}", session_reasons().await);
                    SessionLock::ScreenSaver { conn, cookie }.release().await;
                    println!("ScreenSaver released, session inhibitors: {:?}", session_reasons().await);
                }
                Err(e) => println!("ScreenSaver not available: {e}"),
            }
        });
    }
}
