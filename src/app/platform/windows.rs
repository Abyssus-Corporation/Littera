//! What Windows needs that GPUI leaves out: the notification sound, and keeping a single
//! running copy that a second launch can bring to the front.

use std::{ptr, thread};

use windows_sys::{
    Win32::{
        Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0},
        Media::Audio::{PlaySoundW, SND_ALIAS, SND_ASYNC, SND_NODEFAULT},
        System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForSingleObject},
        UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow},
    },
    w,
};

use super::Launch;

/// The user's "new mail" sound. GPUI's toasts are always silent.
pub fn chime() {
    // SAFETY: a static alias name, played without blocking.
    unsafe {
        PlaySoundW(
            w!("MailBeep"),
            ptr::null_mut(),
            SND_ALIAS | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

/// A named event both tells whether a copy is already running and, when set, asks that
/// copy to show its window.
pub fn claim_instance(show_other: bool) -> Launch {
    // After an update the old copy is still on its way out.
    let updated = std::env::args().any(|arg| arg == crate::config::autostart::UPDATED_FLAG);
    let mut attempts = if updated { 50 } else { 0 };
    loop {
        match try_claim(show_other && attempts == 0) {
            Launch::Duplicate if attempts > 0 => {
                attempts -= 1;
                thread::sleep(std::time::Duration::from_millis(200));
            }
            launch => return launch,
        }
    }
}

fn try_claim(show_other: bool) -> Launch {
    // SAFETY: valid static name; the handle is checked before use.
    let (event, existed) = unsafe {
        let event = CreateEventW(ptr::null(), 0, 0, w!("Local\\com.abyssus.littera.show"));
        (event, GetLastError() == ERROR_ALREADY_EXISTS)
    };
    if event.is_null() {
        return Launch::First(None);
    }
    if existed {
        // SAFETY: `event` is the handle just opened, closed once.
        unsafe {
            if show_other {
                // Only the process the user started may hand over the foreground.
                AllowSetForegroundWindow(ASFW_ANY);
                SetEvent(event);
            }
            CloseHandle(event);
        }
        return Launch::Duplicate;
    }

    let (sender, receiver) = async_channel::unbounded();
    // Kept open for the life of the process. Handles are not `Send`, their value is.
    let event = event as usize;
    thread::spawn(move || {
        // SAFETY: the handle is never closed.
        while unsafe { WaitForSingleObject(event as HANDLE, INFINITE) } == WAIT_OBJECT_0 {
            if sender.send_blocking(()).is_err() {
                break;
            }
        }
    });
    Launch::First(Some(receiver))
}
