//! A background thread for the visible widget. A borderless game can take the top of the
//! z-order back, so the widget re-asserts it every KEEP_ON_TOP. While clicks pass through, the
//! widget receives no mouse events at all, so the cursor position is sent to it instead and it
//! shows the item name under the cursor itself; a press on its move button is caught here too
//! and toggles move mode (in the main window). In move mode the thread drags the widget: it
//! follows the cursor while the left button is held, which needs neither focus nor the system's
//! move loop, so it works over a running game.

use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::window::overlay::{self, Overlay, OverlayState};
use crate::window::win32;

const TICK: Duration = Duration::from_millis(50);
/// Move mode, or the cursor over the widget: fast enough for smooth dragging and to catch a
/// short click on the move button.
const FAST_TICK: Duration = Duration::from_millis(8);
const KEEP_ON_TOP: Duration = Duration::from_millis(1500);

#[derive(Clone, Serialize)]
struct Cursor {
    inside: bool,
    x: f64,
    y: f64,
}

/// Whether a point of the window (physical pixels) is on the move button.
fn on_button(state: &OverlayState, (x, y): (i32, i32), scale: f64) -> bool {
    let [bx, by, bw, bh] = state.button;
    let (x, y) = (x as f64 / scale, y as f64 / scale);
    bw > 0.0 && x >= bx && x < bx + bw && y >= by && y < by + bh
}

struct Mouse {
    pressed: bool,
    /// It went down since the turn before.
    new_press: bool,
    /// The cursor relative to the widget's top-left corner, when over it.
    inside: Option<(i32, i32)>,
}

/// What the thread remembers between turns.
struct Tracker {
    tick: Duration,
    on_top: Instant,
    was_inside: bool,
    /// The last cursor position sent, so the fast tick sends only moves.
    sent: Option<(i32, i32)>,
    was_pressed: bool,
    /// Where the widget was grabbed, relative to its top-left corner.
    grip: Option<(i32, i32)>,
}

impl Tracker {
    fn new() -> Self {
        Self { tick: TICK, on_top: Instant::now(), was_inside: false, sent: None, was_pressed: false, grip: None }
    }

    fn turn(&mut self, app: &AppHandle) {
        let state = app.state::<Overlay>().state();
        self.tick = if state.visible && (state.interactive || self.was_inside) { FAST_TICK } else { TICK };
        let Ok(window) = overlay::window(app) else { return };
        if !state.visible {
            self.forget_mouse();
            return;
        }
        self.keep_on_top(&window);
        // Physical pixels per CSS pixel of the widget's page.
        let scale = window.scale_factor().unwrap_or(1.0) * state.scale;
        let mouse = self.read_mouse(&window);
        if mouse.new_press && mouse.inside.is_some_and(|at| on_button(&state, at, scale)) {
            self.grip = None;
            let _ = app.emit_to("main", "overlay://move-button", ());
            return;
        }
        if state.interactive {
            self.drag(&window, mouse, state.drag_height * scale);
            return;
        }
        self.grip = None;
        self.send_cursor(app, mouse.inside, scale);
    }

    /// A widget shown again starts over: no hover, no press and no grab from before.
    fn forget_mouse(&mut self) {
        self.was_inside = false;
        self.was_pressed = false;
        self.sent = None;
        self.grip = None;
    }

    fn keep_on_top(&mut self, window: &WebviewWindow) {
        if self.on_top.elapsed() >= KEEP_ON_TOP {
            self.on_top = Instant::now();
            win32::keep_on_top(window);
        }
    }

    fn read_mouse(&mut self, window: &WebviewWindow) -> Mouse {
        let pressed = win32::left_button_down();
        let new_press = pressed && !self.was_pressed;
        self.was_pressed = pressed;
        Mouse { pressed, new_press, inside: win32::cursor_inside(window) }
    }

    /// Move mode: grabs the widget and moves it with the cursor while the button is held.
    fn drag(&mut self, window: &WebviewWindow, mouse: Mouse, grab_height: f64) {
        self.grip = match self.grip {
            Some(at) if mouse.pressed => {
                win32::move_to_cursor(window, at);
                Some(at)
            }
            // A new press on the widget, above its own controls.
            None if mouse.new_press => mouse.inside.filter(|&(_, y)| (y as f64) < grab_height),
            _ => None,
        };
    }

    /// Sends each move of the cursor over the widget, and once that it has left.
    fn send_cursor(&mut self, app: &AppHandle, inside: Option<(i32, i32)>, scale: f64) {
        match inside {
            Some(at) if self.sent == Some(at) => {}
            Some((x, y)) => {
                self.was_inside = true;
                self.sent = Some((x, y));
                let cursor = Cursor { inside: true, x: x as f64 / scale, y: y as f64 / scale };
                let _ = app.emit_to(overlay::LABEL, "overlay://cursor", cursor);
            }
            None if self.was_inside => {
                self.was_inside = false;
                self.sent = None;
                let _ = app.emit_to(overlay::LABEL, "overlay://cursor", Cursor { inside: false, x: 0.0, y: 0.0 });
            }
            None => {}
        }
    }
}

pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || {
        let mut tracker = Tracker::new();
        loop {
            std::thread::sleep(tracker.tick);
            tracker.turn(&app);
        }
    });
}
