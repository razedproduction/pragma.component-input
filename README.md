# pragma.component-input

**pragma.component-input** is the pure-Rust input layer of the pragma ecosystem: keyboard,
mouse, gamepads and action maps, built from events as data so that input can be recorded,
replayed and tested without a device — for Windows and Linux.

It reads raw events (from pragma.component-platform for keyboard and mouse, from its own backends
for gamepads) and turns them into per-frame state and actions. It opens no windows and runs no
loop: the engine feeds it events once per frame.

## Status

**0.0.1: design (M0).** The first milestone is the editor slice of the ecosystem's editor-first
plan (pragma.engine `docs/roadmap.md`, stage E0): keyboard and mouse state. See the
[roadmap](docs/roadmap.md).

## Place in the stack

```
pragma.engine          pragma_engine_input: events from FrameInput → input resources
pragma_input           <- this repository: device state, gamepads, action maps
pragma_platform        keyboard and mouse events as data (feature `platform`)
```

## A sketch (M1)

```rust
use pragma_input::{Input, KeyCode, MouseButton};

let mut input = Input::default();
input.begin_frame();                       // "just pressed" flags reset
for event in platform_events.iter() {
    input.apply_platform_event(event);     // feature `platform`
}
if input.keyboard().just_pressed(KeyCode::KeyF) { /* focus the selection */ }
let delta = input.mouse().motion();        // raw motion for the fly camera
```

## Design

- [Roadmap](docs/roadmap.md)
- [Decision log](DECISIONS.md)

## Reliability

The ecosystem's rules: pure Rust (no C/C++ compiled into the tree), no panics in the library,
typed `#[non_exhaustive]` errors, determinism (the same events give the same state), CI on
Windows and Linux.

## License

[MIT](LICENSE) © 2026 razed
