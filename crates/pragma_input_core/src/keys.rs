//! Keys: physical [`KeyCode`]s (by position) for state, bindings and shortcuts, and
//! [`LogicalKey`]s (by layout) for display only (DECISIONS #4).
//!
//! Both sets are the W3C UI Events names (`KeyboardEvent.code` and `KeyboardEvent.key`), the
//! same names pragma_platform uses, so the platform conversion maps them by name and cannot
//! drift (DECISIONS #10).

macro_rules! define_key_codes {
    ($($name:ident),* $(,)?) => {
        /// A physical key, by its position on a US keyboard (the W3C UI Events
        /// `KeyboardEvent.code`): `KeyW` is the key left of `KeyE` on every layout, so
        /// bindings and shortcuts do not move when the layout changes (DECISIONS #4).
        ///
        /// ```
        /// use pragma_input_core::KeyCode;
        ///
        /// assert_eq!(KeyCode::KeyW.name(), "KeyW");
        /// assert_eq!(KeyCode::from_name("Escape"), Some(KeyCode::Escape));
        /// assert!(KeyCode::ALL.contains(&KeyCode::F12));
        /// ```
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[non_exhaustive]
        pub enum KeyCode {
            $(
                #[doc = concat!("The `", stringify!($name), "` key (W3C UI Events code).")]
                $name,
            )*
        }

        impl KeyCode {
            /// Every key code, in declaration order (the order of [`Keyboard::pressed_keys`](crate::Keyboard::pressed_keys)).
            pub const ALL: &'static [KeyCode] = &[$(KeyCode::$name),*];

            /// The W3C name (`"KeyA"`, `"ArrowUp"`, `"F5"`).
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(KeyCode::$name => stringify!($name),)*
                }
            }

            /// The key with the W3C name `name` (case-sensitive), if there is one.
            #[must_use]
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $(stringify!($name) => Some(KeyCode::$name),)*
                    _ => None,
                }
            }
        }
    };
}

define_key_codes! {
            Backquote, Backslash, BracketLeft, BracketRight, Comma, Digit0, Digit1, Digit2, Digit3,
            Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, Equal, IntlBackslash, IntlRo, IntlYen,
            KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN,
            KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ, Minus, Period,
            Quote, Semicolon, Slash, AltLeft, AltRight, Backspace, CapsLock, ContextMenu,
            ControlLeft, ControlRight, Enter, SuperLeft, SuperRight, ShiftLeft, ShiftRight, Space,
            Tab, Convert, KanaMode, Lang1, Lang2, Lang3, Lang4, Lang5, NonConvert, Delete, End,
            Help, Home, Insert, PageDown, PageUp, ArrowDown, ArrowLeft, ArrowRight, ArrowUp,
            NumLock, Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7,
            Numpad8, Numpad9, NumpadAdd, NumpadBackspace, NumpadClear, NumpadClearEntry,
            NumpadComma, NumpadDecimal, NumpadDivide, NumpadEnter, NumpadEqual, NumpadHash,
            NumpadMemoryAdd, NumpadMemoryClear, NumpadMemoryRecall, NumpadMemoryStore,
            NumpadMemorySubtract, NumpadMultiply, NumpadParenLeft, NumpadParenRight, NumpadStar,
            NumpadSubtract, Escape, Fn, FnLock, PrintScreen, ScrollLock, Pause, BrowserBack,
            BrowserFavorites, BrowserForward, BrowserHome, BrowserRefresh, BrowserSearch,
            BrowserStop, Eject, LaunchApp1, LaunchApp2, LaunchMail, MediaPlayPause, MediaSelect,
            MediaStop, MediaTrackNext, MediaTrackPrevious, Power, Sleep, AudioVolumeDown,
            AudioVolumeMute, AudioVolumeUp, WakeUp, Meta, Hyper, Turbo, Abort, Resume, Suspend,
            Again, Copy, Cut, Find, Open, Paste, Props, Select, Undo, Hiragana, Katakana, F1, F2,
            F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19, F20, F21,
            F22, F23, F24, F25, F26, F27, F28, F29, F30, F31, F32, F33, F34, F35,
}

