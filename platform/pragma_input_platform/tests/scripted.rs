//! A scripted pragma_platform session driven into `Input` (roadmap M1: the platform feature),
//! the two conversion paths agreeing, and no allocation per event on the direct path.

use std::time::Duration;

use pragma_input_core::{Input, KeyCode as Key, MouseButton as Button};
use pragma_input_platform::{PlatformInput, convert, convert_all};
use pragma_platform_core::{
    ButtonState, KeyCode, KeyEvent, LogicalKey, Modifiers, MouseButton, NamedKey, PhysicalKey,
    PhysicalPosition, PlatformBackend, PlatformEvent, ScrollDelta, WindowConfig,
};
use pragma_platform_test::ScriptedPlatform;

fn key(code: KeyCode, text: &str, state: ButtonState) -> KeyEvent {
    KeyEvent::new(
        PhysicalKey::Code(code),
        LogicalKey::Character(text.into()),
        state,
    )
}

#[test]
fn scripted_session_drives_the_state() -> Result<(), Box<dyn std::error::Error>> {
    let mut platform = ScriptedPlatform::new();
    let window = platform.create_window(&WindowConfig::new("input"))?;
    let mut input = Input::new();
    let mut recorded = Vec::new();

    platform.set_focus(window, true)?;
    // Frame 1: W held, Ctrl+S, a click, motion, a wheel notch, text.
    platform.key(window, key(KeyCode::KeyW, "w", ButtonState::Pressed))?;
    platform.modifiers(window, Modifiers::CONTROL)?;
    platform.key(window, key(KeyCode::KeyS, "s", ButtonState::Pressed))?;
    platform.key(window, key(KeyCode::KeyS, "s", ButtonState::Released))?;
    platform.modifiers(window, Modifiers::NONE)?;
    platform.mouse_button(window, MouseButton::Left, ButtonState::Pressed)?;
    platform.cursor_moved(window, PhysicalPosition::new(10.0, 20.0))?;
    platform.raw_mouse_motion(2.0, -1.0);
    platform.raw_mouse_motion(1.0, 0.0);
    platform.wheel(window, ScrollDelta::Lines { x: 0.0, y: 1.0 })?;
    platform.text(window, "w")?;
    let events = platform.pump(Duration::ZERO)?;
    recorded.push(convert_all(&events));
    input.begin_frame();
    input.apply_platform_events(&events);

    let keyboard = input.keyboard();
    assert!(keyboard.pressed(Key::KeyW) && keyboard.just_pressed(Key::KeyW));
    assert!(keyboard.just_pressed(Key::KeyS) && keyboard.just_released(Key::KeyS));
    let mouse = input.mouse();
    assert!(mouse.just_pressed(Button::Left));
    assert_eq!((mouse.motion().x, mouse.motion().y), (3.0, -1.0));
    assert_eq!(mouse.wheel().lines.y, 1.0);
    assert_eq!(mouse.cursor().map(|c| (c.x, c.y)), Some((10.0, 20.0)));
    assert_eq!(input.text(), "w");

    // Frame 2: the window loses the focus while W and the button are held.
    platform.advance(Duration::from_millis(16));
    platform.set_focus(window, false)?;
    let events = platform.pump(Duration::ZERO)?;
    recorded.push(convert_all(&events));
    input.begin_frame();
    input.apply_platform_events(&events);
    assert!(!input.keyboard().any_pressed());
    assert!(input.keyboard().just_released(Key::KeyW));
    assert!(input.mouse().just_released(Button::Left));

    // Replaying the recorded input events rebuilds the same state.
    let mut replayed = Input::new();
    for frame in &recorded {
        replayed.begin_frame();
        for event in frame {
            replayed.apply(event);
        }
    }
    assert_eq!(replayed, input);
    Ok(())
}

fn sample(window: pragma_platform_core::WindowId) -> Vec<PlatformEvent> {
    let mut events = vec![
        PlatformEvent::Key {
            window,
            event: key(KeyCode::KeyA, "a", ButtonState::Pressed),
        },
        PlatformEvent::Key {
            window,
            event: key(KeyCode::KeyA, "a", ButtonState::Pressed).with_repeat(true),
        },
        PlatformEvent::Key {
            window,
            event: KeyEvent::new(
                PhysicalKey::Code(KeyCode::Enter),
                LogicalKey::Named(NamedKey::Enter),
                ButtonState::Pressed,
            ),
        },
        PlatformEvent::ModifiersChanged {
            window,
            modifiers: Modifiers::SHIFT,
        },
        PlatformEvent::TextInput {
            window,
            text: "aa".into(),
        },
        PlatformEvent::MouseButton {
            window,
            button: MouseButton::Other(9),
            state: ButtonState::Pressed,
        },
        PlatformEvent::CursorEntered { window },
        PlatformEvent::CursorMoved {
            window,
            position: PhysicalPosition::new(1.0, 2.0),
        },
        PlatformEvent::MouseWheel {
            window,
            delta: ScrollDelta::Pixels { x: 3.0, y: 4.0 },
        },
        PlatformEvent::RawMouseMotion { dx: 1.0, dy: 1.0 },
        PlatformEvent::Focused {
            window,
            focused: true,
        },
        PlatformEvent::CursorLeft { window },
        PlatformEvent::WakeRequested,
        PlatformEvent::CloseRequested { window },
    ];
    events.push(PlatformEvent::Focused {
        window,
        focused: false,
    });
    events
}

#[test]
fn direct_path_matches_the_conversion() {
    let window = pragma_platform_core::WindowId::from_raw(1);
    let events = sample(window);
    let mut direct = Input::new();
    let mut converted = Input::new();
    direct.begin_frame();
    converted.begin_frame();
    for (i, event) in events.iter().enumerate() {
        direct.apply_platform_event(event);
        if let Some(input_event) = convert(event) {
            converted.apply(&input_event);
        }
        assert_eq!(direct, converted, "after event {i}: {event:?}");
    }
    assert_eq!(
        convert_all(&{
            let mut batch = pragma_platform_core::PlatformEvents::new();
            for event in &events {
                batch.push(pragma_platform_core::Timestamp::ZERO, event.clone());
            }
            batch
        })
        .len(),
        11
    );
}

#[test]
fn direct_path_does_not_allocate() {
    let window = pragma_platform_core::WindowId::from_raw(1);
    let events = sample(window);
    let mut input = Input::new();
    input.begin_frame();
    for event in &events {
        input.apply_platform_event(event);
    }
    let info = allocation_counter::measure(|| {
        for _ in 0..10 {
            input.begin_frame();
            for event in &events {
                input.apply_platform_event(event);
            }
        }
    });
    assert_eq!(info.count_total, 0);
}
