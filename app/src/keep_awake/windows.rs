// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Andreas Pösch

//! Windows: `SetThreadExecutionState`, as video players use it. The state belongs to the calling thread, so the
//! watcher thread takes and drops it; it also ends with that thread or the process.

const ES_CONTINUOUS: u32 = 0x8000_0000;
const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;

#[link(name = "kernel32")]
unsafe extern "system" {
    /// Returns the previous state, 0 on failure. Plain flags, no pointers.
    safe fn SetThreadExecutionState(flags: u32) -> u32;
}

/// Nothing to remember: the state lives in the thread.
#[derive(Default)]
pub struct Platform;

impl super::Inhibitor for Platform {
    fn acquire(&mut self) -> Result<String, String> {
        match SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED) {
            0 => Err("SetThreadExecutionState failed".into()),
            _ => Ok("SetThreadExecutionState system+display".into()),
        }
    }

    fn release(&mut self) {
        SetThreadExecutionState(ES_CONTINUOUS);
    }
}