macro_rules! define_named_keys {
    ($($name:ident),* $(,)?) => {
        /// A key with a name rather than a character (the W3C UI Events `KeyboardEvent.key`
        /// values), as part of a [`LogicalKey`].
        ///
        /// ```
        /// use pragma_input_core::NamedKey;
        ///
        /// assert_eq!(NamedKey::from_name("Enter"), Some(NamedKey::Enter));
        /// assert_eq!(NamedKey::Enter.name(), "Enter");
        /// ```
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[non_exhaustive]
        pub enum NamedKey {
            $(
                #[doc = concat!("The `", stringify!($name), "` key (W3C UI Events key).")]
                $name,
            )*
        }

        impl NamedKey {
            /// Every named key, in declaration order.
            pub const ALL: &'static [NamedKey] = &[$(NamedKey::$name),*];

            /// The W3C name.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(NamedKey::$name => stringify!($name),)*
                }
            }

            /// The named key with the W3C name `name` (case-sensitive), if there is one.
            #[must_use]
            pub fn from_name(name: &str) -> Option<Self> {
                match name {
                    $(stringify!($name) => Some(NamedKey::$name),)*
                    _ => None,
                }
            }
        }
    };
}

define_named_keys! {
            Alt, AltGraph, CapsLock, Control, Fn, FnLock, NumLock, ScrollLock, Shift, Symbol,
            SymbolLock, Meta, Hyper, Super, Enter, Tab, Space, ArrowDown, ArrowLeft, ArrowRight,
            ArrowUp, End, Home, PageDown, PageUp, Backspace, Clear, Copy, CrSel, Cut, Delete,
            EraseEof, ExSel, Insert, Paste, Redo, Undo, Accept, Again, Attn, Cancel, ContextMenu,
            Escape, Execute, Find, Help, Pause, Play, Props, Select, ZoomIn, ZoomOut,
            BrightnessDown, BrightnessUp, Eject, LogOff, Power, PowerOff, PrintScreen, Hibernate,
            Standby, WakeUp, AllCandidates, Alphanumeric, CodeInput, Compose, Convert, FinalMode,
            GroupFirst, GroupLast, GroupNext, GroupPrevious, ModeChange, NextCandidate, NonConvert,
            PreviousCandidate, Process, SingleCandidate, HangulMode, HanjaMode, JunjaMode, Eisu,
            Hankaku, Hiragana, HiraganaKatakana, KanaMode, KanjiMode, Katakana, Romaji, Zenkaku,
            ZenkakuHankaku, Soft1, Soft2, Soft3, Soft4, ChannelDown, ChannelUp, Close, MailForward,
            MailReply, MailSend, MediaClose, MediaFastForward, MediaPause, MediaPlay,
            MediaPlayPause, MediaRecord, MediaRewind, MediaStop, MediaTrackNext,
            MediaTrackPrevious, New, Open, Print, Save, SpellCheck, Key11, Key12, AudioBalanceLeft,
            AudioBalanceRight, AudioBassBoostDown, AudioBassBoostToggle, AudioBassBoostUp,
            AudioFaderFront, AudioFaderRear, AudioSurroundModeNext, AudioTrebleDown, AudioTrebleUp,
            AudioVolumeDown, AudioVolumeUp, AudioVolumeMute, MicrophoneToggle,
            MicrophoneVolumeDown, MicrophoneVolumeUp, MicrophoneVolumeMute, SpeechCorrectionList,
            SpeechInputToggle, LaunchApplication1, LaunchApplication2, LaunchCalendar,
            LaunchContacts, LaunchMail, LaunchMediaPlayer, LaunchMusicPlayer, LaunchPhone,
            LaunchScreenSaver, LaunchSpreadsheet, LaunchWebBrowser, LaunchWebCam,
            LaunchWordProcessor, BrowserBack, BrowserFavorites, BrowserForward, BrowserHome,
            BrowserRefresh, BrowserSearch, BrowserStop, AppSwitch, Call, Camera, CameraFocus,
            EndCall, GoBack, GoHome, HeadsetHook, LastNumberRedial, Notification, MannerMode,
            VoiceDial, TV, TV3DMode, TVAntennaCable, TVAudioDescription, TVAudioDescriptionMixDown,
            TVAudioDescriptionMixUp, TVContentsMenu, TVDataService, TVInput, TVInputComponent1,
            TVInputComponent2, TVInputComposite1, TVInputComposite2, TVInputHDMI1, TVInputHDMI2,
            TVInputHDMI3, TVInputHDMI4, TVInputVGA1, TVMediaContext, TVNetwork, TVNumberEntry,
            TVPower, TVRadioService, TVSatellite, TVSatelliteBS, TVSatelliteCS, TVSatelliteToggle,
            TVTerrestrialAnalog, TVTerrestrialDigital, TVTimer, AVRInput, AVRPower, ColorF0Red,
            ColorF1Green, ColorF2Yellow, ColorF3Blue, ColorF4Grey, ColorF5Brown,
            ClosedCaptionToggle, Dimmer, DisplaySwap, DVR, Exit, FavoriteClear0, FavoriteClear1,
            FavoriteClear2, FavoriteClear3, FavoriteRecall0, FavoriteRecall1, FavoriteRecall2,
            FavoriteRecall3, FavoriteStore0, FavoriteStore1, FavoriteStore2, FavoriteStore3, Guide,
            GuideNextDay, GuidePreviousDay, Info, InstantReplay, Link, ListProgram, LiveContent,
            Lock, MediaApps, MediaAudioTrack, MediaLast, MediaSkipBackward, MediaSkipForward,
            MediaStepBackward, MediaStepForward, MediaTopMenu, NavigateIn, NavigateNext,
            NavigateOut, NavigatePrevious, NextFavoriteChannel, NextUserProfile, OnDemand, Pairing,
            PinPDown, PinPMove, PinPToggle, PinPUp, PlaySpeedDown, PlaySpeedReset, PlaySpeedUp,
            RandomToggle, RcLowBattery, RecordSpeedNext, RfBypass, ScanChannelsToggle,
            ScreenModeNext, Settings, SplitScreenToggle, STBInput, STBPower, Subtitle, Teletext,
            VideoModeNext, Wink, ZoomToggle, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
            F13, F14, F15, F16, F17, F18, F19, F20, F21, F22, F23, F24, F25, F26, F27, F28, F29,
            F30, F31, F32, F33, F34, F35,
}

