# Changelog

All notable changes to this project are recorded here. The format is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) from its first release.

## [Unreleased]

### Added

- `pack_polygons` nests simple outlines at 0° or an optional 90° turn. A
  bounding-box fallback limits strip length for the same completed rounds.
  Density uses the area of the supplied outlines.
- `PolygonItem::place_path` moves artwork anchors and knife paths together.
  `rectangular_mask` reserves a margin around rectangular artwork.
- The optional `print` feature accepts decoded, straight-alpha RGBA8 pictures
  at a common pixel pitch. It copies visible samples at 1:1 into a lossless
  PNG and can add four registration squares and a separate SVG cutting file.
- `PrintFiles::ink_density_ppm` measures nontransparent artwork coverage over
  the full sheet, excluding registration marks and margins from the numerator.
- `validate_polygon_layout` checks external placements on the integer grid.
  `print::render_with` renders one validated plan into both outputs.
- A separately built Rust 1.101 adapter adds cold and warm starts for Sparrow
  with jagua-rs. Timed results require saved placements for exact replay.

### Limitations

- Automatic outlines use up to 16 horizontal bands and a square pixel margin.
  They can bridge gaps and fill holes. Exact distance-based cuts, input file
  decoding and color profile handling are [planned work](docs/tickets/README.md).

## [0.1.0] - 2026-12-31

First release: rectangles on a strip of fixed width. The minimum Rust version is 1.88.

### Added

- `pack_rectangles`: a deterministic search for a short strip, bounded by rounds, by time, or by both (`PackOptions`), never longer than the shelf placement.
- `shelf_rectangles`: row-by-row placement of rectangles on a strip, tallest first.
- Rectangle types (`Item`, `Clearance`, `Placement`, `Packing`), and errors that say which argument or item is wrong (`PackError`, `InvalidInput`).

[Unreleased]: https://github.com/yasuomaidana/stripnest/compare/v0.1.0...main
[0.1.0]: https://github.com/yasuomaidana/stripnest/releases/tag/v0.1.0
