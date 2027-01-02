# Optional Sparrow solver

This standalone Rust 1.101 package connects stripnest to
[Sparrow](https://github.com/JeroenGar/sparrow/tree/07f8bf53dc4d517f2b7c18a07047365e80a2c0d9)
and [jagua-rs 2.0.0](https://github.com/JeroenGar/jagua-rs/tree/783a1f27171c3ee64c0ac7282d961ff210bb97ee/jagua-rs).
The crates.io package named `sparrow` is unrelated. The pinned Git dependency
stays outside the published stripnest crate, which still supports Rust 1.88.
Use this directory as a path dependency from a checkout. For PNG/SVG output,
also depend on that checkout's stripnest package with the `print` feature.

## How placement works

1. Compute an integer fallback. `PackOptions::rounds(0)` uses the inexpensive
   shelf layout. More rounds can give Sparrow a shorter starting point.
2. With `Start::Cold`, Sparrow constructs its own initial layout. With
   `Start::Warm`, the adapter translates the fallback into jagua's axes and
   tests it for collisions. If jagua reports a collision, Sparrow starts cold.
   A warm start can skip construction but can bias search toward that layout.
3. Run exploration and compression with 80% and 20% of the solver budget.
   This excludes baseline packing, import, initial construction, validation
   and rendering. It is not a hard deadline for the whole job.
4. Map identifiers back to input indices, undo the axis swap, round translations
   to grid points and check the original contours. Only accept a strictly
   shorter valid layout. Duplicate keys work because positions identify items.

The adapter accepts simple rings and optional quarter turns. It uses local
coordinates, small fractional contact slack and floating-point proposals.
If the width, baseline length or gap exceeds 2²² units it skips optimization.
The integer validator checks the original square clearance, side and end
allowances, count and orientation. Inspect `Outcome::fallback` for a rejected
solver run and `Outcome::improved` for whether a proposal won. Errors in integer
packing are returned directly. A zero budget or fewer than two items skips the solver.

## Printing and exact replay

```rust
use std::time::Duration;
use stripnest::{PackOptions, print::{Artwork, Sheet, render_with}};
use stripnest_sparrow::{pack, Start};

let pixels = [[25, 80, 140, 255]; 400];
let images = ["a", "b"].map(|key| Artwork {
    key, width: 20, pixels: &pixels, margin: 2, may_turn: false,
});
let sheet = Sheet {
    width: 64, pixels_per_meter: 11811, clearance: Default::default(),
    register: 2, cut_mask: true,
};
let files = render_with(&sheet, &images, |width, items, gaps| {
    let result = pack(width, items, gaps, PackOptions::rounds(0),
                      Start::Warm, 42, Duration::from_secs(1))?;
    Ok(result.packing)
}).unwrap();
let saved = files.packing;
let replay = render_with(&sheet, &images, |_, _, _| Ok(saved)).unwrap();
assert_eq!(files.print_png, replay.print_png);
assert_eq!(files.cut_svg, replay.cut_svg);
```

A seed initializes the random generator. CPU speed, worker scheduling,
floating-point operations and elapsed time can change the result. For durable
replay, save the accepted integer poses in input order with artwork identities,
content hashes, sheet settings, algorithm versions and coordinate units.
Pass the saved poses to `validate_polygon_layout` or reuse a saved packing via
`render_with`. A zero round count on an external result does not reconstruct it.

## Build and distribution

Run the following in this directory.

```sh
cargo test --release --locked
cargo clippy --all-targets --locked -- -D warnings
cargo deny --locked check
```

The adapter's [policy](deny.toml) permits the pinned Sparrow repository and
specific versions of jagua-rs (MPL-2.0), slotmap (Zlib) and unicode-ident
(Unicode-3.0). Keep approval scoped to these packages. Review version changes
and notices before updating the lockfile.

[Third-party notices](THIRD-PARTY.md) include the solver source location.
When distributing a binary, include applicable notices and tell recipients how
to get the corresponding MPL-covered source, including changes. Review notices
for the complete dependency graph of the product being shipped.