impl KeyCode {
    /// The position in [`KeyCode::ALL`]: the bit of the key in the keyboard's key sets.
    pub(crate) const fn index(self) -> usize {
        self as usize
    }

    /// A short label for menus and tooltips: the name without the `Key` and `Digit` prefixes
    /// (`"S"`, `"1"`, `"F5"`, `"ArrowUp"`). It names the key's position on a US layout; a
    /// layout-aware label needs the [`LogicalKey`] of a key event (DECISIONS #4).
    ///
    /// ```
    /// use pragma_input_core::KeyCode;
    ///
    /// assert_eq!(KeyCode::KeyS.label(), "S");
    /// assert_eq!(KeyCode::Digit1.label(), "1");
    /// assert_eq!(KeyCode::PageUp.label(), "PageUp");
    /// ```
    #[must_use]
    pub fn label(self) -> &'static str {
        let name = self.name();
        name.strip_prefix("Key")
            .or_else(|| name.strip_prefix("Digit"))
            .filter(|rest| rest.len() == 1)
            .unwrap_or(name)
    }

    /// The key a [`label`](Self::label) or a W3C [`name`](Self::name) names: `"S"` and `"s"`
    /// are `KeyS`, `"1"` is `Digit1`, `"KeyS"` and `"F5"` are themselves.
    ///
    /// ```
    /// use pragma_input_core::KeyCode;
    ///
    /// assert_eq!(KeyCode::from_label("s"), Some(KeyCode::KeyS));
    /// assert_eq!(KeyCode::from_label("7"), Some(KeyCode::Digit7));
    /// assert_eq!(KeyCode::from_label("Escape"), Some(KeyCode::Escape));
    /// assert_eq!(KeyCode::from_label("Esc"), None);
    /// ```
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        let mut chars = label.chars();
        if let (Some(c), None) = (chars.next(), chars.next()) {
            let upper = c.to_ascii_uppercase();
            if upper.is_ascii_uppercase() {
                return Self::ALL.iter().copied().find(|code| {
                    code.name()
                        .strip_prefix("Key")
                        .is_some_and(|rest| rest.len() == 1 && rest.starts_with(upper))
                });
            }
            if c.is_ascii_digit() {
                return Self::ALL.iter().copied().find(|code| {
                    code.name()
                        .strip_prefix("Digit")
                        .is_some_and(|rest| rest.len() == 1 && rest.starts_with(c))
                });
            }
        }
        Self::from_name(label)
    }
}

