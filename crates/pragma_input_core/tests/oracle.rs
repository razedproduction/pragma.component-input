//! The state against a naive oracle that replays the whole event log for every query
//! (roadmap M1: "state against a naive event-log oracle"), and replay determinism.

use pragma_input_core::{
    ButtonState, Delta, Input, InputEvent, KeyCode, KeyInput, Modifiers, MouseButton, ScrollDelta,
    WindowId,
};
use proptest::prelude::*;

const W: WindowId = WindowId::from_raw(1);
const KEYS: [KeyCode; 4] = [
    KeyCode::KeyW,
    KeyCode::KeyA,
    KeyCode::ShiftLeft,
    KeyCode::F1,
];
const BUTTONS: [MouseButton; 3] = [MouseButton::Left, MouseButton::Right, MouseButton::Other(9)];

#[derive(Debug, Clone)]
enum Op {
    Key(usize, ButtonState, bool),
    Button(usize, ButtonState),
    Motion(i8, i8),
    Wheel(i8),
    Modifiers(bool),
    Text(char),
    FocusLost,
}

fn op() -> impl Strategy<Value = Op> {
    let state = prop_oneof![Just(ButtonState::Pressed), Just(ButtonState::Released)];
    prop_oneof![
        4 => (0..KEYS.len(), state.clone(), any::<bool>()).prop_map(|(k, s, r)| Op::Key(k, s, r)),
        3 => (0..BUTTONS.len(), state).prop_map(|(b, s)| Op::Button(b, s)),
        1 => (any::<i8>(), any::<i8>()).prop_map(|(x, y)| Op::Motion(x, y)),
        1 => any::<i8>().prop_map(Op::Wheel),
        1 => any::<bool>().prop_map(Op::Modifiers),
        1 => proptest::char::range('a', 'z').prop_map(Op::Text),
        1 => Just(Op::FocusLost),
    ]
}

fn event(op: &Op) -> InputEvent {
    match *op {
        Op::Key(k, state, repeat) => {
            let code = KEYS.get(k).copied().unwrap_or(KeyCode::KeyW);
            let input = match state {
                ButtonState::Pressed => KeyInput::pressed(code).with_repeat(repeat),
                ButtonState::Released => KeyInput::released(code),
            };
            InputEvent::Key { window: W, input }
        }
        Op::Button(b, state) => InputEvent::MouseButton {
            window: W,
            button: BUTTONS.get(b).copied().unwrap_or(MouseButton::Left),
            state,
        },
        Op::Motion(x, y) => InputEvent::MouseMotion {
            dx: f64::from(x),
            dy: f64::from(y),
        },
        Op::Wheel(y) => InputEvent::Wheel {
            window: W,
            delta: ScrollDelta::Lines {
                x: 0.0,
                y: f64::from(y),
            },
        },
        Op::Modifiers(shift) => InputEvent::ModifiersChanged {
            window: W,
            modifiers: if shift {
                Modifiers::SHIFT
            } else {
                Modifiers::NONE
            },
        },
        Op::Text(c) => InputEvent::Text {
            window: W,
            text: c.to_string(),
        },
        Op::FocusLost => InputEvent::FocusLost { window: W },
    }
}

/// What one event does to "held" for a key (`None`: nothing).
fn key_effect(op: &Op, k: usize) -> Option<bool> {
    match op {
        Op::Key(i, ButtonState::Pressed, _) if *i == k => Some(true),
        Op::Key(i, ButtonState::Released, _) if *i == k => Some(false),
        Op::FocusLost => Some(false),
        _ => None,
    }
}

fn button_effect(op: &Op, b: usize) -> Option<bool> {
    match op {
        Op::Button(i, s) if *i == b => Some(s.is_pressed()),
        Op::FocusLost => Some(false),
        _ => None,
    }
}

/// Held after the first `n` events of the log.
fn held(log: &[Op], n: usize, effect: impl Fn(&Op) -> Option<bool>) -> bool {
    log.iter()
        .take(n)
        .fold(false, |held, op| effect(op).unwrap_or(held))
}

