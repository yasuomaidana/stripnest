# Planning a print run

Choose the footprint before optimizing the layout. The examples below use invented dimensions. Keep dimensions in a common unit for geometry calls. The optional print renderer uses pixels.

## Available today

### Combine irregular transfers on one roll

Pack a batch of logos, lettering and smaller motifs. A small motif may fit beside the stem of an L-shaped design even when their rectangular canvases overlap. Use `pack_polygons` for measured outlines or `print::render` for decoded straight-alpha RGBA8 artwork. Restrict turns for directional prints.

For a fixed batch and film width, compare the length to the bounding-box layout at the same round count. The [notch test](../tests/polygon.rs) packs an L and a square into 6 units of length instead of 10 at zero gap. Recheck with production margins. This example measures a particular fit and does not predict savings for other designs.

### Preserve a full-bleed panel

A 90 × 60 mm finished panel with 2 mm bleed on each side needs a 94 × 64 mm footprint. Supply the full rectangle to `pack_rectangles` even if its corners are transparent. The 90 × 60 mm trim boundary starts 2 mm inside that footprint. Position the original art and the trim boundary using the same transform. Add room for any trim marks extending beyond the bleed.

The caller supplies the bleed artwork. A blank margin cannot generate the missing pixels. The automatic print envelope follows nontransparent pixels, so use the geometry API when blank space is part of the finished design.

### Quote a repeatable job before rendering

Store the crate version, original item order, dimensions, turn permissions, clearances, seed and completed round count. Replay the layout with a round limit. A duplicated key can refer to multiple copies, so pair placements with artwork by input index. Report consumed roll length and coverage separately. For a job without cutting, omit a cut estimate.

### Produce a print file alone or a matching print and cut pair

Use one pixel pitch for all source pictures. Set `register` and `cut_mask` independently. A register square of side 10 pixels reserves 30 pixels at each end in addition to end clearance. This space increases the roll length without increasing printed artwork coverage.

| Registration | Cut output | Files |
|---|---|---|
| Off | Off | Artwork PNG |
| On | Off | Artwork PNG with marks |
| Off | On | Artwork PNG and a separate outline SVG |
| On | On | Artwork PNG with marks and a separate outline SVG |

Keep both canvases at the exported physical size. Import paths as centerlines and disable automatic cropping. Test alignment with an asymmetric proof. The current marks are generic squares. The SVG uses stepped protective envelopes and includes no marks.

## Planned workflows

### Mix transparent logos and opaque photographs

A PNG logo with a transparent border may share space with another picture. A JPEG photograph uses the whole decoded image, including white pixels. Honor source orientation before measuring either picture. If their pixel pitches conflict, report the physical sizes for a decision before packing. See [import](tickets/01-import.md) and [fidelity](tickets/02-fidelity.md).

### Specify a knife distance for each picture

For two facing straight edges, a 2 mm outward cut on the first design, 1 mm on the second and a 3 mm gap between paths require 6 mm between the printed edges. Reserve both offsets before placing the designs. Do not add them again to the inter-item gap. The only planned contour customization in this step is [outward distance](tickets/03-distance.md).

### Fill sticker sheets and repeat them down a roll

Given requested copy counts, first maximize the number of pieces inside a bounded work area. Protect corner marks and other [machine exclusion zones](tickets/04-registration.md) while allowing placement between them. Report counts per design and unplaced quantities.

Then repeat complete work areas along the roll. For a usable length of 1,000 mm, 300 mm blocks and 10 mm between blocks, three blocks use 920 mm and leave 80 mm. A partial fourth block requires a separate layout decision. See [bounded strips and repeating blocks](SPECIFICATION.md#10-candidate-additions-not-in-the-first-release).

### Estimate knife travel for a batch

Measure the perimeter of each final cut path after offsetting and resolving overlaps. Keep cutting distance separate from travel with the knife lifted. For two independent 30 × 20 mm rectangular paths, cutting uses 200 mm regardless of the approach path. A future path planner should report both lengths and visit each contour once. See [contour length and order](SPECIFICATION.md#path-1-contour-length-and-order).
