//! pragma_platform's events as pragma_input's: [`convert`] maps one [`PlatformEvent`] to an
//! [`InputEvent`], and [`PlatformInput::apply_platform_event`] applies it to an [`Input`]
//! without allocating (DECISIONS #3, #9, #10).
//!
//! Keys map by their W3C names, which both crates share, so no key table can drift; a code
//! the input side lacks becomes [`PhysicalKey::Unidentified`]. Window events that are not input
//! (resize, close, minimize, ...) convert to nothing.
//!
//! ```
//! use pragma_input_core::{Input, KeyCode as InputKey};
//! use pragma_input_platform::PlatformInput;
//! use pragma_platform_core::{
//!     ButtonState, KeyCode, KeyEvent, LogicalKey, PhysicalKey, PlatformEvent, WindowId,
//! };
//!
//! let window = WindowId::from_raw(1);
//! let key = KeyEvent::new(
//!     PhysicalKey::Code(KeyCode::KeyF),
//!     LogicalKey::Character("f".into()),
//!     ButtonState::Pressed,
//! );
//! let events = [
//!     PlatformEvent::Key { window, event: key },
//!     PlatformEvent::RawMouseMotion { dx: 3.0, dy: 0.5 },
//! ];
//!
//! let mut input = Input::new();
//! input.begin_frame();
//! for event in &events {
//!     input.apply_platform_event(event);
//! }
//! assert!(input.keyboard().just_pressed(InputKey::KeyF));
//! assert_eq!(input.mouse().motion().x, 3.0);
//! ```

#![forbid(unsafe_code)]

use platform::{PlatformEvent, PlatformEvents};
use pragma_input_core::{
    ButtonState, Input, InputEvent, KeyCode, KeyInput, LogicalKey, Modifiers, MouseButton,
    NamedKey, PhysicalKey, ScrollDelta, WindowId,
};
use pragma_platform_core as platform;

/// The input side's window id for a platform window id (the same raw value).
///
/// ```
/// use pragma_input_platform::window_id;
///
/// let id = pragma_platform_core::WindowId::from_raw(4);
/// assert_eq!(window_id(id).to_raw(), 4);
/// ```
#[must_use]
pub const fn window_id(window: platform::WindowId) -> WindowId {
    WindowId::from_raw(window.to_raw())
}

/// The input key code with the same W3C name; `None` for a code the input side lacks.
///
/// ```
/// use pragma_input_platform::key_code;
///
/// let code = key_code(pragma_platform_core::KeyCode::ArrowUp);
/// assert_eq!(code, Some(pragma_input_core::KeyCode::ArrowUp));
/// ```
#[must_use]
pub fn key_code(code: platform::KeyCode) -> Option<KeyCode> {
    KeyCode::from_name(code.name())
}

/// The physical key: a code with the same name, else [`PhysicalKey::Unidentified`] (the native
/// code is dropped: no binding can name it).
///
/// ```
/// use pragma_input_platform::physical_key;
/// use pragma_platform_core::{NativeKeyCode, PhysicalKey};
///
/// let unknown = PhysicalKey::Unidentified(NativeKeyCode::Xkb(0x1008ff00));
/// assert_eq!(physical_key(unknown), pragma_input_core::PhysicalKey::Unidentified);
/// ```
#[must_use]
pub fn physical_key(key: platform::PhysicalKey) -> PhysicalKey {
    key.code()
        .and_then(key_code)
        .map_or(PhysicalKey::Unidentified, PhysicalKey::Code)
}

/// The logical key (for display; DECISIONS #4). Allocates for a character.
///
/// ```
/// use pragma_input_platform::logical_key;
/// use pragma_platform_core::{LogicalKey, NamedKey};
///
/// let enter = logical_key(&LogicalKey::Named(NamedKey::Enter));
/// assert_eq!(enter, pragma_input_core::LogicalKey::Named(pragma_input_core::NamedKey::Enter));
/// ```
#[must_use]
pub fn logical_key(key: &platform::LogicalKey) -> LogicalKey {
    match key {
        platform::LogicalKey::Named(named) => {
            NamedKey::from_name(named.name()).map_or(LogicalKey::Unidentified, LogicalKey::Named)
        }
        platform::LogicalKey::Character(text) => LogicalKey::Character(text.clone()),
        platform::LogicalKey::Dead(c) => LogicalKey::Dead(*c),
        _ => LogicalKey::Unidentified,
    }
}

