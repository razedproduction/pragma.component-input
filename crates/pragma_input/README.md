# pragma_input

The facade of [pragma.component-input](https://github.com/razedproduction/pragma.component-input),
the pure-Rust input layer of the pragma engine: `InputEvent`s in, per-frame keyboard and mouse
state out, editor `Shortcut`s. Deterministic: a recorded event stream replays to the same state.

pragma_platform's events are converted by `pragma_input_platform` (see the repository's
`platform/` workspace and DECISIONS #9). License: MIT.