/// Whether an event of the frame `[start, end)` changed "held" from `from` to `!from`, counting
/// only fresh presses (not repeats) as presses.
fn edge(
    log: &[Op],
    start: usize,
    end: usize,
    to: bool,
    effect: impl Fn(&Op) -> Option<bool> + Copy,
) -> bool {
    (start..end).any(|i| {
        let op = log.get(i);
        let fresh = !matches!(op, Some(Op::Key(_, ButtonState::Pressed, true)));
        op.and_then(effect) == Some(to) && held(log, i, effect) != to && (fresh || !to)
    })
}

fn check(input: &Input, log: &[Op], start: usize) {
    let end = log.len();
    let frame = log.get(start..).unwrap_or_default();
    for (k, code) in KEYS.iter().enumerate() {
        let effect = |op: &Op| key_effect(op, k);
        let keyboard = input.keyboard();
        assert_eq!(keyboard.pressed(*code), held(log, end, effect), "{code:?}");
        assert_eq!(
            keyboard.just_pressed(*code),
            edge(log, start, end, true, effect)
        );
        assert_eq!(
            keyboard.just_released(*code),
            edge(log, start, end, false, effect)
        );
        let repeated = frame
            .iter()
            .any(|op| matches!(op, Op::Key(i, ButtonState::Pressed, true) if *i == k));
        assert_eq!(keyboard.repeated(*code), repeated);
    }
    for (b, button) in BUTTONS.iter().enumerate() {
        let effect = |op: &Op| button_effect(op, b);
        let mouse = input.mouse();
        assert_eq!(mouse.pressed(*button), held(log, end, effect));
        assert_eq!(
            mouse.just_pressed(*button),
            edge(log, start, end, true, effect)
        );
        assert_eq!(
            mouse.just_released(*button),
            edge(log, start, end, false, effect)
        );
    }
    let motion = frame.iter().fold(Delta::ZERO, |d, op| match op {
        Op::Motion(x, y) => Delta::new(d.x + f64::from(*x), d.y + f64::from(*y)),
        _ => d,
    });
    assert_eq!(input.mouse().motion(), motion);
    let wheel: f64 = frame
        .iter()
        .map(|op| {
            if let Op::Wheel(y) = op {
                f64::from(*y)
            } else {
                0.0
            }
        })
        .sum();
    assert_eq!(input.mouse().wheel().lines.y, wheel);
    let modifiers = log.iter().fold(Modifiers::NONE, |m, op| match op {
        Op::Modifiers(true) => Modifiers::SHIFT,
        Op::Modifiers(false) | Op::FocusLost => Modifiers::NONE,
        _ => m,
    });
    assert_eq!(input.keyboard().modifiers(), modifiers);
    let text: String = frame
        .iter()
        .filter_map(|op| if let Op::Text(c) = op { Some(*c) } else { None })
        .collect();
    assert_eq!(input.text(), text);
}

fn run(frames: &[Vec<Op>]) -> Input {
    let mut input = Input::new();
    for frame in frames {
        input.begin_frame();
        for op in frame {
            input.apply(&event(op));
        }
    }
    input
}

proptest! {
    #[test]
    fn state_matches_the_oracle(frames in prop::collection::vec(prop::collection::vec(op(), 0..12), 1..12)) {
        let mut input = Input::new();
        let mut log = Vec::new();
        for frame in &frames {
            input.begin_frame();
            let start = log.len();
            for op in frame {
                input.apply(&event(op));
                log.push(op.clone());
            }
            check(&input, &log, start);
        }
    }

    #[test]
    fn replay_rebuilds_the_same_state(frames in prop::collection::vec(prop::collection::vec(op(), 0..12), 1..8)) {
        // A recorded stream (the events, cloned as a recorder would store them) gives the
        // same state on replay, frame by frame.
        let recorded: Vec<Vec<InputEvent>> =
            frames.iter().map(|f| f.iter().map(event).collect()).collect();
        let mut live = Input::new();
        let mut replayed = Input::new();
        for (ops, events) in frames.iter().zip(&recorded) {
            live.begin_frame();
            replayed.begin_frame();
            for op in ops {
                live.apply(&event(op));
            }
            for event in events {
                replayed.apply(event);
            }
            prop_assert_eq!(&live, &replayed);
        }
        prop_assert_eq!(run(&frames), replayed);
    }
}
