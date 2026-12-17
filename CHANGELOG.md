# Changelog

The format is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versioning is [SemVer](https://semver.org/).

## [Unreleased]

### Changed

- Pin both bridge dependencies to platform PR #4 (`bde02f6a6fa9acf5a3eca5f51aeaecc04c982e20`).

## [0.1.0] - 2026-12-10

The editor slice (M1, DECISIONS #9–#14).

### Added

- `pragma_input_core`: `InputEvent` (key with physical and logical key and repeat, modifiers,
  text, mouse button, cursor moved and left per window, raw motion, wheel in lines and pixels,
  focus lost); W3C `KeyCode` and `NamedKey`, `PhysicalKey`, `LogicalKey`, `Modifiers`,
  `MouseButton`, `WindowId`; `Input` with `begin_frame`, `apply`, `apply_text`, `release_all`;
  `Keyboard` (`pressed`, `just_pressed`, `just_released`, `repeated`, modifiers, key iterators)
  and `Mouse` (buttons with the same queries, cursor, motion, wheel); per-frame text;
  `Shortcut` with `triggered`, `on_repeat`, `Display`/`FromStr` and `ParseShortcutError`.
- `pragma_input`: the facade and a `prelude`.
- `pragma_input_platform` (the `platform/` workspace): `convert`, `convert_all`, the key,
  button, modifier and scroll mappings, and `PlatformInput::apply_platform_event(s)`, against
  pragma.component-platform pinned by git `rev`.
- Tests: the state against a naive event-log oracle and replay determinism (proptest), no
  allocation per event, a scripted pragma_platform session, every platform key mapping.
- `docs/architecture.md`; CI job for the platform bridge (no token: the siblings are public,
  DECISIONS #15); the audit script checks `extra_workspaces`.

## [0.0.1] - 2026-12-10

The foundation (M0).

### Added

- README, DECISIONS #1–#8, the roadmap.
- The workspace: edition 2024, the pinned toolchain 1.99.0, MSRV 1.88, strict lints (no panics,
  `unwrap`, `expect` or indexing; `unsafe` forbidden); `deny.toml`, `layers.toml` and
  `tools/audit_workspace.py` from the sibling repositories.
- CI on Windows and Linux: fmt, clippy, test, doc, MSRV, cargo-deny, the purity and layers audit;
  Dependabot for GitHub Actions; issue and PR templates; CONTRIBUTING.

[Unreleased]: https://github.com/razedproduction/pragma.component-input/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/razedproduction/pragma.component-input/compare/v0.0.1...v0.1.0
[0.0.1]: https://github.com/razedproduction/pragma.component-input/releases/tag/v0.0.1
