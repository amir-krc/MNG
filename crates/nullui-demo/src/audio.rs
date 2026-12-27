//! What the screen and the Java media player tell each other.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::SeqCst};

static PLAYING: AtomicBool = AtomicBool::new(false);
/// Milliseconds to jump to, or -1.
static SEEK: AtomicI32 = AtomicI32::new(-1);
static POSITION: AtomicI32 = AtomicI32::new(0);
static DURATION: AtomicI32 = AtomicI32::new(0);

/// Whether the track should be playing.
pub fn playing() -> bool {
    PLAYING.load(SeqCst)
}

/// Starts or pauses the track.
pub fn toggle() {
    PLAYING.fetch_xor(true, SeqCst);
}

/// Position and length in seconds; zero length until the player is ready.
pub fn progress() -> (f32, f32) {
    let seconds = |millis: &AtomicI32| millis.load(SeqCst) as f32 / 1000.0;
    (seconds(&POSITION), seconds(&DURATION))
}

/// Jumps to `seconds`.
pub fn seek(seconds: f32) {
    let millis = (seconds * 1000.0) as i32;
    POSITION.store(millis, SeqCst);
    SEEK.store(millis, SeqCst);
}

#[cfg(target_os = "android")]
mod java {
    use std::ffi::c_void;

    use super::{DURATION, PLAYING, POSITION, SEEK, SeqCst};

    // Java finds these functions by name, which Rust marks unsafe. None of
    // them touches the pointers it is given.
    #[allow(unsafe_code)]
    #[unsafe(no_mangle)]
    extern "system" fn Java_dev_nullui_demo_MainActivity_nativePlaying(
        _env: *mut c_void,
        _activity: *mut c_void,
    ) -> u8 {
        u8::from(PLAYING.load(SeqCst))
    }

    #[allow(unsafe_code)]
    #[unsafe(no_mangle)]
    extern "system" fn Java_dev_nullui_demo_MainActivity_nativeTakeSeek(
        _env: *mut c_void,
        _activity: *mut c_void,
    ) -> i32 {
        SEEK.swap(-1, SeqCst)
    }

    #[allow(unsafe_code)]
    #[unsafe(no_mangle)]
    extern "system" fn Java_dev_nullui_demo_MainActivity_nativeProgress(
        _env: *mut c_void,
        _activity: *mut c_void,
        position: i32,
        duration: i32,
    ) {
        let old = POSITION.swap(position, SeqCst);
        let length = DURATION.swap(duration, SeqCst);
        // Draw again only when there is something new to see.
        if old / 250 != position / 250 || length != duration {
            nullui::redraw();
        }
    }
}
