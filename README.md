# stripnest

Deterministic strip packing in Rust: places rectangles on a strip of fixed width and keeps the strip short.

- Three clearances: between items, to the long edges of the strip, and to its start and end.
- Each item may be allowed to turn by 90 degrees.
- All coordinates are 64-bit integers in a unit the caller chooses. No floating-point number appears in any result.
- The same input, seed and round limit give the same result on every platform.
- One small dependency, no input or output, no unsafe code in this crate.

**Status:** not released yet, so it is not on crates.io.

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

## Two functions

| Function | Use |
|---|---|
| `pack_rectangles` | Searches for a short strip until a round limit, a time limit, or both. Never longer than the shelf placement. |
| `shelf_rectangles` | Places the items in rows, tallest first. Fast, and simple to follow. |

Neither promises the shortest possible strip. `Packing::density_ppm` reports how much of the strip the items cover, in parts per million.

`PackOptions::rounds` gives the same result every time. `PackOptions::time` stops after a given time instead, and `rounds_completed` in its result is the round limit that reproduces it. A very high round limit alone can run for a very long time: add a time limit.

Input that cannot be packed is an error that says which argument is wrong, or gives the position of the first item that does not fit, from 0 in the list as passed. A result that does not fit in 64 bits is an error too, never a wrong number.

## Not included

Shapes other than rectangles, items inside other items, and more than one strip. Offsetting polygons and measuring contours are planned; [`docs/SPECIFICATION.md`](docs/SPECIFICATION.md) has the requirements, and [`docs/SURVEY.md`](docs/SURVEY.md) compares existing libraries.

## Versions

- The minimum Rust version is 1.88. Raising it is a minor version.
- A new minor version may give other placements for the same input. A patch version does not, unless it fixes an invalid result.
- [`CHANGELOG.md`](CHANGELOG.md) lists the changes.

## Licence

Licensed under either of Apache License, Version 2.0 ([LICENSE](LICENSE)) or MIT license ([LICENSE-MIT](LICENSE-MIT)) at your option.
