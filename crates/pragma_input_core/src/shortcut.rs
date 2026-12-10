//! [`Shortcut`]: a key with exact modifiers, for the editor's commands (the general action
//! maps are M3; DECISIONS #13).

use std::fmt;
use std::str::FromStr;

use crate::{KeyCode, Keyboard, Modifiers};

/// A keyboard shortcut: modifiers plus one key, by position (DECISIONS #4).
///
/// It is [`triggered`](Self::triggered) in the frame its key goes down while exactly its
/// modifiers are held: `Ctrl+S` does not fire on `Ctrl+Shift+S`. It parses from and prints as
/// `Ctrl+Shift+S` (modifiers in any order and case; the key as a [`KeyCode::label`] or a W3C
/// name).
///
/// ```
/// use pragma_input_core::{
///     Input, InputEvent, KeyCode, KeyInput, Modifiers, Shortcut, WindowId,
/// };
///
/// let save: Shortcut = "Ctrl+S".parse()?;
/// assert_eq!(save, Shortcut::new(Modifiers::CONTROL, KeyCode::KeyS));
/// assert_eq!(save.to_string(), "Ctrl+S");
///
/// let window = WindowId::from_raw(1);
/// let mut input = Input::new();
/// input.begin_frame();
/// input.apply(&InputEvent::ModifiersChanged { window, modifiers: Modifiers::CONTROL });
/// input.apply(&InputEvent::Key { window, input: KeyInput::pressed(KeyCode::KeyS) });
/// assert!(save.triggered(input.keyboard()));
/// assert!(!Shortcut::key(KeyCode::KeyS).triggered(input.keyboard()));
/// # Ok::<(), pragma_input_core::ParseShortcutError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Shortcut {
    modifiers: Modifiers,
    key: KeyCode,
    on_repeat: bool,
}

impl Shortcut {
    /// `key` with exactly `modifiers` held.
    #[must_use]
    pub const fn new(modifiers: Modifiers, key: KeyCode) -> Self {
        Self {
            modifiers,
            key,
            on_repeat: false,
        }
    }

    /// `key` with no modifier held.
    #[must_use]
    pub const fn key(key: KeyCode) -> Self {
        Self::new(Modifiers::NONE, key)
    }

    /// The same shortcut, also triggered by the OS's auto-repeat of the held key (repeated undo,
    /// nudging a selection with the arrows).
    ///
    /// ```
    /// use pragma_input_core::{Input, InputEvent, KeyCode, KeyInput, Shortcut, WindowId};
    ///
    /// let nudge = Shortcut::key(KeyCode::ArrowLeft).on_repeat(true);
    /// let mut input = Input::new();
    /// input.begin_frame();
    /// let repeat = KeyInput::pressed(KeyCode::ArrowLeft).with_repeat(true);
    /// input.apply(&InputEvent::Key { window: WindowId::from_raw(1), input: repeat });
    /// assert!(nudge.triggered(input.keyboard()));
    /// assert!(!Shortcut::key(KeyCode::ArrowLeft).triggered(input.keyboard()));
    /// ```
    #[must_use]
    pub const fn on_repeat(mut self, on_repeat: bool) -> Self {
        self.on_repeat = on_repeat;
        self
    }

    /// The modifiers.
    #[must_use]
    pub const fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    /// The key.
    #[must_use]
    pub const fn key_code(&self) -> KeyCode {
        self.key
    }

    /// Whether auto-repeats trigger it.
    #[must_use]
    pub const fn repeats(&self) -> bool {
        self.on_repeat
    }

    /// Whether the shortcut fires in this frame: its key went down (or repeated, if
    /// [`on_repeat`](Self::on_repeat)) and exactly its modifiers are held.
    #[must_use]
    pub fn triggered(&self, keyboard: &Keyboard) -> bool {
        let key =
            keyboard.just_pressed(self.key) || (self.on_repeat && keyboard.repeated(self.key));
        key && keyboard.modifiers() == self.modifiers
    }
}

/// `Ctrl+Alt+Shift+Super+Key`, the key as its [`KeyCode::label`].
impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.modifiers.is_empty() {
            write!(f, "{}+", self.modifiers)?;
        }
        f.write_str(self.key.label())
    }
}

/// Why a shortcut did not parse.
///
/// ```
/// use pragma_input_core::{ParseShortcutError, Shortcut};
///
/// let error = "Ctrl+Hyperspace".parse::<Shortcut>().unwrap_err();
/// assert_eq!(error, ParseShortcutError::UnknownKey("Hyperspace".into()));
/// assert_eq!(error.code(), "unknown_key");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseShortcutError {
    /// The text is empty, or a part between `+` signs is.
    EmptyPart,
    /// A part before the key is not `Ctrl`, `Control`, `Alt`, `Shift`, `Super`, `Meta`, `Win`
    /// or `Cmd`.
    UnknownModifier(String),
    /// The last part names no key.
    UnknownKey(String),
    /// A modifier appears twice.
    DuplicateModifier(String),
}

impl ParseShortcutError {
    /// A stable machine-readable code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::EmptyPart => "empty_part",
            Self::UnknownModifier(_) => "unknown_modifier",
            Self::UnknownKey(_) => "unknown_key",
            Self::DuplicateModifier(_) => "duplicate_modifier",
        }
    }
}

