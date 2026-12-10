# pragma_input_platform

Converts [pragma_platform](https://github.com/razedproduction/pragma.component-platform) events
into `pragma_input_core::InputEvent`s and adds `Input::apply_platform_event` (the
`PlatformInput` trait), so the engine forwards platform events to input in one line.

It lives in its own workspace (`platform/`) while pragma.component-platform is a private, unpublished
git dependency (DECISIONS #9). License: MIT.
