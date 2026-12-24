//! The same app as `hello`, built as the library an Android activity loads.

mod hello_app;

/// Entry point called by the native activity.
#[cfg(target_os = "android")]
#[expect(
    unsafe_code,
    reason = "the activity finds this function by its unmangled name"
)]
#[unsafe(no_mangle)]
fn android_main(android: nullui_platform::AndroidApp) {
    if let Err(error) = nullui_platform::run_android(android, hello_app::Hello::default()) {
        eprintln!("NullUI: {error}");
    }
}
