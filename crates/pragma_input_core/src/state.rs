//! Per-frame device state: [`Input`], [`Keyboard`], [`Mouse`] (DECISIONS #2, #5, #11).

use crate::{
    ButtonState, InputEvent, KeyCode, KeyInput, Modifiers, MouseButton, ScrollDelta, WindowId,
};

/// A set of key codes: one bit per [`KeyCode`], no allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
struct KeySet([u64; 4]);

const _: () = assert!(KeyCode::ALL.len() <= 4 * 64, "KeySet holds every KeyCode");

impl KeySet {
    fn locate(code: KeyCode) -> (usize, u64) {
        let index = code.index();
        (index / 64, 1_u64 << (index % 64))
    }

    fn contains(&self, code: KeyCode) -> bool {
        let (word, bit) = Self::locate(code);
        self.0.get(word).is_some_and(|w| w & bit != 0)
    }

    fn set(&mut self, code: KeyCode, on: bool) {
        let (word, bit) = Self::locate(code);
        if let Some(w) = self.0.get_mut(word) {
            if on {
                *w |= bit;
            } else {
                *w &= !bit;
            }
        }
    }

    fn clear(&mut self) {
        self.0 = [0; 4];
    }

    fn is_empty(&self) -> bool {
        self.0.iter().all(|w| *w == 0)
    }

    /// The keys in the set, in [`KeyCode::ALL`] order.
    fn iter(self) -> impl Iterator<Item = KeyCode> {
        KeyCode::ALL
            .iter()
            .copied()
            .filter(move |code| self.contains(*code))
    }
}

/// A set of mouse buttons: one bit per tracked [`MouseButton`], no allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
struct ButtonSet(u128);

impl ButtonSet {
    fn contains(self, button: MouseButton) -> bool {
        button.index().is_some_and(|i| self.0 & (1_u128 << i) != 0)
    }

    fn set(&mut self, button: MouseButton, on: bool) {
        if let Some(i) = button.index() {
            if on {
                self.0 |= 1_u128 << i;
            } else {
                self.0 &= !(1_u128 << i);
            }
        }
    }

    fn iter(self) -> impl Iterator<Item = MouseButton> {
        (0..u128::BITS)
            .filter(move |i| self.0 & (1_u128 << i) != 0)
            .filter_map(MouseButton::from_index)
    }
}

/// The keyboard's state for the current frame.
///
/// ```
/// use pragma_input_core::{Input, InputEvent, KeyCode, KeyInput, WindowId};
///
/// let window = WindowId::from_raw(1);
/// let mut input = Input::new();
/// input.begin_frame();
/// input.apply(&InputEvent::Key { window, input: KeyInput::pressed(KeyCode::KeyW) });
/// let keyboard = input.keyboard();
/// assert!(keyboard.pressed(KeyCode::KeyW) && keyboard.just_pressed(KeyCode::KeyW));
/// assert_eq!(keyboard.pressed_keys().collect::<Vec<_>>(), [KeyCode::KeyW]);
///
/// input.begin_frame();
/// assert!(input.keyboard().pressed(KeyCode::KeyW));
/// assert!(!input.keyboard().just_pressed(KeyCode::KeyW));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Keyboard {
    pressed: KeySet,
    just_pressed: KeySet,
    just_released: KeySet,
    repeated: KeySet,
    modifiers: Modifiers,
}

impl Keyboard {
    /// Whether `key` is held now.
    #[must_use]
    pub fn pressed(&self, key: KeyCode) -> bool {
        self.pressed.contains(key)
    }

    /// Whether `key` went down during this frame (also when it went up again in the same
    /// frame).
    #[must_use]
    pub fn just_pressed(&self, key: KeyCode) -> bool {
        self.just_pressed.contains(key)
    }

    /// Whether `key` went up during this frame (also when it went down in the same frame).
    #[must_use]
    pub fn just_released(&self, key: KeyCode) -> bool {
        self.just_released.contains(key)
    }

    /// Whether the OS auto-repeated `key` during this frame (text-editing style navigation,
    /// repeated undo).
    #[must_use]
    pub fn repeated(&self, key: KeyCode) -> bool {
        self.repeated.contains(key)
    }

    /// Whether any key is held.
    #[must_use]
    pub fn any_pressed(&self) -> bool {
        !self.pressed.is_empty()
    }

