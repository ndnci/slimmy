## What changes

<!-- What users will see, and why. Link the issue if there is one. -->

## How it was tested

<!-- Commands run, platforms and filesystems tried. Say what you could not test. -->

## Checklist

- [ ] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass
- [ ] New user-facing text is in every locale file (`cargo test -p slimmy-i18n`)
- [ ] Nothing here can delete, move or expose user data without verification and an explicit decision
- [ ] Store format, protocol, configuration or rule format changes have an ADR and a CHANGELOG entry
- [ ] Documentation updated when behaviour changed
