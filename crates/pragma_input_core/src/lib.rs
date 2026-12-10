//! The core of pragma's input layer: [`InputEvent`]s in, per-frame device state out
//! (DECISIONS #2). No windowing, no clock, no OS: the host feeds events once per frame, so the
//! same events always give the same state, and a recorded stream replays exactly.
//!
//! ```
//! use pragma_input_core::{Input, InputEvent, KeyCode, KeyInput, Modifiers, Shortcut, WindowId};
//!
//! let window = WindowId::from_raw(1);
//! let mut input = Input::new();
//!
//! input.begin_frame();
//! input.apply(&InputEvent::Key { window, input: KeyInput::pressed(KeyCode::KeyW) });
//! input.apply(&InputEvent::MouseMotion { dx: 4.0, dy: -2.0 });
//!
//! // Fly camera: held keys and raw motion.
//! assert!(input.keyboard().pressed(KeyCode::KeyW));
//! assert_eq!(input.mouse().motion().x, 4.0);
//!
//! // Editor command: a shortcut fires once, on the press.
//! let focus = Shortcut::key(KeyCode::KeyW);
//! assert!(focus.triggered(input.keyboard()));
//! input.begin_frame();
//! assert!(!focus.triggered(input.keyboard()));
//! assert!(Shortcut::new(Modifiers::NONE, KeyCode::KeyW) == focus);
//! ```

#![forbid(unsafe_code)]

mod event;
mod keys;
mod shortcut;
mod state;

pub use event::{InputEvent, KeyInput, MouseButton, ScrollDelta, WindowId};
pub use keys::{ButtonState, KeyCode, LogicalKey, Modifiers, NamedKey, PhysicalKey};
pub use shortcut::{ParseShortcutError, Shortcut};
pub use state::{CursorPosition, Delta, Input, Keyboard, Mouse, Wheel};
