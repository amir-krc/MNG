//! `cargo run -p nullui-platform --example hello`

mod hello_app;

#[cfg(not(target_os = "android"))]
fn main() -> Result<(), nullui_platform::Error> {
    nullui_platform::run("NullUI", hello_app::Hello::default())
}

#[cfg(target_os = "android")]
fn main() {}
