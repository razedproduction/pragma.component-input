# pragma.component-input architecture

The input layer turns events into per-frame device state. It owns no window, no loop and no
clock: the host (pragma.engine's `pragma_engine_input`) feeds it events once per frame.

## Crates

```
platform/ workspace                     main workspace
pragma_input_platform (L1) ──────────┐  pragma_input (L2)        facade, prelude
  pragma_platform_core (git, rev)    └► pragma_input_core (L0)  events, keys, state, shortcuts
                                        pragma_input_gamepad (L1, M2), pragma_input_actions (L1, M3)
```

The bridge has its own workspace because Cargo resolves every git dependency of a workspace,
optional ones included; pragma.component-platform is private and unpublished (DECISIONS #9).

## The event model (DECISIONS #2, #3, #10)

`InputEvent` is plain data: `Key` (`KeyInput`: physical key, logical key, state, repeat),
`ModifiersChanged`, `Text`, `MouseButton`, `CursorMoved` (per window, physical pixels),
`CursorLeft`, `MouseMotion` (raw), `Wheel` (lines or pixels), `FocusLost`. Keys are W3C
`KeyboardEvent.code` values (`KeyCode`); logical keys (`KeyboardEvent.key`) are for display only;
text arrives as text, never from key codes (DECISIONS #4).

## Frame semantics (DECISIONS #5, #11)

```text
begin_frame()  → just_pressed, just_released, repeated, motion, wheel, text := empty
apply(event)*  → per event, in order
queries        → pressed / just_pressed / just_released / repeated, modifiers, cursor, motion, wheel, text
```

| Event in a frame | `pressed` | `just_pressed` | `just_released` | `repeated` |
|---|---|---|---|---|
| press of a free key | set | set | – | – |
| press of a held key | – | – | – | – |
| repeat | set | – | – | set |
| release of a held key | cleared | – | set | – |
| release of a free key | – | – | – | – |
| focus lost | all cleared | – | every held key | – |

A press and release in one frame reports both edges. Modifiers are the OS's last report and are
cleared on focus loss. Non-finite numbers are ignored; sums saturate. State lives in bitsets:
applying an event allocates nothing (the text buffer grows once).

The state is a pure function of the event stream: replaying recorded `InputEvent`s frame by
frame rebuilds an equal `Input` (`Input: PartialEq`), tested with `proptest` against a naive
event-log oracle.

## The platform conversion (DECISIONS #9, #10)

`pragma_input_platform::convert(&PlatformEvent) -> Option<InputEvent>` (allocates for text and
character keys; for recording) and `PlatformInput::apply_platform_event` (no allocation; the
logical key, unused by the state, is not copied). Keys map by their shared W3C names. Focus gained,
cursor entered, resize, close, scale factor, minimize, occlusion and wake-ups are not input.

## Shortcuts (DECISIONS #13)

`Shortcut` = exact modifiers + a physical key, triggered on the press (optionally on repeats),
written `Ctrl+Shift+S`. Chords, contexts, rebinding and binding files are action maps (M3).
