// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Andreas Pösch

//! macOS: IOKit power assertions, as video players use them. They end with `IOPMAssertionRelease` or the
//! process. Debug: `pmset -g assertions`.

use std::ffi::{CStr, CString, c_char, c_void};

type CFStringRef = *const c_void;

const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
const K_IOPM_ASSERTION_LEVEL_ON: u32 = 255;
const K_IO_RETURN_SUCCESS: i32 = 0;

/// Display stays on; the system does not idle-sleep (also when the display is turned off by hand).
const TYPES: [&CStr; 2] = [c"PreventUserIdleDisplaySleep", c"PreventUserIdleSystemSleep"];

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFStringCreateWithCString(alloc: *const c_void, c_str: *const c_char, encoding: u32) -> CFStringRef;
    fn CFRelease(cf: *const c_void);
}

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOPMAssertionCreateWithName(assertion_type: CFStringRef, level: u32, name: CFStringRef, id: *mut u32) -> i32;
    /// Plain id, no pointers.
    safe fn IOPMAssertionRelease(id: u32) -> i32;
}

/// Owned CFString, released on drop.
struct CfString(CFStringRef);

impl CfString {
    /// `s`: text. Returns None when CoreFoundation cannot create it.
    fn new(s: &CStr) -> Option<Self> {
        // SAFETY: `s` is NUL-terminated and outlives the call; a null allocator selects the default one.
        let r = unsafe { CFStringCreateWithCString(std::ptr::null(), s.as_ptr(), K_CF_STRING_ENCODING_UTF8) };
        (!r.is_null()).then_some(Self(r))
    }
}

impl Drop for CfString {
    fn drop(&mut self) {
        // SAFETY: created by CFStringCreateWithCString (+1 retain), released once here.
        unsafe { CFRelease(self.0) }
    }
}

/// Ids of the assertions held now.
#[derive(Default)]
pub struct Platform {
    ids: Vec<u32>,
}

impl super::Inhibitor for Platform {
    fn acquire(&mut self) -> Result<String, String> {
        self.release();
        let reason = CString::new(super::REASON).expect("REASON has no NUL");
        let name = CfString::new(&reason).ok_or("CFString of the reason failed")?;
        let (mut held, mut failed) = (Vec::new(), Vec::new());
        for t in TYPES {
            let label = t.to_string_lossy().into_owned();
            let Some(kind) = CfString::new(t) else {
                failed.push(format!("{label}: CFString failed"));
                continue;
            };
            let mut id = 0u32;
            // SAFETY: both CFStrings live for the call, `id` is a valid out pointer.
            let r = unsafe { IOPMAssertionCreateWithName(kind.0, K_IOPM_ASSERTION_LEVEL_ON, name.0, &mut id) };
            if r == K_IO_RETURN_SUCCESS {
                self.ids.push(id);
                held.push(label);
            } else {
                failed.push(format!("{label}: IOReturn {r:#x}"));
            }
        }
        super::outcome(&held, &failed)
    }

    fn release(&mut self) {
        for id in self.ids.drain(..) {
            IOPMAssertionRelease(id);
        }
    }
}
