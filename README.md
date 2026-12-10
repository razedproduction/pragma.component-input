# pragma.component-input

**pragma.component-input** is the pure-Rust input layer of the pragma ecosystem: keyboard,
mouse, gamepads and action maps, built from events as data so that input can be recorded,
replayed and tested without a device — for Windows and Linux.

It reads raw events (from pragma.component-platform for keyboard and mouse, from its own backends
for gamepads) and turns them into per-frame state and actions. It opens no windows and runs no
loop: the engine feeds it events once per frame.

## Status

**0.1.0: the editor slice (M1).** Keyboard and mouse state from events (`pressed`,
`just_pressed`, `just_released`, `repeated`, modifiers, cursor, raw motion, wheel), per-frame
text for UI, editor shortcuts, and the conversion from pragma_platform's events. Gamepads (M2)
and action maps (M3) are next. See the [roadmap](docs/roadmap.md).

## Place in the stack

```
pragma.engine          pragma_engine_input: events from FrameInput → input resources
pragma_input           <- this repository: device state, gamepads, action maps
pragma_input_platform  <- this repository (platform/): pragma_platform events into input
pragma_platform        keyboard and mouse events as data
```

## Usage (M1)

```rust
use pragma_input::{Input, KeyCode, Shortcut};
use pragma_input_platform::PlatformInput;  // apply_platform_event

let save: Shortcut = "Ctrl+S".parse()?;
let mut input = Input::default();
input.begin_frame();                       // "just" flags, motion, wheel and text reset
input.apply_platform_events(&platform_events);
if input.keyboard().just_pressed(KeyCode::KeyF) { /* focus the selection */ }
if save.triggered(input.keyboard()) { /* save */ }
let delta = input.mouse().motion();        // raw motion for the fly camera
```

Tests and replays build `InputEvent`s by hand and call `input.apply(&event)`.

### The platform bridge

pragma.component-platform is a private, unpublished repository, so `pragma_input_platform`
lives in its own workspace, `platform/`, with a git dependency pinned by commit; the main
workspace builds without access to it (DECISIONS #9). CI builds the bridge only when the
repository secret `PRAGMA_PLATFORM_TOKEN` (a read-only token for pragma.component-platform) is
set. Locally, with access through git: `CARGO_NET_GIT_FETCH_WITH_CLI=true cargo test
--manifest-path platform/Cargo.toml`.

## Design

- [Architecture](docs/architecture.md)
- [Roadmap](docs/roadmap.md)
- [Decision log](DECISIONS.md)

## Reliability

The ecosystem's rules: pure Rust (no C/C++ compiled into the tree), no panics in the library,
typed `#[non_exhaustive]` errors, determinism (the same events give the same state), CI on
Windows and Linux.

## License

[MIT](LICENSE) © 2026 razed
