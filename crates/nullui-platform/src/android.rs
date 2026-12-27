//! The bridge to `dev.nullui.NullUiActivity`. A `NativeActivity` receives no
//! text from input methods, so that class does, and passes it on to here.

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Mutex, PoisonError};

use nullui_core::{Event, Key};

/// Input typed on the Java thread, waiting for the loop.
static INBOX: Mutex<Vec<Event>> = Mutex::new(Vec::new());
/// Twice the number of requests, plus one while the keyboard is wanted.
static KEYBOARD: AtomicI32 = AtomicI32::new(0);
/// The activity is one of ours.
static ATTACHED: AtomicBool = AtomicBool::new(false);

/// Asks the activity to show or hide the keyboard. Returns whether it can.
pub(crate) fn keyboard(wanted: bool) -> bool {
    let count = KEYBOARD.load(Ordering::SeqCst) >> 1;
    let next = (count.wrapping_add(1) << 1) | i32::from(wanted);
    KEYBOARD.store(next, Ordering::SeqCst);
    ATTACHED.load(Ordering::SeqCst)
}

pub(crate) fn typed_events() -> Vec<Event> {
    std::mem::take(&mut INBOX.lock().unwrap_or_else(PoisonError::into_inner))
}

fn push(event: Event) {
    INBOX
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(event);
    crate::redraw();
}

/// Polled by the activity.
// Java finds these functions by name, which Rust marks unsafe. None of them
// touches the pointers it is given.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "system" fn Java_dev_nullui_NullUiActivity_nativeKeyboard(
    _env: *mut c_void,
    _activity: *mut c_void,
) -> i32 {
    ATTACHED.store(true, Ordering::SeqCst);
    KEYBOARD.load(Ordering::SeqCst)
}

/// One typed code point.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "system" fn Java_dev_nullui_NullUiActivity_nativeText(
    _env: *mut c_void,
    _activity: *mut c_void,
    code: i32,
) {
    if let Some(typed) = u32::try_from(code).ok().and_then(char::from_u32)
        && !typed.is_control()
    {
        push(Event::Text(typed.to_string()));
    }
}

/// A deletion.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
extern "system" fn Java_dev_nullui_NullUiActivity_nativeDelete(
    _env: *mut c_void,
    _activity: *mut c_void,
) {
    push(Event::Key {
        key: Key::Backspace,
        shift: false,
    });
}
