# Changelog

All notable changes to this project are recorded here. The format is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project will follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html) from its first release.

## [Unreleased]

### Added

- Rectangle types (`Item`, `Clearance`, `Placement`, `Packing`) and errors that say which argument or item is wrong.
- `shelf_rectangles`: row-by-row placement of rectangles on a strip, tallest first.
- `pack_rectangles`: a deterministic search for a short strip, bounded by rounds, by time, or by both (`PackOptions`), never longer than the shelf placement.
