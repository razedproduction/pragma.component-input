//! [`InputEvent`]: the input component's own events, plain data (DECISIONS #2, #3).

use crate::{ButtonState, KeyCode, LogicalKey, Modifiers, PhysicalKey};

/// The window an event belongs to, by the platform's raw id. Input keeps its own id type so its
/// core does not depend on the windowing stack (DECISIONS #3); the platform conversion copies
/// the raw value.
///
/// ```
/// use pragma_input_core::WindowId;
///
/// let window = WindowId::from_raw(7);
/// assert_eq!(window.to_raw(), 7);
/// assert_eq!(window.to_string(), "window#7");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct WindowId(u64);

impl WindowId {
    /// The id with the raw value `raw`.
    #[must_use]
    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// The raw value.
    #[must_use]
    pub const fn to_raw(self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for WindowId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "window#{}", self.0)
    }
}

/// A mouse button.
///
/// The state tracks the five named buttons and `Other(n)` for `n` below
/// [`MouseButton::MAX_OTHER`]; higher numbers are ignored (DECISIONS #11).
///
/// ```
/// use pragma_input_core::MouseButton;
///
/// assert_ne!(MouseButton::Left, MouseButton::Other(0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum MouseButton {
    /// The primary button.
    Left,
    /// The secondary button.
    Right,
    /// The wheel button.
    Middle,
    /// The "back" side button.
    Back,
    /// The "forward" side button.
    Forward,
    /// Another button, by the OS's number.
    Other(u16),
}

impl MouseButton {
    /// `Other(n)` is tracked for `n < MAX_OTHER`.
    pub const MAX_OTHER: u16 = 123;

    /// The named buttons, in bit order.
    const NAMED: [Self; 5] = [
        Self::Left,
        Self::Right,
        Self::Middle,
        Self::Back,
        Self::Forward,
    ];

    /// The button's bit in a button set, `None` for an untracked `Other`.
    pub(crate) fn index(self) -> Option<u32> {
        match self {
            Self::Left => Some(0),
            Self::Right => Some(1),
            Self::Middle => Some(2),
            Self::Back => Some(3),
            Self::Forward => Some(4),
            Self::Other(n) if n < Self::MAX_OTHER => Some(u32::from(n).saturating_add(5)),
            Self::Other(_) => None,
        }
    }

    /// The button of a bit (the inverse of [`index`](Self::index)).
    pub(crate) fn from_index(index: u32) -> Option<Self> {
        let named = usize::try_from(index).ok().and_then(|i| Self::NAMED.get(i));
        match named {
            Some(button) => Some(*button),
            None => u16::try_from(index.checked_sub(5)?)
                .ok()
                .filter(|n| *n < Self::MAX_OTHER)
                .map(Self::Other),
        }
    }
}

/// How far a wheel or a touchpad scrolled, with pragma_platform's signs: positive `y` means the
/// wheel turned away from the user (the content should move down, revealing what is above);
/// positive `x` means the content should move right.
///
/// ```
/// use pragma_input_core::ScrollDelta;
///
/// let notch = ScrollDelta::Lines { x: 0.0, y: 1.0 };
/// assert!(matches!(notch, ScrollDelta::Lines { .. }));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum ScrollDelta {
    /// In lines (wheels with notches).
    Lines {
        /// Horizontal lines.
        x: f64,
        /// Vertical lines.
        y: f64,
    },
    /// In physical pixels (touchpads, smooth wheels).
    Pixels {
        /// Horizontal pixels.
        x: f64,
        /// Vertical pixels.
        y: f64,
    },
}

/// A key going down or up.
///
/// ```
/// use pragma_input_core::{ButtonState, KeyCode, KeyInput, PhysicalKey};
///
/// let down = KeyInput::pressed(KeyCode::KeyW);
/// assert_eq!(down.key, PhysicalKey::Code(KeyCode::KeyW));
/// assert_eq!(down.state, ButtonState::Pressed);
/// assert!(!down.repeat && down.with_repeat(true).repeat);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct KeyInput {
    /// The key by position: what state and shortcuts use.
    pub key: PhysicalKey,
    /// The key by meaning on the current layout: for display only (DECISIONS #4).
    pub logical: LogicalKey,
    /// Down or up.
    pub state: ButtonState,
    /// Whether this is an auto-repeat of a held key (only on [`ButtonState::Pressed`]).
    pub repeat: bool,
}

impl KeyInput {
    /// A non-repeat key event.
    #[must_use]
    pub const fn new(key: PhysicalKey, logical: LogicalKey, state: ButtonState) -> Self {
        Self {
            key,
            logical,
            state,
            repeat: false,
        }
    }

    /// `code` went down (the logical key unknown): the form tests and scripts use.
    #[must_use]
    pub const fn pressed(code: KeyCode) -> Self {
        Self::new(
            PhysicalKey::Code(code),
            LogicalKey::Unidentified,
            ButtonState::Pressed,
        )
    }

