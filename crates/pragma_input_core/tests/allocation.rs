//! No allocation per event (roadmap M1): after the first frames have grown the text buffer,
//! applying events and reading the state allocates nothing. `allocation-counter` installs a
//! counting global allocator in this test binary.

use pragma_input_core::{
    ButtonState, Input, InputEvent, KeyCode, KeyInput, Modifiers, MouseButton, ScrollDelta,
    Shortcut, WindowId,
};

fn frame(window: WindowId) -> Vec<InputEvent> {
    let mut events = Vec::new();
    for code in KeyCode::ALL {
        events.push(InputEvent::Key {
            window,
            input: KeyInput::pressed(*code),
        });
        events.push(InputEvent::Key {
            window,
            input: KeyInput::pressed(*code).with_repeat(true),
        });
    }
    events.extend([
        InputEvent::ModifiersChanged {
            window,
            modifiers: Modifiers::CONTROL,
        },
        InputEvent::Text {
            window,
            text: "typed text".into(),
        },
        InputEvent::MouseButton {
            window,
            button: MouseButton::Left,
            state: ButtonState::Pressed,
        },
        InputEvent::MouseButton {
            window,
            button: MouseButton::Other(100),
            state: ButtonState::Pressed,
        },
        InputEvent::CursorMoved {
            window,
            x: 1.0,
            y: 2.0,
        },
        InputEvent::MouseMotion { dx: 1.0, dy: 1.0 },
        InputEvent::Wheel {
            window,
            delta: ScrollDelta::Pixels { x: 0.0, y: 4.0 },
        },
        InputEvent::CursorLeft { window },
        InputEvent::FocusLost { window },
    ]);
    for code in KeyCode::ALL {
        events.push(InputEvent::Key {
            window,
            input: KeyInput::released(*code),
        });
    }
    events
}

#[test]
fn applying_events_does_not_allocate() {
    let window = WindowId::from_raw(1);
    let events = frame(window);
    let save = Shortcut::new(Modifiers::CONTROL, KeyCode::KeyS);
    let mut input = Input::new();
    let mut seen = 0_usize;
    let mut run = |input: &mut Input, frames: usize| {
        for _ in 0..frames {
            input.begin_frame();
            for event in &events {
                input.apply(event);
                input.apply_text("x");
            }
            seen += input.keyboard().pressed_keys().count();
            seen += input.keyboard().just_released_keys().count();
            seen += input.mouse().pressed_buttons().count();
            seen += usize::from(save.triggered(input.keyboard()));
        }
    };
    // Warm-up: the frame's text buffer reaches its size once.
    run(&mut input, 1);
    let info = allocation_counter::measure(|| run(&mut input, 10));
    assert_eq!(info.count_total, 0, "{} allocations", info.count_total);
    // Without new text, nothing at all.
    let info = allocation_counter::measure(|| {
        for _ in 0..10 {
            input.begin_frame();
            for event in &events {
                input.apply(event);
            }
        }
    });
    assert_eq!(info.count_total, 0);
    assert!(seen > 0);
}
