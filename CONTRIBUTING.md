# Contributing

## Before a PR

```bash
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo doc --workspace --no-deps --all-features
cargo +1.88 test --workspace --all-features --all-targets
python tools/audit_workspace.py .
cargo deny check
```

With access to the private pragma.component-platform, the platform bridge too (DECISIONS #9):

```bash
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo fmt --all --manifest-path platform/Cargo.toml
cargo clippy --manifest-path platform/Cargo.toml --workspace --all-targets -- -D warnings
cargo test --manifest-path platform/Cargo.toml --workspace
cargo +1.88 test --manifest-path platform/Cargo.toml --workspace --all-targets
cargo deny --manifest-path platform/Cargo.toml --config deny.toml check
python tools/audit_workspace.py . --require-metadata --all-features
```

In CI that job runs only when the repository secret `PRAGMA_PLATFORM_TOKEN` (a fine-grained,
read-only "Contents" token for pragma.component-platform) is set.

## Module contract

A new crate or module is considered done when it has:

1. **A place in a layer**: an entry in `layers.toml`, dependencies only on lower layers.
2. **Typed errors**: `#[non_exhaustive]` enums with a stable `code()`; no
   `unwrap`/`expect`/`panic!`/indexing.
3. **Determinism**: state is a function of the events applied (DECISIONS #2): no clock, no OS
   query, no hash-map iteration order in results.
4. **Tests**: unit tests, the oracle and replay properties for state, the bridge's mapping of
   every platform value.
5. **Documentation**: `//!` in `lib.rs` and an example on every public type; `missing_docs` is
   clean.

## Moving the platform pin

Change the `rev` of both git dependencies in `platform/Cargo.toml`, run
`cargo update --manifest-path platform/Cargo.toml -p pragma_platform_core`, run the bridge's
checks above, and record the new commit in DECISIONS.md.

## `unsafe`

Forbidden everywhere (`#![forbid(unsafe_code)]`). A gamepad backend may need it (DECISIONS #6,
#8): a decision record first, then the crate in `unsafe_allowed` in `layers.toml`, every file in
`[unsafe_budget]`, every block with a `// SAFETY:` comment.

## Dependencies

- Pure Rust only (`deny.toml`). Before adding one, run `cargo tree -e build -i cc` and the audit.
- The version goes only into `[workspace.dependencies]`; in the crate, `{ workspace = true }`.
- A new dependency or an exception to the rules means a row in `DECISIONS.md`.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/): `feat(core): ...`,
`fix(platform): ...`, `docs: ...`, `ci: ...`, `test(core): ...`. A breaking change is
`feat(core)!: ...` plus an entry in `CHANGELOG.md`.
