//! Runs a [`nullui_core::App`] in a window: Android and desktop.
//!
//! The loop sleeps until input arrives or the app asks for another frame.

#[cfg(target_os = "android")]
mod android;
mod input;
mod surface;

pub use input::{elapsed, key, typed};

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use nullui_core::{App, Environment, Event, Insets, Point, PointerPhase, Scene, Size, TextMeasure};
use nullui_text::TextEngine;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key as Logical, ModifiersState, NamedKey};
use winit::window::{Theme, Window, WindowId};

#[cfg(target_os = "android")]
pub use winit::platform::android::activity::AndroidApp;

/// Points scrolled by one wheel notch.
const LINE: f32 = 40.0;

/// Wakes the running loop from other threads.
static WAKE: Mutex<Option<EventLoopProxy<()>>> = Mutex::new(None);

/// Asks for a new frame from any thread, after something the app shows has
/// changed without input, such as the position of playing audio.
pub fn redraw() {
    let wake = WAKE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(proxy) = wake.as_ref() {
        // Fails only once the loop has ended.
        let _ = proxy.send_event(());
    }
}

/// Why the window could not run.
pub type Error = Box<dyn std::error::Error>;

/// Opens a desktop window titled `title` and runs `app` until it closes.
///
/// # Errors
/// Returns an error if the event loop or the GPU cannot be set up.
#[cfg(not(target_os = "android"))]
pub fn run(title: &str, app: impl App) -> Result<(), Error> {
    drive(EventLoop::new()?, title, app, Host::default())
}

/// Runs `app` inside the Android activity handed to `android_main`.
///
/// # Errors
/// Returns an error if the event loop or the GPU cannot be set up.
#[cfg(target_os = "android")]
pub fn run_android(android: AndroidApp, app: impl App) -> Result<(), Error> {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    let events = EventLoop::builder()
        .with_android_app(android.clone())
        .build()?;
    drive(events, "NullUI", app, Host { android })
}

/// What only the host system can tell.
#[cfg_attr(not(target_os = "android"), derive(Default))]
struct Host {
    #[cfg(target_os = "android")]
    android: AndroidApp,
}

impl Host {
    /// Returns the covered edges and whether the system is dark.
    fn look(&self, window: &Window, scale: f32) -> (Insets, bool) {
        #[cfg(target_os = "android")]
        {
            use winit::platform::android::activity::ndk::configuration::UiModeNight;
            let size = window.inner_size();
            let content = self.android.content_rect();
            // An empty rectangle means the system has not reported one yet.
            let insets = if content.right > content.left && content.bottom > content.top {
                Insets {
                    top: content.top.max(0) as f32 / scale,
                    left: content.left.max(0) as f32 / scale,
                    right: (size.width as i32 - content.right).max(0) as f32 / scale,
                    bottom: (size.height as i32 - content.bottom).max(0) as f32 / scale,
                }
            } else {
                Insets::default()
            };
            let dark = self.android.config().ui_mode_night() == UiModeNight::Yes;
            (insets, dark)
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = scale;
            (Insets::default(), window.theme() == Some(Theme::Dark))
        }
    }
}

/// Runs the event loop.
fn drive(events: EventLoop<()>, title: &str, app: impl App, host: Host) -> Result<(), Error> {
    events.set_control_flow(ControlFlow::Wait);
    *WAKE.lock().unwrap_or_else(PoisonError::into_inner) = Some(events.create_proxy());
    let mut runner = Runner {
        app,
        host,
        title: title.to_owned(),
        gpu: surface::Gpu::new(events.owned_display_handle()),
        text: TextEngine::new(),
        window: None,
        start: Instant::now(),
        last: None,
        pointer: Point::default(),
        pressed: false,
        modifiers: ModifiersState::empty(),
        composing: false,
        keyboard: false,
        failure: None,
    };
    events.run_app(&mut runner)?;
    runner.failure.map_or(Ok(()), Err)
}

struct Runner<A> {
    app: A,
    host: Host,
    title: String,
    gpu: surface::Gpu,
    text: TextEngine,
    window: Option<Arc<Window>>,
    start: Instant,
    /// When the previous frame began, if it asked for another.
    last: Option<Instant>,
    pointer: Point,
    pressed: bool,
    modifiers: ModifiersState,
    /// An input method is delivering the text.
    composing: bool,
    /// Text input is allowed, which on Android shows the soft keyboard.
    keyboard: bool,
    failure: Option<Error>,
}

impl<A: App> Runner<A> {
    fn scale(&self) -> f32 {
        self.window
            .as_ref()
            .map_or(1.0, |window| window.scale_factor() as f32)
    }

    fn redraw(&self) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn send(&mut self, event: Event) {
        if self.app.event(&event) {
            self.redraw();
        }
        // A tap on the field again brings back a keyboard the user dismissed.
        let tapped = matches!(
            event,
            Event::Pointer {
                phase: PointerPhase::Up,
                ..
            }
        );
        self.sync_keyboard(tapped);
    }