    /// The modifiers held, as the OS last reported them.
    #[must_use]
    pub const fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    /// The held keys, in [`KeyCode::ALL`] order.
    pub fn pressed_keys(&self) -> impl Iterator<Item = KeyCode> + '_ {
        self.pressed.iter()
    }

    /// The keys that went down during this frame, in [`KeyCode::ALL`] order.
    pub fn just_pressed_keys(&self) -> impl Iterator<Item = KeyCode> + '_ {
        self.just_pressed.iter()
    }

    /// The keys that went up during this frame, in [`KeyCode::ALL`] order.
    pub fn just_released_keys(&self) -> impl Iterator<Item = KeyCode> + '_ {
        self.just_released.iter()
    }

    fn begin_frame(&mut self) {
        self.just_pressed.clear();
        self.just_released.clear();
        self.repeated.clear();
    }

    fn key(&mut self, input: &KeyInput) {
        let Some(code) = input.key.code() else {
            return;
        };
        match input.state {
            ButtonState::Pressed if input.repeat => {
                // A repeat of a key held since before input knew of it (focus came back while
                // it was down) marks it held, but it is no new press (DECISIONS #11).
                self.pressed.set(code, true);
                self.repeated.set(code, true);
            }
            ButtonState::Pressed => {
                if !self.pressed.contains(code) {
                    self.pressed.set(code, true);
                    self.just_pressed.set(code, true);
                }
            }
            ButtonState::Released => {
                if self.pressed.contains(code) {
                    self.pressed.set(code, false);
                    self.just_released.set(code, true);
                }
            }
        }
    }

    fn release_all(&mut self) {
        for code in self.pressed.iter() {
            self.just_released.set(code, true);
        }
        self.pressed.clear();
        self.modifiers = Modifiers::NONE;
    }
}

/// A two-component amount (motion, wheel), in the event's units.
///
/// ```
/// use pragma_input_core::Delta;
///
/// let d = Delta::new(1.5, -2.0);
/// assert_eq!((d.x, d.y), (1.5, -2.0));
/// assert!(Delta::ZERO.is_zero() && !d.is_zero());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Delta {
    /// Horizontal.
    pub x: f64,
    /// Vertical.
    pub y: f64,
}

impl Delta {
    /// No amount.
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    /// The amount (`x`, `y`).
    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Whether both components are zero.
    #[must_use]
    pub fn is_zero(self) -> bool {
        self.x == 0.0 && self.y == 0.0
    }

    /// Adds `(x, y)`, saturating at `±f64::MAX` so the sum stays finite (DECISIONS #11).
    fn accumulate(&mut self, x: f64, y: f64) {
        self.x = saturating_add(self.x, x);
        self.y = saturating_add(self.y, y);
    }
}

fn saturating_add(a: f64, b: f64) -> f64 {
    let sum = a + b;
    if sum.is_finite() {
        sum
    } else if sum > 0.0 {
        f64::MAX
    } else {
        f64::MIN
    }
}

/// The wheel's scrolling during one frame, in lines and in pixels separately (the units do not
/// convert without knowing the content's line height).
///
/// ```
/// use pragma_input_core::{Delta, Wheel};
///
/// let wheel = Wheel::default();
/// assert!(wheel.is_zero());
/// assert_eq!(wheel.lines, Delta::ZERO);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Wheel {
    /// Lines (wheels with notches).
    pub lines: Delta,
    /// Physical pixels (touchpads, smooth wheels).
    pub pixels: Delta,
}

impl Wheel {
    /// Whether nothing scrolled.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.lines.is_zero() && self.pixels.is_zero()
    }
}

/// Where the cursor is: over which window, in that client area's physical pixels.
///
/// ```
/// use pragma_input_core::{CursorPosition, WindowId};
///
/// let cursor = CursorPosition { window: WindowId::from_raw(1), x: 10.0, y: 20.0 };
/// assert_eq!(cursor.x, 10.0);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CursorPosition {
    /// The window.
    pub window: WindowId,
    /// Pixels to the right of the client area's left edge.
    pub x: f64,
    /// Pixels below the client area's top edge.
    pub y: f64,
}

/// The mouse's state for the current frame.
///
/// ```
/// use pragma_input_core::{ButtonState, Delta, Input, InputEvent, MouseButton, WindowId};
///
/// let window = WindowId::from_raw(1);
/// let mut input = Input::new();
/// input.begin_frame();
/// input.apply(&InputEvent::MouseMotion { dx: 3.0, dy: -1.0 });
/// input.apply(&InputEvent::MouseMotion { dx: 1.0, dy: 0.0 });
/// input.apply(&InputEvent::MouseButton {
///     window,
///     button: MouseButton::Right,
///     state: ButtonState::Pressed,
/// });
/// let mouse = input.mouse();
/// assert_eq!(mouse.motion(), Delta::new(4.0, -1.0));
/// assert!(mouse.just_pressed(MouseButton::Right));
///
/// input.begin_frame();
/// assert!(input.mouse().motion().is_zero());
/// assert!(input.mouse().pressed(MouseButton::Right));
/// ```
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mouse {
    pressed: ButtonSet,
    just_pressed: ButtonSet,
    just_released: ButtonSet,
    cursor: Option<CursorPosition>,
    motion: Delta,
    wheel: Wheel,
}

