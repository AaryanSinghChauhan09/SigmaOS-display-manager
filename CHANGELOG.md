# Changelog

## [Unreleased]

### Added
- Tracing instrumentation with SIGMAOS_LOG environment variable support
- Comprehensive debug and info logging for session lifecycle events
- Support for SIGMAOS_SYSTEMCTL environment override for testability
- Hardened CI workflow with separate fmt, clippy, build, test, and audit jobs
- Pinned GitHub Action SHAs for reproducible builds
- Cargo build and test caching in CI

### Changed
- Upgraded component maturity from alpha to beta
- Updated cross_references in COMPONENT.toml with consumed_by and consumes fields
- Enhanced wiki documentation with specific Wayland/X11 integration details
- Improved CI workflow with environment variable initialization

### Fixed
- Ensured #![forbid(unsafe_code)] is properly declared at crate root

## [0.1.0] - 2026-12-02

### Added
- Initial SigmaOS SigmaOS-display-manager component