    fn sync_keyboard(&mut self, again: bool) {
        let wanted = self.app.wants_keyboard();
        if wanted == self.keyboard && !(again && wanted) {
            return;
        }
        // NullUiActivity has its own text input, which takes every language.
        #[cfg(target_os = "android")]
        if android::keyboard(wanted) {
            self.keyboard = wanted;
            return;
        }
        if let Some(window) = &self.window {
            window.set_ime_allowed(wanted);
            self.keyboard = wanted;
            self.composing &= wanted;
        }
    }

    fn pointer(&mut self, id: u64, phase: PointerPhase, position: Point) {
        self.send(Event::Pointer {
            id,
            phase,
            position,
            time: self.start.elapsed(),
        });
    }

    fn point(&self, x: f64, y: f64) -> Point {
        let scale = self.scale();
        Point {
            x: x as f32 / scale,
            y: y as f32 / scale,
        }
    }

    fn frame(&mut self) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let scale = window.scale_factor() as f32;
        let pixels = window.inner_size();
        let (safe_area, dark) = self.host.look(&window, scale);
        let environment = Environment {
            size: Size {
                width: pixels.width as f32 / scale,
                height: pixels.height as f32 / scale,
            },
            scale,
            safe_area,
            dark,
            // winit does not report this setting.
            reduced_motion: false,
        };
        let now = Instant::now();
        let step = input::elapsed(self.last.map(|last| now.duration_since(last)));
        let mut scene = Scene::default();
        let measure: &mut dyn TextMeasure = &mut self.text;
        let again = self.app.frame(&environment, measure, step, &mut scene);
        let shown = self.gpu.draw(&window, &mut self.text, &scene, scale);
        self.last = (again && shown).then_some(now);
        // A field can leave the screen without any input.
        self.sync_keyboard(false);
        if again && shown {
            window.request_redraw();
        }
    }
}

impl<A: App> ApplicationHandler for Runner<A> {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        let window = match &self.window {
            Some(window) => window.clone(),
            None => {
                match events.create_window(Window::default_attributes().with_title(&self.title)) {
                    Ok(window) => Arc::new(window),
                    Err(error) => {
                        self.failure = Some(error.into());
                        events.exit();
                        return;
                    }
                }
            }
        };
        if let Err(error) = self.gpu.attach(window.clone()) {
            self.failure = Some(error);
            events.exit();
            return;
        }
        window.set_ime_allowed(self.app.wants_keyboard());
        self.keyboard = self.app.wants_keyboard();
        window.request_redraw();
        self.window = Some(window);
    }

    fn user_event(&mut self, _: &ActiveEventLoop, (): ()) {
        #[cfg(target_os = "android")]
        for event in android::typed_events() {
            self.send(event);
        }
        self.redraw();
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        // Android takes the native window away here.
        self.gpu.detach();
        self.last = None;
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::RedrawRequested => self.frame(),
            WindowEvent::Resized(_)
            | WindowEvent::ScaleFactorChanged { .. }
            | WindowEvent::ThemeChanged(Theme::Light | Theme::Dark) => self.redraw(),
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer = self.point(position.x, position.y);
                self.pointer(0, PointerPhase::Move, self.pointer);
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                self.pressed = state == ElementState::Pressed;
                let phase = if self.pressed {
                    PointerPhase::Down
                } else {
                    PointerPhase::Up
                };
                self.pointer(0, phase, self.pointer);
            }
            WindowEvent::Focused(false) if self.pressed => {
                self.pressed = false;
                self.pointer(0, PointerPhase::Cancel, self.pointer);
            }
            WindowEvent::Touch(touch) => {
                let phase = match touch.phase {
                    TouchPhase::Started => PointerPhase::Down,
                    TouchPhase::Moved => PointerPhase::Move,
                    TouchPhase::Ended => PointerPhase::Up,
                    TouchPhase::Cancelled => PointerPhase::Cancel,
                };
                let position = self.point(touch.location.x, touch.location.y);
                // Id 0 is the mouse.
                self.pointer(touch.id.wrapping_add(1), phase, position);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let delta = match delta {
                    MouseScrollDelta::LineDelta(x, y) => Point {
                        x: x * LINE,
                        y: y * LINE,
                    },
                    MouseScrollDelta::PixelDelta(moved) => self.point(moved.x, moved.y),
                };
                self.send(Event::Scroll {
                    position: self.pointer,
                    delta,
                });
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::Ime(Ime::Enabled) => self.composing = true,
            WindowEvent::Ime(Ime::Disabled) => self.composing = false,
            WindowEvent::Ime(Ime::Commit(text)) => self.send(Event::Text(text)),
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if event.logical_key == Logical::Named(NamedKey::BrowserBack) {
                    if self.app.can_go_back() {
                        self.send(Event::Back);
                    } else {
                        events.exit();
                    }
                    return;
                }
                if let Some(key) = input::key(&event.logical_key) {
                    self.send(Event::Key {
                        key,
                        shift: self.modifiers.shift_key(),
                    });
                }
                let shortcut = self.modifiers.control_key() || self.modifiers.super_key();
                if !self.composing
                    && !shortcut
                    && let Some(text) = event.text.as_deref().and_then(input::typed)
                {
                    self.send(Event::Text(text));
                }
            }
            _ => {}
        }
    }
}
