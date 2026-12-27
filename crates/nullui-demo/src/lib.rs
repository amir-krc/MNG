//! The starter example as an Android native library. Empty elsewhere.

#[cfg(target_os = "android")]
#[allow(dead_code)]
#[path = "../../nullui/examples/starter.rs"]
mod starter;

/// The entry point that `NativeActivity` loads.
#[cfg(target_os = "android")]
// The system finds this symbol by name, which Rust marks unsafe.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(android: nullui::AndroidApp) {
    if let Err(error) = nullui::run_android(android, starter::start()) {
        eprintln!("NullUI: {error}");
    }
}