/// The key's position as the OS reported it: a [`KeyCode`], or a key outside the W3C set that
/// no binding can name.
///
/// ```
/// use pragma_input_core::{KeyCode, PhysicalKey};
///
/// assert_eq!(PhysicalKey::Code(KeyCode::KeyQ).code(), Some(KeyCode::KeyQ));
/// assert_eq!(PhysicalKey::Unidentified.code(), None);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PhysicalKey {
    /// A known key.
    Code(KeyCode),
    /// A key without a W3C code; it changes no keyboard state.
    Unidentified,
}

impl PhysicalKey {
    /// The key code, if the key has one.
    #[must_use]
    pub const fn code(self) -> Option<KeyCode> {
        match self {
            Self::Code(code) => Some(code),
            Self::Unidentified => None,
        }
    }
}

impl From<KeyCode> for PhysicalKey {
    fn from(code: KeyCode) -> Self {
        Self::Code(code)
    }
}

/// What the key means on the current layout: for display only, never for state or bindings
/// (DECISIONS #4); text comes from [`InputEvent::Text`](crate::InputEvent::Text).
///
/// ```
/// use pragma_input_core::{LogicalKey, NamedKey};
///
/// // `KeyQ` on an AZERTY layout.
/// let key = LogicalKey::Character("a".into());
/// assert_eq!(key.as_character(), Some("a"));
/// assert_eq!(LogicalKey::Named(NamedKey::Enter).as_character(), None);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum LogicalKey {
    /// A named key.
    Named(NamedKey),
    /// The character(s) the key produces on the layout, without modifiers applied.
    Character(String),
    /// A dead key (an accent waiting for the next key), with its character if known.
    Dead(Option<char>),
    /// Unknown.
    #[default]
    Unidentified,
}

impl LogicalKey {
    /// The character(s), for a [`LogicalKey::Character`].
    #[must_use]
    pub fn as_character(&self) -> Option<&str> {
        match self {
            Self::Character(text) => Some(text),
            _ => None,
        }
    }
}

/// Whether a key or a button went down or up.
///
/// ```
/// use pragma_input_core::ButtonState;
///
/// assert!(ButtonState::Pressed.is_pressed());
/// assert!(!ButtonState::Released.is_pressed());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ButtonState {
    /// Down.
    Pressed,
    /// Up.
    Released,
}

impl ButtonState {
    /// Whether the state is [`ButtonState::Pressed`].
    #[must_use]
    pub const fn is_pressed(self) -> bool {
        matches!(self, Self::Pressed)
    }
}

