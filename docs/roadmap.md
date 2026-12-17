# pragma.component-input roadmap

The principle, as in the other components: **a vertical slice before breadth**. M1 is exactly
what the ecosystem's editor-first plan needs (pragma.engine `docs/roadmap.md`, stages E0–E1):
keyboard and mouse state for the sandbox's camera and the editor's shortcuts. Gamepads and action
maps come after.

Legend: ✅ done · 🚧 in progress · 📋 planned

| Milestone | Version | Essence | Status |
|---|---|---|---|
| M0 | 0.0.1 | Repository foundation and design | ✅ |
| M1 | 0.1.0 | **Editor slice**: keyboard and mouse state from events, the platform conversion, shortcuts | ✅ (the engine-side check pending) |
| M2 | 0.2.0 | Gamepads: the backend decision, hot plug, standard layout, rumble | 📋 |
| M3 | 0.3.0 | Action maps: typed actions, bindings as data, contexts, chords, deadzones, rebinding | 📋 |
| M4 | 0.4.0 | Hardening: replay suite, fuzzing of binding files, soak with hot plug, semver | 📋 |
| M5 | 1.0.0 | Stable API, publication | 📋 |

Requirements from other repositories: the runtime's integration (`pragma_engine_input` in
pragma.engine) needs M1 for the editor and M3 for games ("devices and action maps into
resources, recorded in `FrameInput`").

---

## M0 — Foundation and design

- [x] README, DECISIONS #1–#8, roadmap
- [x] Workspace and CI with the siblings' rules; crates `pragma_input_core` (events, state,
      layer 0) and the facade `pragma_input` (2); `pragma_input_actions` (layer 1, M3) and
      `pragma_input_gamepad` (layer 1, M2) have their layers reserved and are created at their
      milestones (DECISIONS #14); the platform bridge in `platform/` (DECISIONS #9)
- [x] Architecture document: the event model, frame semantics, the platform conversion
      ([architecture.md](architecture.md))

## M1 — Editor slice (0.1.0)

#### E4 pin review (2026-12-17)

Range `79c5581..HEAD` for this pin update. Pin both bridge dependencies to platform PR #4 (`bde02f6a6fa9acf5a3eca5f51aeaecc04c982e20`).
No public API change in this update. Windows bridge fmt, tests, Clippy, docs, strict audit, deny and MSRV 1.88 tests passed.
Linux and hosted CI pending. Recheck the revisions after upstream merges.

Stages E0–E1 of the editor-first plan; depends on pragma.component-platform M1 (its event types).

- [x] `InputEvent`: key (physical code, logical key, pressed, repeat), modifiers, mouse button,
      cursor position (per window), raw motion, wheel (lines and pixels), focus lost (all keys
      released)
- [x] `Input`: `begin_frame`, `apply`, per-frame state with the semantics of DECISIONS #5
- [x] `Keyboard`: `pressed`, `just_pressed`, `just_released`, modifiers, iteration over pressed
      keys
- [x] `Mouse`: position, motion, wheel, buttons with the same three queries
- [x] The platform conversion: `apply_platform_event` from `pragma_platform::PlatformEvent` —
      for now the crate `pragma_input_platform` in its own workspace, pinned to platform's M1 by
      git `rev`; it becomes the facade's `platform` feature when pragma.component-platform is
      published (DECISIONS #9)
- [x] Beyond the list: `repeated` per key, per-frame text for UI (DECISIONS #11, #12)
- [x] Shortcuts: `Shortcut` (modifiers + key) with `triggered`, for the editor's commands (the
      general action maps are M3)
- [x] Tests: state against a naive event-log oracle (proptest); press and release within one
      frame; focus loss releases everything; no allocation per event

**Done when:** pragma.engine's `sandbox` drives its fly camera and toggles through `Input`, and a
recorded event stream rebuilds the same state on replay. Status: the replay half is tested here (proptest, the scripted platform session); the
sandbox half is pragma.engine's integration.

## M2 — Gamepads (0.2.0)

- [ ] The backend decision (DECISIONS #6), recorded as a new decision
- [ ] Gamepads as events: connected and disconnected (hot plug), buttons, axes, triggers; the
      standard layout with a mapping database for known devices
- [ ] Rumble (dual motor), with a typed error for devices without it
- [ ] Per-gamepad state with the same three queries; stable gamepad ids across reconnects

## M3 — Action maps (0.3.0)

- [ ] Typed actions (button, axis 1D, axis 2D) declared by the game
- [ ] Bindings: keys, mouse buttons and axes, gamepad buttons and axes, composites (WASD as an
      axis 2D), chords and modifiers
- [ ] Contexts on a stack (gameplay, menu, editor) with consumption
- [ ] Deadzones and response curves; sensitivity
- [ ] Bindings as data: a versioned text format, defaults plus per-user overrides, conflict
      detection; rebinding at run time ("press a key")

## M4 — Hardening (0.4.0)

- [ ] Replay suite: recorded sessions rebuild identical action values
- [ ] Fuzzing of the binding file parser and of arbitrary event sequences
- [ ] Soak with gamepads connected and disconnected; `cargo semver-checks`; benchmarks

## M5 — 1.0.0

- [ ] API review; every public item documented with an example; publication

## Out of scope

Windows and the OS event loop (pragma.component-platform), UI focus, navigation and text editing
(pragma.component-ui), the game loop, networking of input, macOS, mobile and web
(DECISIONS #1). Touch and pen are a growth path after 1.0.