    /// `code` went up (the logical key unknown).
    #[must_use]
    pub const fn released(code: KeyCode) -> Self {
        Self::new(
            PhysicalKey::Code(code),
            LogicalKey::Unidentified,
            ButtonState::Released,
        )
    }

    /// The same event, marked as an auto-repeat (or not).
    #[must_use]
    pub fn with_repeat(mut self, repeat: bool) -> Self {
        self.repeat = repeat;
        self
    }
}

/// An input event: what [`Input::apply`](crate::Input::apply) consumes. Plain data, so a
/// stream can be built by hand, recorded and replayed (DECISIONS #2, #3); the
/// `pragma_input_platform` crate converts pragma_platform's events into these.
///
/// ```
/// use pragma_input_core::{InputEvent, KeyCode, KeyInput, WindowId};
///
/// let window = WindowId::from_raw(1);
/// let event = InputEvent::Key { window, input: KeyInput::pressed(KeyCode::Space) };
/// assert_eq!(event.window(), Some(window));
/// assert_eq!(InputEvent::MouseMotion { dx: 1.0, dy: 0.0 }.window(), None);
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum InputEvent {
    /// A key went down or up (or repeated).
    Key {
        /// The window with the keyboard focus.
        window: WindowId,
        /// The key.
        input: KeyInput,
    },
    /// The held modifiers changed (as the OS reports them).
    ModifiersChanged {
        /// The window with the keyboard focus.
        window: WindowId,
        /// The modifiers held now.
        modifiers: Modifiers,
    },
    /// Text typed into the window, for UI text fields (DECISIONS #12).
    Text {
        /// The window with the keyboard focus.
        window: WindowId,
        /// The text.
        text: String,
    },
    /// A mouse button went down or up.
    MouseButton {
        /// The window under the cursor.
        window: WindowId,
        /// The button.
        button: MouseButton,
        /// Down or up.
        state: ButtonState,
    },
    /// The cursor moved over the window, in the client area's physical pixels.
    CursorMoved {
        /// The window.
        window: WindowId,
        /// Pixels to the right of the client area's left edge.
        x: f64,
        /// Pixels below the client area's top edge.
        y: f64,
    },
    /// The cursor left the window's client area.
    CursorLeft {
        /// The window.
        window: WindowId,
    },
    /// Raw relative mouse motion (device units, unaccelerated where the OS allows): what a fly
    /// camera reads while the cursor is grabbed.
    MouseMotion {
        /// Horizontal motion.
        dx: f64,
        /// Vertical motion.
        dy: f64,
    },
    /// The wheel or touchpad scrolled.
    Wheel {
        /// The window under the cursor.
        window: WindowId,
        /// How far.
        delta: ScrollDelta,
    },
    /// The window lost the keyboard focus: every held key and button is released
    /// (DECISIONS #11).
    FocusLost {
        /// The window.
        window: WindowId,
    },
}

impl InputEvent {
    /// The window the event belongs to; `None` for raw mouse motion.
    #[must_use]
    pub const fn window(&self) -> Option<WindowId> {
        match self {
            Self::Key { window, .. }
            | Self::ModifiersChanged { window, .. }
            | Self::Text { window, .. }
            | Self::MouseButton { window, .. }
            | Self::CursorMoved { window, .. }
            | Self::CursorLeft { window }
            | Self::Wheel { window, .. }
            | Self::FocusLost { window } => Some(*window),
            Self::MouseMotion { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_bits_round_trip() {
        let mut seen = 0_u32;
        for index in 0..140 {
            match MouseButton::from_index(index) {
                Some(button) => {
                    assert_eq!(button.index(), Some(index));
                    seen += 1;
                }
                None => assert!(index >= 128),
            }
        }
        assert_eq!(seen, 128);
        assert_eq!(MouseButton::Other(MouseButton::MAX_OTHER).index(), None);
        assert_eq!(MouseButton::Other(u16::MAX).index(), None);
    }

    #[test]
    fn every_window_event_names_its_window() {
        let window = WindowId::from_raw(3);
        let events = [
            InputEvent::Key {
                window,
                input: KeyInput::released(KeyCode::KeyA),
            },
            InputEvent::ModifiersChanged {
                window,
                modifiers: Modifiers::ALT,
            },
            InputEvent::Text {
                window,
                text: "a".into(),
            },
            InputEvent::MouseButton {
                window,
                button: MouseButton::Left,
                state: ButtonState::Pressed,
            },
            InputEvent::CursorMoved {
                window,
                x: 1.0,
                y: 2.0,
            },
            InputEvent::CursorLeft { window },
            InputEvent::Wheel {
                window,
                delta: ScrollDelta::Pixels { x: 0.0, y: 1.0 },
            },
            InputEvent::FocusLost { window },
        ];
        for event in &events {
            assert_eq!(event.window(), Some(window), "{event:?}");
        }
    }
}
