# Changelog

All notable changes to this project are documented here. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html). The CLI, the `--json` output (`schema_version`) and the crash database are the public interface.

## [Unreleased]

## [0.1.4](https://github.com/Jesse-11/boxdoc/compare/v0.1.3...v0.1.4) - 2026-12-04

### Added

- configure diagnosis thresholds ([#41](https://github.com/Jesse-11/boxdoc/pull/41))

### Fixed

- show crash times in the local time zone ([#42](https://github.com/Jesse-11/boxdoc/pull/42))
- *(tui)* scale memory sparklines to container limits ([#40](https://github.com/Jesse-11/boxdoc/pull/40))
- retain log tails for auto-remove containers ([#35](https://github.com/Jesse-11/boxdoc/pull/35))
- *(tui)* Pin version in TUI snapshots and run tests in CI ([#37](https://github.com/Jesse-11/boxdoc/pull/37))

## [0.1.3](https://github.com/Jesse-11/boxdoc/compare/v0.1.2...v0.1.3) - 2026-12-02

### Other

- add readme header emoji ([#34](https://github.com/Jesse-11/boxdoc/pull/34))
- tidy README header and badges ([#32](https://github.com/Jesse-11/boxdoc/pull/32))

## [0.1.2](https://github.com/Jesse-11/boxdoc/compare/v0.1.1...v0.1.2) - 2026-12-02

### Other

- demo gif ([#28](https://github.com/Jesse-11/boxdoc/pull/28))

## [0.1.1](https://github.com/Jesse-11/boxdoc/compare/v0.1.0...v0.1.1) - 2026-12-02

### Fixed

- exit quietly when stdout is closed early ([#19](https://github.com/Jesse-11/boxdoc/pull/19))
- re-check for late OOM evidence before classifying exit 137 ([#17](https://github.com/Jesse-11/boxdoc/pull/17))

## [0.1.0] - 2026-12-02

First release.

### Added

- `boxdoc`: TUI ranking containers by health, with plain-English findings (CPU throttling incl. bursty, memory near limit, OOM kills inside running containers, memory/IO pressure, failing healthchecks, missing limits).

- `boxdoc check [--json]`: one-shot diagnosis with exit codes 0/1/2/3 for scripts and CI.

- `boxdoc record`: crash recorder saving exit reason, the last minute of samples and the log tail; `boxdoc crashes` and `boxdoc report <id>`.

- systemd units for running the recorder as a service.