/// The modifiers.
///
/// ```
/// use pragma_input_platform::modifiers;
///
/// let held = pragma_platform_core::Modifiers::CONTROL | pragma_platform_core::Modifiers::ALT;
/// assert_eq!(
///     modifiers(held),
///     pragma_input_core::Modifiers::CONTROL | pragma_input_core::Modifiers::ALT,
/// );
/// ```
#[must_use]
pub const fn modifiers(modifiers: platform::Modifiers) -> Modifiers {
    Modifiers::from_flags(
        modifiers.shift(),
        modifiers.control(),
        modifiers.alt(),
        modifiers.super_key(),
    )
}

/// The button state.
#[must_use]
pub const fn button_state(state: platform::ButtonState) -> ButtonState {
    match state {
        platform::ButtonState::Pressed => ButtonState::Pressed,
        platform::ButtonState::Released => ButtonState::Released,
    }
}

/// The mouse button.
///
/// ```
/// use pragma_input_platform::mouse_button;
///
/// let side = mouse_button(pragma_platform_core::MouseButton::Other(8));
/// assert_eq!(side, Some(pragma_input_core::MouseButton::Other(8)));
/// ```
#[must_use]
pub const fn mouse_button(button: platform::MouseButton) -> Option<MouseButton> {
    match button {
        platform::MouseButton::Left => Some(MouseButton::Left),
        platform::MouseButton::Right => Some(MouseButton::Right),
        platform::MouseButton::Middle => Some(MouseButton::Middle),
        platform::MouseButton::Back => Some(MouseButton::Back),
        platform::MouseButton::Forward => Some(MouseButton::Forward),
        platform::MouseButton::Other(n) => Some(MouseButton::Other(n)),
        _ => None,
    }
}

/// The scroll amount (lines widen from `f32` exactly).
#[must_use]
pub fn scroll_delta(delta: platform::ScrollDelta) -> Option<ScrollDelta> {
    match delta {
        platform::ScrollDelta::Lines { x, y } => Some(ScrollDelta::Lines {
            x: f64::from(x),
            y: f64::from(y),
        }),
        platform::ScrollDelta::Pixels { x, y } => Some(ScrollDelta::Pixels { x, y }),
        _ => None,
    }
}

fn key_input(event: &platform::KeyEvent, logical: LogicalKey) -> KeyInput {
    KeyInput::new(
        physical_key(event.physical_key),
        logical,
        button_state(event.state),
    )
    .with_repeat(event.repeat)
}

/// The input event for a platform event; `None` for events that are not input (resize, close,
/// scale factor, minimize, occlusion, cursor entered, focus gained, wake-ups).
///
/// Allocates for text and character keys; [`PlatformInput::apply_platform_event`] does not.
///
/// ```
/// use pragma_input_core::InputEvent;
/// use pragma_input_platform::convert;
/// use pragma_platform_core::{PlatformEvent, WindowId};
///
/// let window = WindowId::from_raw(2);
/// let lost = convert(&PlatformEvent::Focused { window, focused: false });
/// assert_eq!(lost, Some(InputEvent::FocusLost { window: pragma_input_platform::window_id(window) }));
/// assert_eq!(convert(&PlatformEvent::CloseRequested { window }), None);
/// ```
#[must_use]
pub fn convert(event: &PlatformEvent) -> Option<InputEvent> {
    match event {
        PlatformEvent::Key { window, event } => Some(InputEvent::Key {
            window: window_id(*window),
            input: key_input(event, logical_key(&event.logical_key)),
        }),
        PlatformEvent::TextInput { window, text } => Some(InputEvent::Text {
            window: window_id(*window),
            text: text.clone(),
        }),
        _ => convert_without_text(event),
    }
}

/// Every conversion that allocates nothing (all but keys and text).
fn convert_without_text(event: &PlatformEvent) -> Option<InputEvent> {
    match *event {
        PlatformEvent::ModifiersChanged {
            window,
            modifiers: m,
        } => Some(InputEvent::ModifiersChanged {
            window: window_id(window),
            modifiers: modifiers(m),
        }),
        PlatformEvent::MouseButton {
            window,
            button,
            state,
        } => Some(InputEvent::MouseButton {
            window: window_id(window),
            button: mouse_button(button)?,
            state: button_state(state),
        }),
        PlatformEvent::CursorMoved { window, position } => Some(InputEvent::CursorMoved {
            window: window_id(window),
            x: position.x,
            y: position.y,
        }),
        PlatformEvent::CursorLeft { window } => Some(InputEvent::CursorLeft {
            window: window_id(window),
        }),
        PlatformEvent::RawMouseMotion { dx, dy } => Some(InputEvent::MouseMotion { dx, dy }),
        PlatformEvent::MouseWheel { window, delta } => Some(InputEvent::Wheel {
            window: window_id(window),
            delta: scroll_delta(delta)?,
        }),
        PlatformEvent::Focused {
            window,
            focused: false,
        } => Some(InputEvent::FocusLost {
            window: window_id(window),
        }),
        _ => None,
    }
}

