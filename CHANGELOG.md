# Changelog

All notable changes to this project are recorded here. The format is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) from its first release.

## [Unreleased]

## [0.1.0] - 2026-12-31

First release: rectangles on a strip of fixed width. The minimum Rust version is 1.88.

### Added

- `pack_rectangles`: a deterministic search for a short strip, bounded by rounds, by time, or by both (`PackOptions`), never longer than the shelf placement.
- `shelf_rectangles`: row-by-row placement of rectangles on a strip, tallest first.
- Rectangle types (`Item`, `Clearance`, `Placement`, `Packing`), and errors that say which argument or item is wrong (`PackError`, `InvalidInput`).

[Unreleased]: https://github.com/yasuomaidana/stripnest/compare/v0.1.0...main
[0.1.0]: https://github.com/yasuomaidana/stripnest/releases/tag/v0.1.0