/// The held modifier keys, as a set (either side of the keyboard).
///
/// ```
/// use pragma_input_core::Modifiers;
///
/// let held = Modifiers::CONTROL | Modifiers::SHIFT;
/// assert!(held.control() && held.shift() && !held.alt());
/// assert!(held.contains(Modifiers::CONTROL));
/// assert_eq!(held.to_string(), "Ctrl+Shift");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub struct Modifiers(u8);

impl Modifiers {
    /// None held.
    pub const NONE: Self = Self(0);
    /// Either Shift.
    pub const SHIFT: Self = Self(1);
    /// Either Control.
    pub const CONTROL: Self = Self(1 << 1);
    /// Either Alt (Option).
    pub const ALT: Self = Self(1 << 2);
    /// Either Super (the Windows key, Command).
    pub const SUPER: Self = Self(1 << 3);

    /// The set of the given flags.
    #[must_use]
    pub const fn from_flags(shift: bool, control: bool, alt: bool, super_key: bool) -> Self {
        let mut bits = 0;
        if shift {
            bits |= Self::SHIFT.0;
        }
        if control {
            bits |= Self::CONTROL.0;
        }
        if alt {
            bits |= Self::ALT.0;
        }
        if super_key {
            bits |= Self::SUPER.0;
        }
        Self(bits)
    }

    /// Whether every modifier of `other` is held.
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether none is held.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Whether Shift is held.
    #[must_use]
    pub const fn shift(self) -> bool {
        self.contains(Self::SHIFT)
    }

    /// Whether Control is held.
    #[must_use]
    pub const fn control(self) -> bool {
        self.contains(Self::CONTROL)
    }

    /// Whether Alt is held.
    #[must_use]
    pub const fn alt(self) -> bool {
        self.contains(Self::ALT)
    }

    /// Whether Super is held.
    #[must_use]
    pub const fn super_key(self) -> bool {
        self.contains(Self::SUPER)
    }

    /// The modifiers as label and flag pairs, in display order.
    pub(crate) const LABELS: [(&'static str, Self); 4] = [
        ("Ctrl", Self::CONTROL),
        ("Alt", Self::ALT),
        ("Shift", Self::SHIFT),
        ("Super", Self::SUPER),
    ];
}

impl std::ops::BitOr for Modifiers {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for Modifiers {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// `Ctrl+Alt+Shift+Super` order, `+` between; empty for [`Modifiers::NONE`].
impl std::fmt::Display for Modifiers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut first = true;
        for (label, flag) in Self::LABELS {
            if self.contains(flag) {
                if !first {
                    f.write_str("+")?;
                }
                f.write_str(label)?;
                first = false;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_labels_round_trip() {
        for (i, code) in KeyCode::ALL.iter().enumerate() {
            assert_eq!(code.index(), i);
            assert_eq!(KeyCode::from_name(code.name()), Some(*code));
            assert_eq!(KeyCode::from_label(code.label()), Some(*code), "{code:?}");
        }
        for key in NamedKey::ALL {
            assert_eq!(NamedKey::from_name(key.name()), Some(*key));
        }
        assert_eq!(KeyCode::ALL.len(), 194);
        assert_eq!(NamedKey::ALL.len(), 306);
        assert_eq!(KeyCode::from_label(""), None);
        assert_eq!(KeyCode::from_label("é"), None);
        assert_eq!(KeyCode::Fn.label(), "Fn");
    }

    #[test]
    fn modifiers() {
        let all = Modifiers::from_flags(true, true, true, true);
        assert!(all.shift() && all.control() && all.alt() && all.super_key());
        let mut built = Modifiers::NONE;
        built |= Modifiers::SHIFT;
        built |= Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER;
        assert_eq!(all, built);
        assert!(Modifiers::NONE.is_empty() && !all.is_empty());
        assert_eq!(all.to_string(), "Ctrl+Alt+Shift+Super");
        assert_eq!(Modifiers::NONE.to_string(), "");
        assert!(!Modifiers::ALT.contains(Modifiers::ALT | Modifiers::SHIFT));
    }
}