impl fmt::Display for ParseShortcutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPart => f.write_str("a shortcut part is empty"),
            Self::UnknownModifier(part) => write!(f, "unknown modifier `{part}`"),
            Self::UnknownKey(part) => write!(f, "unknown key `{part}`"),
            Self::DuplicateModifier(part) => write!(f, "modifier `{part}` appears twice"),
        }
    }
}

impl std::error::Error for ParseShortcutError {}

fn parse_modifier(part: &str) -> Option<Modifiers> {
    const NAMES: [(&str, Modifiers); 8] = [
        ("ctrl", Modifiers::CONTROL),
        ("control", Modifiers::CONTROL),
        ("alt", Modifiers::ALT),
        ("shift", Modifiers::SHIFT),
        ("super", Modifiers::SUPER),
        ("meta", Modifiers::SUPER),
        ("win", Modifiers::SUPER),
        ("cmd", Modifiers::SUPER),
    ];
    NAMES
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(part))
        .map(|(_, flag)| *flag)
}

impl FromStr for Shortcut {
    type Err = ParseShortcutError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut parts = text.split('+').map(str::trim);
        let key_part = parts.next_back().unwrap_or_default();
        let mut modifiers = Modifiers::NONE;
        for part in parts {
            if part.is_empty() {
                return Err(ParseShortcutError::EmptyPart);
            }
            let flag = parse_modifier(part)
                .ok_or_else(|| ParseShortcutError::UnknownModifier(part.to_owned()))?;
            if modifiers.contains(flag) {
                return Err(ParseShortcutError::DuplicateModifier(part.to_owned()));
            }
            modifiers |= flag;
        }
        if key_part.is_empty() {
            return Err(ParseShortcutError::EmptyPart);
        }
        let key = KeyCode::from_label(key_part)
            .ok_or_else(|| ParseShortcutError::UnknownKey(key_part.to_owned()))?;
        Ok(Self::new(modifiers, key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Input, InputEvent, KeyInput, WindowId};

    #[test]
    fn display_parse_round_trip() {
        let all = Modifiers::from_flags(true, true, true, true);
        for code in KeyCode::ALL {
            for modifiers in [Modifiers::NONE, Modifiers::CONTROL, all] {
                let shortcut = Shortcut::new(modifiers, *code);
                assert_eq!(shortcut.to_string().parse(), Ok(shortcut), "{shortcut}");
            }
        }
    }

    #[test]
    fn parse_forms_and_errors() {
        let ctrl_shift_z = Shortcut::new(Modifiers::CONTROL | Modifiers::SHIFT, KeyCode::KeyZ);
        assert_eq!("shift + ctrl + z".parse(), Ok(ctrl_shift_z));
        assert_eq!("Control+Shift+KeyZ".parse(), Ok(ctrl_shift_z));
        assert_eq!(
            "Cmd+F5".parse(),
            Ok(Shortcut::new(Modifiers::SUPER, KeyCode::F5))
        );
        assert_eq!("".parse::<Shortcut>(), Err(ParseShortcutError::EmptyPart));
        assert_eq!(
            "Ctrl+".parse::<Shortcut>(),
            Err(ParseShortcutError::EmptyPart)
        );
        assert_eq!(
            "Ctrl++S".parse::<Shortcut>(),
            Err(ParseShortcutError::EmptyPart)
        );
        assert_eq!(
            "Hyper+S".parse::<Shortcut>(),
            Err(ParseShortcutError::UnknownModifier("Hyper".into()))
        );
        assert_eq!(
            "Ctrl+Control+S".parse::<Shortcut>(),
            Err(ParseShortcutError::DuplicateModifier("Control".into()))
        );
        let error = ParseShortcutError::UnknownKey("x y".into());
        assert_eq!(error.to_string(), "unknown key `x y`");
        for error in [
            ParseShortcutError::EmptyPart,
            ParseShortcutError::UnknownModifier(String::new()),
            ParseShortcutError::DuplicateModifier(String::new()),
        ] {
            assert!(!error.to_string().is_empty() && !error.code().is_empty());
        }
    }

    #[test]
    fn triggers_on_the_press_with_exact_modifiers() {
        let window = WindowId::from_raw(1);
        let undo = Shortcut::new(Modifiers::CONTROL, KeyCode::KeyZ);
        let redo = Shortcut::new(Modifiers::CONTROL | Modifiers::SHIFT, KeyCode::KeyZ);
        let mut input = Input::new();
        input.begin_frame();
        input.apply(&InputEvent::ModifiersChanged {
            window,
            modifiers: Modifiers::CONTROL | Modifiers::SHIFT,
        });
        input.apply(&InputEvent::Key {
            window,
            input: KeyInput::pressed(KeyCode::KeyZ),
        });
        assert!(redo.triggered(input.keyboard()) && !undo.triggered(input.keyboard()));
        // Held, not pressed again: no trigger in the next frame.
        input.begin_frame();
        assert!(!redo.triggered(input.keyboard()));
        input.apply(&InputEvent::Key {
            window,
            input: KeyInput::pressed(KeyCode::KeyZ).with_repeat(true),
        });
        assert!(!redo.triggered(input.keyboard()));
        assert!(redo.on_repeat(true).triggered(input.keyboard()));
        assert!(redo.on_repeat(true).repeats() && !redo.repeats());
        assert_eq!(redo.key_code(), KeyCode::KeyZ);
        assert_eq!(redo.modifiers(), Modifiers::CONTROL | Modifiers::SHIFT);
    }
}
