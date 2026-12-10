## What and why

<!-- Briefly: what changes and which roadmap milestone / task it closes. -->

## Checklist

- [ ] `cargo fmt`, `clippy -D warnings`, `cargo test` pass locally
- [ ] `python tools/audit_workspace.py .` is clean
- [ ] With platform access: the `platform/` workspace's checks pass (CONTRIBUTING)
- [ ] New public items are documented, with a doctest example
- [ ] Tests: state against the oracle, replay, the platform mapping where it changes
- [ ] No `unsafe` outside crates listed in `unsafe_allowed` (`layers.toml`)
- [ ] A new dependency or exception is recorded in `DECISIONS.md`
- [ ] `CHANGELOG.md` is updated (for notable changes)