impl Mouse {
    /// Whether `button` is held now.
    #[must_use]
    pub fn pressed(&self, button: MouseButton) -> bool {
        self.pressed.contains(button)
    }

    /// Whether `button` went down during this frame.
    #[must_use]
    pub fn just_pressed(&self, button: MouseButton) -> bool {
        self.just_pressed.contains(button)
    }

    /// Whether `button` went up during this frame.
    #[must_use]
    pub fn just_released(&self, button: MouseButton) -> bool {
        self.just_released.contains(button)
    }

    /// The held buttons (named buttons first, then `Other` by number).
    pub fn pressed_buttons(&self) -> impl Iterator<Item = MouseButton> + '_ {
        self.pressed.iter()
    }

    /// The cursor's last position, `None` before it moved over a window and after it left.
    #[must_use]
    pub const fn cursor(&self) -> Option<CursorPosition> {
        self.cursor
    }

    /// The raw motion accumulated during this frame (for a fly camera).
    #[must_use]
    pub const fn motion(&self) -> Delta {
        self.motion
    }

    /// The scrolling accumulated during this frame.
    #[must_use]
    pub const fn wheel(&self) -> Wheel {
        self.wheel
    }

    fn begin_frame(&mut self) {
        self.just_pressed = ButtonSet::default();
        self.just_released = ButtonSet::default();
        self.motion = Delta::ZERO;
        self.wheel = Wheel::default();
    }

    fn button(&mut self, button: MouseButton, state: ButtonState) {
        let held = self.pressed.contains(button);
        match state {
            ButtonState::Pressed if !held => {
                self.pressed.set(button, true);
                self.just_pressed.set(button, true);
            }
            ButtonState::Released if held => {
                self.pressed.set(button, false);
                self.just_released.set(button, true);
            }
            ButtonState::Pressed | ButtonState::Released => {}
        }
    }

    fn release_all(&mut self) {
        self.just_released.0 |= self.pressed.0;
        self.pressed = ButtonSet::default();
    }
}

/// The input state: a pure function of the events applied (DECISIONS #2). Once per frame the
/// host calls [`begin_frame`](Self::begin_frame), then [`apply`](Self::apply) for each event,
/// then reads [`keyboard`](Self::keyboard), [`mouse`](Self::mouse) and [`text`](Self::text).
///
/// Applying an event never allocates, except that the frame's text buffer grows to the
/// longest text of a frame once (DECISIONS #11). Events with non-finite numbers are ignored.
///
/// ```
/// use pragma_input_core::{Input, InputEvent, KeyCode, KeyInput, WindowId};
///
/// let window = WindowId::from_raw(1);
/// let frame = [
///     InputEvent::Key { window, input: KeyInput::pressed(KeyCode::KeyF) },
///     InputEvent::Key { window, input: KeyInput::released(KeyCode::KeyF) },
/// ];
/// let mut input = Input::new();
/// input.begin_frame();
/// for event in &frame {
///     input.apply(event);
/// }
/// // A tap inside one frame is not lost (DECISIONS #5).
/// let keys = input.keyboard();
/// assert!(keys.just_pressed(KeyCode::KeyF) && keys.just_released(KeyCode::KeyF));
/// assert!(!keys.pressed(KeyCode::KeyF));
/// ```
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Input {
    keyboard: Keyboard,
    mouse: Mouse,
    text: String,
}

impl Input {
    /// Nothing held, nothing moved.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts a frame: clears the "just" sets, repeats, motion, wheel and text; held keys and
    /// buttons, modifiers and the cursor position stay.
    pub fn begin_frame(&mut self) {
        self.keyboard.begin_frame();
        self.mouse.begin_frame();
        self.text.clear();
    }

