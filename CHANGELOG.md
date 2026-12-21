# Changelog

## Unreleased

### Added

- Add serde persistence, adoption CLI, and fix stage mapping (2026-12-07, `ce31e4e`)

### Fixed

- duration_since(UNIX_EPOCH).unwrap() -> unwrap_or_default (pre-epoch clock safety) (2026-12-08, `b2df527`)

### Changed

- clippy fixes (derivable Default, sort_by_key, useless vec) (2026-12-07, `63cddbd`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `543fa5d`)
