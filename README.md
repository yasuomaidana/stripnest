# stripnest

Deterministic integer geometry for laying flat shapes out on a strip of fixed width.

- **Packing:** place rectangles on a strip with clearances and optional right-angle rotation, making the strip short.
- **Offset:** grow or shrink a closed polygon by a distance, with a choice of corner style.
- **Contours:** total length of a set of closed contours, and a visiting order that keeps travel short.

All coordinates are 64-bit integers in a unit the caller chooses. No floating-point number appears in any result. The same input gives the same output on every platform. The library does no input or output and knows nothing about what the shapes are.

## Status

Proposed. Nothing is implemented yet. See [`docs/SPECIFICATION.md`](docs/SPECIFICATION.md) for the requirements and acceptance criteria, and [`docs/SURVEY.md`](docs/SURVEY.md) for the survey of existing libraries that comes first.

## Licence

Licensed under either of Apache License, Version 2.0 ([LICENSE](LICENSE)) or MIT license ([LICENSE-MIT](LICENSE-MIT)) at your option.
