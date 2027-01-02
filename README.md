# stripnest

Deterministic strip packing in Rust: places rectangles or irregular footprints on a strip of fixed width and keeps the strip short.

- Three clearances: between items, to the long edges of the strip, and to its start and end.
- Each item may be allowed to turn by 90 degrees.
- All coordinates are 64-bit integers in a unit the caller chooses. No floating-point number appears in any result.
- The same input, seed and round limit give the same result on every platform.
- One dependency by default. The optional `print` feature adds PNG encoding. All APIs work in memory.

Add it with `cargo add stripnest`.

## Example

```rust
use stripnest::{Clearance, Item, PackOptions, pack_rectangles};

let clearance = Clearance { item: 5, edge: 5, end: 5 };
let items = [
    Item::new("wide", 250, 100),
    Item::new("tall", 100, 400).with_may_turn(true),
];
let options = PackOptions::rounds(1_000);
let packing = pack_rectangles(660, &items, clearance, options).unwrap();
assert_eq!(packing.strip_length, 215); // `shelf_rectangles` needs 410.

// One placement per item, in the order of the list.
let tall = &packing.placements[1];
assert_eq!((tall.key, tall.turned), ("tall", true));
```

`tall.x` and `tall.y` are the lower-left corner of the item after any turn.

## Packing functions

| Function | Use |
|---|---|
| `pack_polygons` | Tries interlocking simple outlines while retaining the bounding-box search as a fallback. |
| `pack_rectangles` | Searches for a short strip until a round limit, a time limit, or both. Never longer than the shelf placement. |
| `shelf_rectangles` | Places the items in rows, tallest first. Fast, and simple to follow. |

No function promises the shortest possible strip. `Packing::density_ppm` reports how much of the strip the items cover, in parts per million.

`PackOptions::rounds` gives the same result every time. `PackOptions::time` stops after a given time instead, and `rounds_completed` in its result is the round limit that reproduces it. A very high round limit alone can run for a very long time: add a time limit.

Input that cannot be packed is an error that says which argument is wrong, or gives the position of the first item that does not fit, from 0 in the list as passed. A result that does not fit in 64 bits is an error too, never a wrong number.

See [print use cases](docs/USE-CASES.md) for footprint selection, repeat jobs, bleed and paired outputs.

## Optional Sparrow solver

The [Rust 1.101 adapter](adapters/sparrow/README.md) uses Sparrow and jagua-rs
for timed polygon optimization. It accepts only shorter proposals that pass
`validate_polygon_layout` on the original integer contours. For timed solver
results, keep the accepted placements and replay them with `print::render_with`.
The seed alone cannot reproduce the timed search. The separately built adapter
does not change the default geometry or print dependencies.

## Printing irregular artwork

Enable `--features print` for a lossless RGBA8 PNG and an optional separate SVG.
Use a common pixel pitch and color space for all inputs. Supply straight alpha,
top row first. The library moves the original pixels at 1:1 and can turn them
90° counterclockwise. It keeps even pixels with alpha 1. Fully transparent
pixels can be discarded. The caller handles decoding, color profiles and any
conversion from physical units. No source metadata is copied.

```rust
# #[cfg(feature = "print")] {
use stripnest::{Clearance, PackOptions, print::{Artwork, Sheet, render}};

let logo = [30, 90, 180, 255];
let clear = [0; 4];
let pixels = [logo, clear, clear, logo, clear, clear, logo, logo, logo];
let images = [
    Artwork { key: "L", width: 3, pixels: &pixels, margin: 0, may_turn: false },
    Artwork { key: "insert", width: 2, pixels: &[logo; 4], margin: 0, may_turn: true },
];
let sheet = Sheet {
    width: 3, pixels_per_meter: 11811, clearance: Clearance::default(),
    register: 0, cut_mask: true,
};
let files = render(&sheet, &images, PackOptions::rounds(10)).unwrap();
assert_eq!(files.packing.strip_length, 3);
assert_eq!(files.ink_density_ppm, 1_000_000);
// Save files.print_png as print.png and files.cut_svg, when present, as cut.svg.
# }
```

For a fixed batch, shortening the roll increases coverage. The example uses
zero gap to illustrate an exact fit. Include production overhead in pixels.

- `Artwork.margin` reserves a square buffer around visible pixels. The
  generated knife path follows the outer protected envelope. Set
  `clearance.item` for the additional gap between envelopes.
- `register` gives the side of four black squares. A positive value adds three
  times that many pixels at each end for marks and breathing room. The PNG
  contains no cutting lines. The SVG contains only closed cutting paths with
  the same canvas size and physical scale. Preserve the whole canvas on import.
  Check the marks and SVG import with your cutter before production.
- `ink_density_ppm` counts pixels with any ink over the full sheet, excluding
  marks. `packing.density_ppm` counts protected area instead. Neither measures
  ink volume. The output canvas needs four bytes per pixel before compression.

The automatic outline encloses horizontal spans in up to 16 bands per picture.
This affects spacing and the stepped knife path only. It bridges islands and
fills holes. For custom contours use `pack_polygons` and apply
`PolygonItem::place_path` to artwork anchors and knife paths in the same
bottom-left coordinate system. Include all required space in the footprint.
`rectangular_mask` constructs a rectangular path with an outward margin.

The polygon search is slower than rectangles. Use a time budget for large jobs.
Its bound compares equal completed round counts, which can differ under a
wall-clock limit. See [the algorithm and papers](docs/POLYGON-PACKING.md).
General contour offsets, arbitrary rotations, packing inside holes and multiple
strips remain outside this implementation.

## Versions

- The minimum Rust version of the published library is 1.88. Raising it is a minor version.
- A new minor version may give other placements for the same input. A patch version does not, unless it fixes an invalid result.
- [`CHANGELOG.md`](CHANGELOG.md) lists the changes.

## Licence

Licensed under either of Apache License, Version 2.0 ([LICENSE](LICENSE)) or MIT license ([LICENSE-MIT](LICENSE-MIT)) at your option.

## Development

See the [print and nesting backlog](docs/tickets/README.md) for planned input formats, image fidelity checks and distance-based cutting paths.
