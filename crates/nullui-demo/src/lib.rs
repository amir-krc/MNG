//! A music player with liquid glass over wallpapers. On Android the sound is
//! played by `MainActivity`; on desktop the screens run silently.

pub mod app;
pub mod audio;

/// The entry point that `NativeActivity` loads.
#[cfg(target_os = "android")]
// The system finds this symbol by name, which Rust marks unsafe.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(android: nullui::AndroidApp) {
    if let Err(error) = nullui::run_android(android, app::Player::default()) {
        eprintln!("NullUI: {error}");
    }
}