    /// Applies one event to the current frame.
    pub fn apply(&mut self, event: &InputEvent) {
        match event {
            InputEvent::Key { input, .. } => self.keyboard.key(input),
            InputEvent::ModifiersChanged { modifiers, .. } => self.keyboard.modifiers = *modifiers,
            InputEvent::Text { text, .. } => self.apply_text(text),
            InputEvent::MouseButton { button, state, .. } => self.mouse.button(*button, *state),
            InputEvent::CursorMoved { window, x, y } => {
                if x.is_finite() && y.is_finite() {
                    self.mouse.cursor = Some(CursorPosition {
                        window: *window,
                        x: *x,
                        y: *y,
                    });
                }
            }
            InputEvent::CursorLeft { window } => {
                if self.mouse.cursor.is_some_and(|c| c.window == *window) {
                    self.mouse.cursor = None;
                }
            }
            InputEvent::MouseMotion { dx, dy } => {
                if dx.is_finite() && dy.is_finite() {
                    self.mouse.motion.accumulate(*dx, *dy);
                }
            }
            InputEvent::Wheel { delta, .. } => match *delta {
                ScrollDelta::Lines { x, y } if x.is_finite() && y.is_finite() => {
                    self.mouse.wheel.lines.accumulate(x, y);
                }
                ScrollDelta::Pixels { x, y } if x.is_finite() && y.is_finite() => {
                    self.mouse.wheel.pixels.accumulate(x, y);
                }
                ScrollDelta::Lines { .. } | ScrollDelta::Pixels { .. } => {}
            },
            InputEvent::FocusLost { .. } => self.release_all(),
        }
    }

    /// Applies [`InputEvent::Text`] with borrowed text: the same effect without building the
    /// event (the platform bridge uses it so that no event allocates).
    pub fn apply_text(&mut self, text: &str) {
        self.text.push_str(text);
    }

    /// Releases every held key and button (they report `just_released`) and clears the
    /// modifiers: what [`InputEvent::FocusLost`] does (DECISIONS #11).
    pub fn release_all(&mut self) {
        self.keyboard.release_all();
        self.mouse.release_all();
    }

    /// The keyboard.
    #[must_use]
    pub const fn keyboard(&self) -> &Keyboard {
        &self.keyboard
    }

    /// The mouse.
    #[must_use]
    pub const fn mouse(&self) -> &Mouse {
        &self.mouse
    }

    /// The text typed during this frame, in order (for UI text fields; DECISIONS #12).
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: WindowId = WindowId::from_raw(1);

    fn key(input: &mut Input, code: KeyCode, state: ButtonState) {
        let input_event = match state {
            ButtonState::Pressed => KeyInput::pressed(code),
            ButtonState::Released => KeyInput::released(code),
        };
        input.apply(&InputEvent::Key {
            window: W,
            input: input_event,
        });
    }

    #[test]
    fn press_release_press_in_one_frame() {
        let mut input = Input::new();
        input.begin_frame();
        key(&mut input, KeyCode::KeyA, ButtonState::Pressed);
        key(&mut input, KeyCode::KeyA, ButtonState::Released);
        key(&mut input, KeyCode::KeyA, ButtonState::Pressed);
        let k = input.keyboard();
        assert!(k.pressed(KeyCode::KeyA) && k.just_pressed(KeyCode::KeyA));
        assert!(k.just_released(KeyCode::KeyA));
    }

    #[test]
    fn duplicates_and_stray_releases_change_nothing() {
        let mut input = Input::new();
        input.begin_frame();
        key(&mut input, KeyCode::KeyB, ButtonState::Released);
        assert!(!input.keyboard().just_released(KeyCode::KeyB));
        key(&mut input, KeyCode::KeyB, ButtonState::Pressed);
        input.begin_frame();
        key(&mut input, KeyCode::KeyB, ButtonState::Pressed);
        assert!(!input.keyboard().just_pressed(KeyCode::KeyB));
        assert!(input.keyboard().pressed(KeyCode::KeyB));
    }

    #[test]
    fn repeats_mark_held_keys_without_a_new_press() {
        let mut input = Input::new();
        input.begin_frame();
        input.apply(&InputEvent::Key {
            window: W,
            input: KeyInput::pressed(KeyCode::ArrowLeft).with_repeat(true),
        });
        let k = input.keyboard();
        assert!(k.pressed(KeyCode::ArrowLeft) && k.repeated(KeyCode::ArrowLeft));
        assert!(!k.just_pressed(KeyCode::ArrowLeft));
        input.begin_frame();
        assert!(!input.keyboard().repeated(KeyCode::ArrowLeft));
    }