/// Every input event of a batch, in order (for recording).
///
/// ```
/// use pragma_input_platform::convert_all;
/// use pragma_platform_core::{PlatformEvent, PlatformEvents, Timestamp};
///
/// let mut events = PlatformEvents::new();
/// events.push(Timestamp::ZERO, PlatformEvent::WakeRequested);
/// events.push(Timestamp::ZERO, PlatformEvent::RawMouseMotion { dx: 1.0, dy: 0.0 });
/// assert_eq!(convert_all(&events).len(), 1);
/// ```
#[must_use]
pub fn convert_all(events: &PlatformEvents) -> Vec<InputEvent> {
    events.iter().filter_map(convert).collect()
}

/// Applying pragma_platform's events to [`Input`] directly: the engine's one-line integration
/// (DECISIONS #3).
pub trait PlatformInput {
    /// Applies the input part of `event`; non-input events are ignored. The same state as
    /// applying [`convert`]'s result, without allocating (the logical key, which the state does
    /// not use, is not copied).
    fn apply_platform_event(&mut self, event: &PlatformEvent);

    /// Applies every event of a batch, in order.
    ///
    /// ```
    /// use pragma_input_core::Input;
    /// use pragma_input_platform::PlatformInput;
    /// use pragma_platform_core::{PlatformEvent, PlatformEvents, Timestamp, WindowId};
    ///
    /// let window = WindowId::from_raw(1);
    /// let mut events = PlatformEvents::new();
    /// events.push(Timestamp::ZERO, PlatformEvent::TextInput { window, text: "hi".into() });
    /// let mut input = Input::new();
    /// input.begin_frame();
    /// input.apply_platform_events(&events);
    /// assert_eq!(input.text(), "hi");
    /// ```
    fn apply_platform_events(&mut self, events: &PlatformEvents) {
        for event in events.iter() {
            self.apply_platform_event(event);
        }
    }
}

impl PlatformInput for Input {
    fn apply_platform_event(&mut self, event: &PlatformEvent) {
        match event {
            PlatformEvent::Key { window, event } => self.apply(&InputEvent::Key {
                window: window_id(*window),
                input: key_input(event, LogicalKey::Unidentified),
            }),
            PlatformEvent::TextInput { text, .. } => self.apply_text(text),
            _ => {
                if let Some(input) = convert_without_text(event) {
                    self.apply(&input);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_maps_by_name() {
        for code in platform::KeyCode::ALL {
            let mapped = key_code(*code);
            assert_eq!(mapped.map(KeyCode::name), Some(code.name()), "{code:?}");
        }
        for named in platform::NamedKey::ALL {
            let mapped = logical_key(&platform::LogicalKey::Named(*named));
            assert!(
                matches!(mapped, LogicalKey::Named(n) if n.name() == named.name()),
                "{named:?}"
            );
        }
        assert_eq!(KeyCode::ALL.len(), platform::KeyCode::ALL.len());
        assert_eq!(NamedKey::ALL.len(), platform::NamedKey::ALL.len());
    }

    #[test]
    fn every_modifier_and_button_maps() {
        use platform::Modifiers as P;
        for (from, to) in [
            (P::SHIFT, Modifiers::SHIFT),
            (P::CONTROL, Modifiers::CONTROL),
            (P::ALT, Modifiers::ALT),
            (P::SUPER, Modifiers::SUPER),
            (P::NONE, Modifiers::NONE),
        ] {
            assert_eq!(modifiers(from), to);
        }
        assert_eq!(
            mouse_button(platform::MouseButton::Middle),
            Some(MouseButton::Middle)
        );
        assert_eq!(
            mouse_button(platform::MouseButton::Back),
            Some(MouseButton::Back)
        );
        assert_eq!(
            mouse_button(platform::MouseButton::Forward),
            Some(MouseButton::Forward)
        );
        assert_eq!(
            logical_key(&platform::LogicalKey::Dead(Some('`'))),
            LogicalKey::Dead(Some('`'))
        );
        assert_eq!(
            logical_key(&platform::LogicalKey::Unidentified),
            LogicalKey::Unidentified
        );
        assert_eq!(
            scroll_delta(platform::ScrollDelta::Lines { x: 0.5, y: -1.0 }),
            Some(ScrollDelta::Lines { x: 0.5, y: -1.0 })
        );
    }
}
