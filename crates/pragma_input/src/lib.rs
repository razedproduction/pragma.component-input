//! The pure-Rust input layer of the pragma engine: keyboard and mouse state built from events
//! as data, so input can be recorded, replayed and tested without a device (DECISIONS #2).
//!
//! The host calls [`Input::begin_frame`] once per frame, then [`Input::apply`] for each
//! [`InputEvent`], then reads the state. pragma_platform's events are converted by the
//! `pragma_input_platform` crate (DECISIONS #9), which adds `apply_platform_event`.
//!
//! ```
//! use pragma_input::prelude::*;
//!
//! let window = WindowId::from_raw(1);
//! let mut input = Input::new();
//! let toggle_grid: Shortcut = "Ctrl+G".parse()?;
//!
//! input.begin_frame();
//! input.apply(&InputEvent::ModifiersChanged { window, modifiers: Modifiers::CONTROL });
//! input.apply(&InputEvent::Key { window, input: KeyInput::pressed(KeyCode::KeyG) });
//! input.apply(&InputEvent::MouseMotion { dx: 2.0, dy: 1.0 });
//!
//! assert!(toggle_grid.triggered(input.keyboard()));
//! let look = input.mouse().motion();
//! assert_eq!((look.x, look.y), (2.0, 1.0));
//! # Ok::<(), pragma_input::ParseShortcutError>(())
//! ```

#![forbid(unsafe_code)]

pub use pragma_input_core::*;

/// The types a frame loop needs, for a glob import.
///
/// ```
/// use pragma_input::prelude::*;
///
/// let input = Input::new();
/// assert!(!input.keyboard().pressed(KeyCode::Space));
/// assert!(!input.mouse().pressed(MouseButton::Left));
/// ```
pub mod prelude {
    pub use pragma_input_core::{
        ButtonState, Input, InputEvent, KeyCode, KeyInput, Keyboard, Modifiers, Mouse, MouseButton,
        Shortcut, WindowId,
    };
}