    #[test]
    fn unidentified_keys_change_nothing() {
        let mut input = Input::new();
        input.begin_frame();
        input.apply(&InputEvent::Key {
            window: W,
            input: KeyInput::new(
                crate::PhysicalKey::Unidentified,
                crate::LogicalKey::Character("x".into()),
                ButtonState::Pressed,
            ),
        });
        assert!(!input.keyboard().any_pressed());
        assert_eq!(input, {
            let mut fresh = Input::new();
            fresh.begin_frame();
            fresh
        });
    }

    #[test]
    fn focus_loss_releases_everything() {
        let mut input = Input::new();
        input.begin_frame();
        key(&mut input, KeyCode::KeyW, ButtonState::Pressed);
        key(&mut input, KeyCode::ShiftLeft, ButtonState::Pressed);
        input.apply(&InputEvent::ModifiersChanged {
            window: W,
            modifiers: Modifiers::SHIFT,
        });
        input.apply(&InputEvent::MouseButton {
            window: W,
            button: MouseButton::Other(7),
            state: ButtonState::Pressed,
        });
        input.begin_frame();
        input.apply(&InputEvent::FocusLost { window: W });
        let k = input.keyboard();
        assert!(!k.any_pressed() && k.modifiers().is_empty());
        assert_eq!(
            k.just_released_keys().collect::<Vec<_>>(),
            [KeyCode::KeyW, KeyCode::ShiftLeft]
        );
        let m = input.mouse();
        assert!(!m.pressed(MouseButton::Other(7)) && m.just_released(MouseButton::Other(7)));
        assert_eq!(m.pressed_buttons().count(), 0);
    }

    #[test]
    fn cursor_follows_windows() {
        let other = WindowId::from_raw(2);
        let mut input = Input::new();
        input.begin_frame();
        assert_eq!(input.mouse().cursor(), None);
        input.apply(&InputEvent::CursorMoved {
            window: W,
            x: 5.0,
            y: 6.0,
        });
        input.apply(&InputEvent::CursorLeft { window: other });
        assert_eq!(
            input.mouse().cursor(),
            Some(CursorPosition {
                window: W,
                x: 5.0,
                y: 6.0
            })
        );
        input.apply(&InputEvent::CursorMoved {
            window: W,
            x: f64::NAN,
            y: 0.0,
        });
        assert_eq!(input.mouse().cursor().map(|c| c.x), Some(5.0));
        input.apply(&InputEvent::CursorLeft { window: W });
        assert_eq!(input.mouse().cursor(), None);
    }

    #[test]
    fn motion_and_wheel_accumulate_and_stay_finite() {
        let mut input = Input::new();
        input.begin_frame();
        input.apply(&InputEvent::MouseMotion {
            dx: f64::MAX,
            dy: f64::MIN,
        });
        input.apply(&InputEvent::MouseMotion {
            dx: f64::MAX,
            dy: f64::MIN,
        });
        input.apply(&InputEvent::MouseMotion {
            dx: f64::INFINITY,
            dy: 1.0,
        });
        assert_eq!(input.mouse().motion(), Delta::new(f64::MAX, f64::MIN));
        for delta in [
            ScrollDelta::Lines { x: 0.0, y: 1.0 },
            ScrollDelta::Lines { x: 0.5, y: 1.0 },
            ScrollDelta::Pixels { x: 2.0, y: -3.0 },
            ScrollDelta::Pixels {
                x: f64::NAN,
                y: 1.0,
            },
            ScrollDelta::Lines {
                x: 0.0,
                y: f64::NEG_INFINITY,
            },
        ] {
            input.apply(&InputEvent::Wheel { window: W, delta });
        }
        let wheel = input.mouse().wheel();
        assert_eq!(wheel.lines, Delta::new(0.5, 2.0));
        assert_eq!(wheel.pixels, Delta::new(2.0, -3.0));
        input.begin_frame();
        assert!(input.mouse().wheel().is_zero() && input.mouse().motion().is_zero());
    }

    #[test]
    fn text_is_per_frame() {
        let mut input = Input::new();
        input.begin_frame();
        input.apply(&InputEvent::Text {
            window: W,
            text: "пр".into(),
        });
        input.apply_text("и");
        assert_eq!(input.text(), "при");
        input.begin_frame();
        assert_eq!(input.text(), "");
    }

    #[test]
    fn untracked_buttons_are_ignored() {
        let mut input = Input::new();
        input.begin_frame();
        input.apply(&InputEvent::MouseButton {
            window: W,
            button: MouseButton::Other(u16::MAX),
            state: ButtonState::Pressed,
        });
        assert_eq!(input.mouse().pressed_buttons().count(), 0);
        assert!(!input.mouse().just_pressed(MouseButton::Other(u16::MAX)));
    }
}
